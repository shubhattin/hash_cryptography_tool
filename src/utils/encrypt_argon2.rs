//! Passphrase encryption with Argon2id and a choice of AEAD ciphers, plus the entry points
//! that cover every format, including [`Legacy`](Scheme::Legacy).
//!
//! Payload: `{cipher}:{base64(header + nonce + ciphertext + tag)}`
//!
//! - Header (22 bytes): Argon2id memory in KiB (u32, big-endian), passes (u8), lanes (u8),
//!   salt (16 bytes).
//! - AAD: [`AAD_PREFIX`] + `{cipher}:` + header, so neither can be changed.
//! - Plaintext: text length (u32, big-endian), UTF-8 text, zeros up to a multiple of 256 bytes.
//!   The padding hides the exact length of short secrets.
//! - Key: 32 bytes of Argon2id (v1.3) over the exact UTF-8 passphrase. `aes256gcm` passes it
//!   through HKDF-SHA256 first, without salt, with info = [`HKDF_INFO`] + AAD.

use std::fmt;
use std::ops::RangeInclusive;

use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{AeadInPlace, KeyInit, Nonce, Tag};
use aes_gcm_siv::Aes256GcmSiv;
use argon2::{Argon2, Block, Params, Version};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use chacha20poly1305::XChaCha20Poly1305;
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;
use zeroize::Zeroizing;

use super::encrypt::{EncryptError, decrypt_text, encrypt_text};

/// Payloads from the first day started with this. It is no longer shown, and decrypting skips it,
/// but it stays part of what is authenticated so that those payloads still open.
const AAD_PREFIX: &str = "v2:";
const HKDF_INFO: &[u8] = b"hash_cryptography_tool/v2/aes256gcm";

const SALT_LEN: usize = 16;
const HEADER_LEN: usize = 4 + 1 + 1 + SALT_LEN;
const TAG_LEN: usize = 16;
const LENGTH_PREFIX: usize = 4;
const PADDING: usize = 256;
/// Base64 characters that are enough to read the header.
const HEADER_B64_LEN: usize = HEADER_LEN.div_ceil(3) * 4;

type Key = Zeroizing<[u8; 32]>;

/// The ciphers that go with an Argon2id key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cipher {
  XChaCha20Poly1305,
  Aes256Gcm,
  Aes256GcmSiv,
}

impl Cipher {
  const ALL: [Self; 3] = [Self::XChaCha20Poly1305, Self::Aes256Gcm, Self::Aes256GcmSiv];

  /// Name inside the payload. Stored payloads depend on it.
  fn id(self) -> &'static str {
    match self {
      Self::XChaCha20Poly1305 => "xchacha20poly1305",
      Self::Aes256Gcm => "aes256gcm",
      Self::Aes256GcmSiv => "aes256gcmsiv",
    }
  }

  fn nonce_len(self) -> usize {
    match self {
      Self::XChaCha20Poly1305 => 24,
      Self::Aes256Gcm | Self::Aes256GcmSiv => 12,
    }
  }

  /// Settings for new payloads. Decrypting reads them from the payload instead.
  pub fn default_kdf(self) -> KdfParams {
    let memory_kib = match self {
      Self::XChaCha20Poly1305 | Self::Aes256Gcm => 32 * 1024,
      Self::Aes256GcmSiv => 64 * 1024,
    };
    KdfParams {
      memory_kib,
      passes: 3,
      lanes: 1,
    }
  }

  /// Encrypts `buf` in place.
  fn seal(
    self,
    key: &Key,
    nonce: &[u8],
    aad: &[u8],
    buf: &mut [u8],
  ) -> Result<[u8; TAG_LEN], EncryptError> {
    fn run<C: KeyInit + AeadInPlace>(
      key: &Key,
      nonce: &[u8],
      aad: &[u8],
      buf: &mut [u8],
    ) -> Option<[u8; TAG_LEN]> {
      let tag = C::new_from_slice(&key[..])
        .ok()?
        .encrypt_in_place_detached(Nonce::<C>::from_slice(nonce), aad, buf)
        .ok()?;
      tag.as_slice().try_into().ok()
    }
    match self {
      Self::XChaCha20Poly1305 => run::<XChaCha20Poly1305>(key, nonce, aad, buf),
      Self::Aes256Gcm => run::<Aes256Gcm>(key, nonce, aad, buf),
      Self::Aes256GcmSiv => run::<Aes256GcmSiv>(key, nonce, aad, buf),
    }
    .ok_or(EncryptError::EncryptFailed)
  }

  /// Checks the tag and decrypts `buf` in place.
  fn open(
    self,
    key: &Key,
    nonce: &[u8],
    aad: &[u8],
    buf: &mut [u8],
    tag: &[u8],
  ) -> Result<(), EncryptError> {
    fn run<C: KeyInit + AeadInPlace>(
      key: &Key,
      nonce: &[u8],
      aad: &[u8],
      buf: &mut [u8],
      tag: &[u8],
    ) -> Option<()> {
      C::new_from_slice(&key[..])
        .ok()?
        .decrypt_in_place_detached(
          Nonce::<C>::from_slice(nonce),
          aad,
          buf,
          Tag::<C>::from_slice(tag),
        )
        .ok()
    }
    match self {
      Self::XChaCha20Poly1305 => run::<XChaCha20Poly1305>(key, nonce, aad, buf, tag),
      Self::Aes256Gcm => run::<Aes256Gcm>(key, nonce, aad, buf, tag),
      Self::Aes256GcmSiv => run::<Aes256GcmSiv>(key, nonce, aad, buf, tag),
    }
    .ok_or(EncryptError::DecryptFailed)
  }
}

/// Argon2id settings, stored in every payload that uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdfParams {
  pub memory_kib: u32,
  pub passes: u8,
  pub lanes: u8,
}

impl KdfParams {
  /// From the OWASP minimum (19 MiB, 2 passes) to what a browser tab can still handle, so a
  /// crafted payload can't freeze the page or exhaust its memory.
  pub const MEMORY_KIB: RangeInclusive<u32> = 19 * 1024..=256 * 1024;
  pub const PASSES: RangeInclusive<u8> = 2..=10;
  pub const LANES: RangeInclusive<u8> = 1..=4;

  fn check(self) -> Result<Self, EncryptError> {
    let safe = Self::MEMORY_KIB.contains(&self.memory_kib)
      && Self::PASSES.contains(&self.passes)
      && Self::LANES.contains(&self.lanes);
    safe.then_some(self).ok_or(EncryptError::UnsafeKdfParams)
  }
}

/// `Argon2id · 32 MiB · 3 passes · 1 lane`.
impl fmt::Display for KdfParams {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let memory = f64::from(self.memory_kib) / 1024.0;
    let memory = (memory * 10.0).round() / 10.0;
    let lanes = if self.lanes == 1 { "lane" } else { "lanes" };
    write!(
      f,
      "Argon2id · {memory} MiB · {} passes · {} {lanes}",
      self.passes, self.lanes
    )
  }
}

struct Header {
  kdf: KdfParams,
  salt: [u8; SALT_LEN],
}

impl Header {
  fn to_bytes(&self) -> [u8; HEADER_LEN] {
    let mut out = [0u8; HEADER_LEN];
    out[..4].copy_from_slice(&self.kdf.memory_kib.to_be_bytes());
    out[4] = self.kdf.passes;
    out[5] = self.kdf.lanes;
    out[6..].copy_from_slice(&self.salt);
    out
  }

  /// Reads the header at the start of `bytes`. Settings outside the safe range are an error.
  fn parse(bytes: &[u8]) -> Result<Self, EncryptError> {
    let (head, _) = bytes
      .split_first_chunk::<HEADER_LEN>()
      .ok_or(EncryptError::Truncated)?;
    let [m0, m1, m2, m3, passes, lanes, salt @ ..] = *head;
    let kdf = KdfParams {
      memory_kib: u32::from_be_bytes([m0, m1, m2, m3]),
      passes,
      lanes,
    }
    .check()?;
    Ok(Self { kdf, salt })
  }

  fn aad(&self, cipher: Cipher) -> Vec<u8> {
    let mut aad = format!("{AAD_PREFIX}{}:", cipher.id()).into_bytes();
    aad.extend_from_slice(&self.to_bytes());
    aad
  }

  /// The slow part: tens to hundreds of milliseconds.
  fn derive_key(&self, cipher: Cipher, passphrase: &str) -> Result<Key, EncryptError> {
    let KdfParams {
      memory_kib,
      passes,
      lanes,
    } = self.kdf;
    let mut key = Key::default();
    let params = Params::new(memory_kib, passes.into(), lanes.into(), Some(key.len()))
      .map_err(|_| EncryptError::UnsafeKdfParams)?;

    // Allocated here, because Argon2 itself would abort when the browser is out of memory.
    let mut blocks = Zeroizing::new(Vec::new());
    blocks
      .try_reserve_exact(params.block_count())
      .map_err(|_| EncryptError::OutOfMemory)?;
    blocks.resize(params.block_count(), Block::default());

    Argon2::new(argon2::Algorithm::Argon2id, Version::V0x13, params)
      .hash_password_into_with_memory(
        passphrase.as_bytes(),
        &self.salt,
        &mut key[..],
        &mut blocks[..],
      )
      .map_err(|_| EncryptError::UnsafeKdfParams)?;

    if cipher == Cipher::Aes256Gcm {
      let mut subkey = Key::default();
      Hkdf::<Sha256>::new(None, &key[..])
        .expand_multi_info(&[HKDF_INFO, &self.aad(cipher)], &mut subkey[..])
        .map_err(|_| EncryptError::EncryptFailed)?;
      return Ok(subkey);
    }
    Ok(key)
  }
}

/// Every way this tool can encrypt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
  /// An AEAD cipher with an Argon2id key.
  Argon2(Cipher),
  /// AES-256-GCM with a SHA-256 key ([`encrypt_text`]).
  Legacy,
}

impl Scheme {
  pub const ALL: [Self; 4] = [
    Self::Argon2(Cipher::XChaCha20Poly1305),
    Self::Argon2(Cipher::Aes256Gcm),
    Self::Argon2(Cipher::Aes256GcmSiv),
    Self::Legacy,
  ];

  pub fn name(self) -> &'static str {
    match self {
      Self::Argon2(Cipher::XChaCha20Poly1305) => "XChaCha20-Poly1305",
      Self::Argon2(Cipher::Aes256Gcm) => "AES-256-GCM + HKDF",
      Self::Argon2(Cipher::Aes256GcmSiv) => "AES-256-GCM-SIV",
      Self::Legacy => "Legacy: AES-256-GCM (SHA-256)",
    }
  }
}

/// What a payload says about itself. None of it is authenticated before decrypting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detected {
  pub scheme: Scheme,
  /// `None` for the legacy format, which hashes the passphrase once.
  pub kdf: Option<KdfParams>,
}

/// Splits `{cipher}:{base64}`. `None` when it has no `:`, so it can only be legacy.
fn split_cipher(payload: &str) -> Result<Option<(Cipher, &str)>, EncryptError> {
  let payload = payload.strip_prefix(AAD_PREFIX).unwrap_or(payload);
  let Some((id, body)) = payload.split_once(':') else {
    return Ok(None);
  };
  let cipher = Cipher::ALL
    .into_iter()
    .find(|c| c.id() == id)
    .ok_or(EncryptError::InvalidFormat)?;
  Ok(Some((cipher, body)))
}

/// Recognises a payload from its first few bytes, however long it is.
pub fn detect(payload: &str) -> Result<Detected, EncryptError> {
  let payload = payload.trim();
  if let Some((cipher, body)) = split_cipher(payload)? {
    let head = body
      .as_bytes()
      .get(..HEADER_B64_LEN)
      .ok_or(EncryptError::Truncated)?;
    let head = B64.decode(head).map_err(|_| EncryptError::Base64Decode)?;
    return Ok(Detected {
      scheme: Scheme::Argon2(cipher),
      kdf: Some(Header::parse(&head)?.kdf),
    });
  }
  let (nonce, _) = payload.split_once('-').ok_or(EncryptError::InvalidFormat)?;
  if nonce.len() != 16 || B64.decode(nonce).is_err() {
    return Err(EncryptError::InvalidFormat);
  }
  Ok(Detected {
    scheme: Scheme::Legacy,
    kdf: None,
  })
}

/// `kdf` replaces the default Argon2id settings. The legacy format has none.
pub fn encrypt(
  scheme: Scheme,
  kdf: Option<KdfParams>,
  text: &str,
  passphrase: &str,
) -> Result<String, EncryptError> {
  match scheme {
    Scheme::Argon2(cipher) => {
      let kdf = kdf.unwrap_or_else(|| cipher.default_kdf());
      encrypt_argon2(cipher, kdf, text, passphrase)
    }
    Scheme::Legacy => encrypt_text(text, passphrase),
  }
}

/// Decrypts a payload in any format this tool has ever produced.
pub fn decrypt(payload: &str, passphrase: &str) -> Result<String, EncryptError> {
  let payload = payload.trim();
  match split_cipher(payload)? {
    Some((cipher, body)) => decrypt_argon2(cipher, body, passphrase),
    None => decrypt_text(payload, passphrase),
  }
}

fn encrypt_argon2(
  cipher: Cipher,
  kdf: KdfParams,
  text: &str,
  passphrase: &str,
) -> Result<String, EncryptError> {
  let mut header = Header {
    kdf: kdf.check()?,
    salt: [0; SALT_LEN],
  };
  let mut nonce = [0u8; 24];
  let nonce = &mut nonce[..cipher.nonce_len()];
  rand::rng().fill_bytes(&mut header.salt);
  rand::rng().fill_bytes(nonce);

  let text_len = u32::try_from(text.len()).map_err(|_| EncryptError::EncryptFailed)?;
  let padded_len = (LENGTH_PREFIX + text.len()).next_multiple_of(PADDING);
  let start = HEADER_LEN + nonce.len();

  // Everything is built and encrypted in this one buffer, to keep long texts cheap.
  let mut bytes = Vec::with_capacity(start + padded_len + TAG_LEN);
  bytes.extend_from_slice(&header.to_bytes());
  bytes.extend_from_slice(nonce);
  bytes.extend_from_slice(&text_len.to_be_bytes());
  bytes.extend_from_slice(text.as_bytes());
  bytes.resize(start + padded_len, 0);

  let key = header.derive_key(cipher, passphrase)?;
  let tag = cipher.seal(&key, nonce, &header.aad(cipher), &mut bytes[start..])?;
  bytes.extend_from_slice(&tag);

  let mut out = format!("{}:", cipher.id());
  B64.encode_string(&bytes, &mut out);
  Ok(out)
}

fn decrypt_argon2(cipher: Cipher, body: &str, passphrase: &str) -> Result<String, EncryptError> {
  let mut bytes = Zeroizing::new(B64.decode(body).map_err(|_| EncryptError::Base64Decode)?);
  let header = Header::parse(&bytes)?;

  let start = HEADER_LEN + cipher.nonce_len();
  let padded_len = bytes
    .len()
    .checked_sub(start + TAG_LEN)
    .filter(|len| *len > 0 && len.is_multiple_of(PADDING))
    .ok_or(EncryptError::Truncated)?;
  let (head, rest) = bytes.split_at_mut(start);
  let (padded, tag) = rest.split_at_mut(padded_len);

  let key = header.derive_key(cipher, passphrase)?;
  cipher.open(&key, &head[HEADER_LEN..], &header.aad(cipher), padded, tag)?;

  // Authentic from here on, so these only fail for a payload this tool didn't make.
  let (text_len, text) = padded
    .split_first_chunk::<LENGTH_PREFIX>()
    .ok_or(EncryptError::DecryptFailed)?;
  let text = text
    .get(..u32::from_be_bytes(*text_len) as usize)
    .ok_or(EncryptError::DecryptFailed)?;
  String::from_utf8(text.to_vec()).map_err(|_| EncryptError::DecryptFailed)
}

#[cfg(test)]
mod tests {
  use super::*;

  const TEXT: &str = "नमस्ते, world 🔐";

  /// Changes the decoded bytes of an Argon2id payload.
  fn tamper(payload: &str, change: impl FnOnce(&mut Vec<u8>)) -> String {
    let (prefix, body) = payload.rsplit_once(':').unwrap();
    let mut bytes = B64.decode(body).unwrap();
    change(&mut bytes);
    format!("{prefix}:{}", B64.encode(bytes))
  }

  #[test]
  fn roundtrip_and_detection() {
    for scheme in Scheme::ALL {
      let payload = encrypt(scheme, None, TEXT, "secret").unwrap();
      let kdf = match scheme {
        Scheme::Argon2(cipher) => Some(cipher.default_kdf()),
        Scheme::Legacy => None,
      };
      assert_eq!(detect(&payload).unwrap(), Detected { scheme, kdf });
      assert_eq!(decrypt(&payload, "secret").unwrap(), TEXT);
      // Pasting often adds whitespace.
      let pasted = format!("  {payload}\n");
      assert_eq!(detect(&pasted).unwrap().scheme, scheme);
      assert_eq!(decrypt(&pasted, "secret").unwrap(), TEXT);
    }
  }

  #[test]
  fn stored_payloads_still_decrypt() {
    // Made with Node's OpenSSL and Argon2, not with this code. If this test fails, the format
    // has changed and people can no longer read what they saved.
    let payloads = [
      "xchacha20poly1305:AACAAAMBAAECAwQFBgcICQoLDA0OD0BBQkNERUZHSElKS0xNTk9QUVJTVFVWV5uyyM3\
       C27v/VYToUh8yYgX3/fyfGSJ+wSsTjryOrn/uWacPbxDSO7ihWBsV8tJDbubPNPZ3aG/R1025/HJArehNm0UbseR\
       DNzGkCowFWRRabVwLJ9q70u3Q+U6SDFagXduaJmeIuwsPCUDnPC+ojnPfNLmoIXkYozvhwgy2tPThZxfDFmeR3bG\
       DBGLLkuplZcyDZflsMzQyn7+w/uoGYIwOQv6Xb7HL900y5wVLsY8NAo4Eg//qIWJyT9UBKw978jApDdkRVm2LLGh\
       0cOK4Om299r21qhHIgTZmkwTmL3m/kkMsmKuyVZ2u0krcGdhfopqsEZMIEQULgc1f9LNIBWV4/EFhEXPZKhlQxsG\
       Ipwit",
      "aes256gcm:AACAAAMBAAECAwQFBgcICQoLDA0OD0BBQkNERUZHSElKS9j+dPVEIck/qfYf6sPhBDi53Cia6w1\
       bOQ6QR2kREC+GzMKr44b5CuVLHNifoPchZic2obi5xwHcwoUpIOTfsuI1+cSmg22p7O/hpuWIPoMIPu3DPt7e6Vt\
       Ng0kyIxS9Itre58XIrSH4k3ZvSJ2ZLIWPJz/fPgWWjKcSeVdfQZmNxR3mh3VECz4CO5ZBINXuTRP8u/D7tuAZKxy\
       /MkOKnw8f+akR3nugdKcri2mQmtosU7L5DDg8bfEPi8yWtKty6k6LFrJoR+9s1vndV+rd9wj1AK2Y+JyH86WgUlz\
       afrs+hWqPp6gxuvoYNWrrmwAFS0puPyBZAatmQ6fTH4nWjgHYKMMhL4L2filPgmqjVyqy",
      "aes256gcmsiv:AAEAAAMBAAECAwQFBgcICQoLDA0OD0BBQkNERUZHSElKS00NDI5jOVFtkOOS6A4liR+GpHsr\
       0dvJDyoIj+lvhg1D18WvOKPAQkZln+U6RCCbCrYbPvwECpfDuoI7Sveo1ang376QDCWyQWpTCV/R7V4K5cZ0XLXx\
       dv4wu9CYIhSHyPP/vDtsGKJRFUrikNv+cz4EN55pV8mfWc5OND/lDqCh9God5jEHcSrpVqaSPwcGogAM2y5rPncc\
       8ZP+qKBECS+Spd1NqaxwKAtjhxhwd1iYSU7gBmhIQ5THyD1QTSGDikUQ/f4mmQJPC01Op8/bEjaj/6oBdmcel6KM\
       XSFRnsgYgPV9GMdl5vzQCd+4fD/Dj29F3Ri6wCa7jbKDhuNp/as/yq50ygagCth08FsNtyzt",
      "AAECAwQFBgcICQoL-xWenealL/L3RysEmxi1jZr8DokDapx8Xhg5zpxV9StXSE2MRUSTV45qU",
    ];
    for (payload, scheme) in payloads.into_iter().zip(Scheme::ALL) {
      assert_eq!(detect(payload).unwrap().scheme, scheme);
      assert_eq!(
        decrypt(payload, "correct horse é ").unwrap(),
        "नमस्ते, vector"
      );
    }
  }

  #[test]
  fn first_day_prefix_still_decrypts() {
    for cipher in Cipher::ALL {
      let scheme = Scheme::Argon2(cipher);
      let payload = encrypt(scheme, None, TEXT, "secret").unwrap();
      assert!(payload.starts_with(cipher.id()));
      let prefixed = format!("v2:{payload}");
      assert_eq!(detect(&prefixed).unwrap().scheme, scheme);
      assert_eq!(decrypt(&prefixed, "secret").unwrap(), TEXT);
    }
  }

  #[test]
  fn salt_and_nonce_are_fresh() {
    for cipher in Cipher::ALL {
      let head = |payload: String| {
        let (_, body) = payload.rsplit_once(':').unwrap();
        B64.decode(body).unwrap()[6..HEADER_LEN + cipher.nonce_len()].to_vec()
      };
      let a = head(encrypt(Scheme::Argon2(cipher), None, "x", "k").unwrap());
      let b = head(encrypt(Scheme::Argon2(cipher), None, "x", "k").unwrap());
      assert_ne!(a[..SALT_LEN], b[..SALT_LEN]);
      assert_ne!(a[SALT_LEN..], b[SALT_LEN..]);
    }
  }

  #[test]
  fn passphrase_is_used_exactly() {
    for scheme in Scheme::ALL {
      // Composed é; the wrong guesses differ in whitespace, case, or Unicode normalization.
      let payload = encrypt(scheme, None, TEXT, "caf\u{e9} ").unwrap();
      for wrong in ["caf\u{e9}", "Caf\u{e9} ", "cafe\u{301} ", ""] {
        assert!(matches!(
          decrypt(&payload, wrong),
          Err(EncryptError::DecryptFailed)
        ));
      }
      assert_eq!(decrypt(&payload, "caf\u{e9} ").unwrap(), TEXT);
    }
  }

  #[test]
  fn any_changed_bit_is_rejected() {
    for cipher in Cipher::ALL {
      let payload = encrypt(Scheme::Argon2(cipher), None, TEXT, "secret").unwrap();
      let nonce = HEADER_LEN;
      let text = nonce + cipher.nonce_len();
      let tag = text + PADDING;
      // Byte and bit. The first ones are still safe settings, so they get past the range check.
      let allowed = [(2, 0x01), (3, 0x01), (4, 0x01), (5, 0x02)];
      let others = [
        (6, 0x01),
        (HEADER_LEN - 1, 0x80),
        (nonce, 0x01),
        (text - 1, 0x80),
        (text, 0x01),
        (tag - 1, 0x80),
        (tag, 0x01),
        (tag + TAG_LEN - 1, 0x80),
      ];
      for (index, bit) in allowed.into_iter().chain(others) {
        let changed = tamper(&payload, |bytes| bytes[index] ^= bit);
        assert!(
          matches!(
            decrypt(&changed, "secret"),
            Err(EncryptError::DecryptFailed)
          ),
          "{cipher:?}: byte {index}, bit {bit:#x}"
        );
      }
    }
  }

  #[test]
  fn header_is_authenticated_even_with_the_right_key() {
    // Changed settings also change the key. This checks the AAD on its own.
    for cipher in Cipher::ALL {
      let (key, nonce) = (Key::new([7; 32]), &[9; 24][..cipher.nonce_len()]);
      let header = Header {
        kdf: cipher.default_kdf(),
        salt: [1; SALT_LEN],
      };
      let aad = header.aad(cipher);
      let mut sealed = *b"text";
      let tag = cipher.seal(&key, nonce, &aad, &mut sealed).unwrap();
      for index in 0..aad.len() {
        for bit in 0..8 {
          let mut changed = aad.clone();
          changed[index] ^= 1 << bit;
          let mut buf = sealed;
          assert!(cipher.open(&key, nonce, &changed, &mut buf, &tag).is_err());
        }
      }
      cipher.open(&key, nonce, &aad, &mut sealed, &tag).unwrap();
      assert_eq!(&sealed, b"text");
    }
  }

  #[test]
  fn switching_the_cipher_is_rejected() {
    // The two with the same nonce length, so that the payload still parses.
    let payload = encrypt(Scheme::Argon2(Cipher::Aes256GcmSiv), None, TEXT, "secret").unwrap();
    let changed = payload.replace("aes256gcmsiv:", "aes256gcm:");
    assert_ne!(changed, payload);
    assert!(matches!(
      decrypt(&changed, "secret"),
      Err(EncryptError::DecryptFailed)
    ));
  }

  #[test]
  fn unsafe_settings_are_rejected_before_deriving() {
    let payload = encrypt(
      Scheme::Argon2(Cipher::XChaCha20Poly1305),
      None,
      TEXT,
      "secret",
    )
    .unwrap();
    let unsafe_settings: [(u32, u8, u8); 8] = [
      (0, 3, 1),
      (19 * 1024 - 1, 3, 1),
      (256 * 1024 + 1, 3, 1),
      (u32::MAX, 3, 1),
      (32 * 1024, 1, 1),
      (32 * 1024, 11, 1),
      (32 * 1024, 3, 0),
      (32 * 1024, 3, 5),
    ];
    for (memory, passes, lanes) in unsafe_settings {
      let changed = tamper(&payload, |bytes| {
        bytes[..4].copy_from_slice(&memory.to_be_bytes());
        bytes[4] = passes;
        bytes[5] = lanes;
      });
      assert!(matches!(
        decrypt(&changed, "secret"),
        Err(EncryptError::UnsafeKdfParams)
      ));
      assert!(matches!(
        detect(&changed),
        Err(EncryptError::UnsafeKdfParams)
      ));
      let kdf = KdfParams {
        memory_kib: memory,
        passes,
        lanes,
      };
      assert!(matches!(
        encrypt(Scheme::Argon2(Cipher::Aes256Gcm), Some(kdf), TEXT, "secret"),
        Err(EncryptError::UnsafeKdfParams)
      ));
    }
  }

  #[test]
  fn other_safe_settings_decrypt() {
    let kdf = KdfParams {
      memory_kib: 19 * 1024,
      passes: 2,
      lanes: 2,
    };
    for cipher in Cipher::ALL {
      let payload = encrypt(Scheme::Argon2(cipher), Some(kdf), TEXT, "secret").unwrap();
      assert_eq!(detect(&payload).unwrap().kdf, Some(kdf));
      assert_eq!(decrypt(&payload, "secret").unwrap(), TEXT);
    }
  }

  #[test]
  fn lengths_are_padded() {
    for cipher in Cipher::ALL {
      let overhead = HEADER_LEN + cipher.nonce_len() + TAG_LEN;
      for (len, padded) in [(0, 256), (1, 256), (252, 256), (253, 512)] {
        let text = "a".repeat(len);
        let payload = encrypt(Scheme::Argon2(cipher), None, &text, "k").unwrap();
        let (_, body) = payload.rsplit_once(':').unwrap();
        assert_eq!(B64.decode(body).unwrap().len(), overhead + padded);
        assert_eq!(decrypt(&payload, "k").unwrap(), text);
      }
    }
  }

  #[test]
  fn large_text_roundtrip() {
    let text = TEXT.repeat(4 * 1024 * 1024 / TEXT.len());
    for scheme in Scheme::ALL {
      let payload = encrypt(scheme, None, &text, "secret").unwrap();
      assert_eq!(detect(&payload).unwrap().scheme, scheme);
      assert!(decrypt(&payload, "secret").unwrap() == text);
    }
  }

  #[test]
  fn broken_payloads_are_explained() {
    let payload = encrypt(Scheme::Argon2(Cipher::XChaCha20Poly1305), None, TEXT, "k").unwrap();
    let cut = &payload[..payload.len() - 8];
    assert!(matches!(decrypt(cut, "k"), Err(EncryptError::Truncated)));
    let cut = &payload[..payload.len() - 7];
    assert!(matches!(decrypt(cut, "k"), Err(EncryptError::Base64Decode)));
    let extended = tamper(&payload, |bytes| bytes.extend([0; PADDING]));
    assert!(matches!(
      decrypt(&extended, "k"),
      Err(EncryptError::DecryptFailed)
    ));
    for both in ["aes256gcm:", "aes256gcm:AAAA"] {
      assert!(matches!(detect(both), Err(EncryptError::Truncated)));
      assert!(matches!(decrypt(both, "k"), Err(EncryptError::Truncated)));
    }
    for junk in [
      "",
      "hello",
      "v2:",
      "rot13:AAAA",
      "https://example.com/a-b",
      "é:-",
      "well-known",
    ] {
      assert!(matches!(detect(junk), Err(EncryptError::InvalidFormat)));
      assert!(decrypt(junk, "k").is_err());
    }
    // A multi-byte character where the header would end must not panic.
    let odd = format!("aes256gcm:{}€€", "A".repeat(HEADER_B64_LEN - 1));
    assert!(matches!(detect(&odd), Err(EncryptError::Base64Decode)));
  }

  #[test]
  fn settings_are_readable() {
    let mut kdf = Cipher::XChaCha20Poly1305.default_kdf();
    assert_eq!(kdf.to_string(), "Argon2id · 32 MiB · 3 passes · 1 lane");
    kdf.memory_kib = 19_968;
    kdf.lanes = 2;
    assert_eq!(kdf.to_string(), "Argon2id · 19.5 MiB · 3 passes · 2 lanes");
  }
}
