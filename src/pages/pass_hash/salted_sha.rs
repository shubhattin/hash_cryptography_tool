use leptos::prelude::*;

use super::forms::AlgorithmPanel;
use crate::components::ui::segmented::Segmented;
use crate::utils::hash::{
  DigestAlgorithm, hash_password_with_random_salt, verify_password_with_salt,
};

#[component]
pub fn SaltedShaPanel() -> impl IntoView {
  let algorithm = RwSignal::new(DigestAlgorithm::Sha256);
  view! {
    <AlgorithmPanel
      id="salted-sha"
      about="One digest of password + salt, with the salt appended. Fast to brute-force: for existing data, not for storing new passwords. The algorithm applies to both hashing and verifying."
      format="digest_hex + salt_hex"
      hash=move |password: String| Ok(hash_password_with_random_salt(&password, algorithm.get()))
      verify=move |(password, hash): (String, String)| {
        verify_password_with_salt(&password, &hash, algorithm.get()).map_err(|e| e.to_string())
      }
      verify_params=move |()| algorithm.track()
    >
      <Segmented
        value=algorithm
        options=&[
          (DigestAlgorithm::Sha256, "SHA-256"),
          (DigestAlgorithm::Sha512, "SHA-512"),
          (DigestAlgorithm::Sha3_256, "SHA3-256"),
          (DigestAlgorithm::Sha3_512, "SHA3-512"),
        ]
        name="salted-sha-algorithm"
        label="Algorithm"
        class="max-sm:w-full max-sm:*:px-1 max-sm:*:text-xs"
      />
    </AlgorithmPanel>
  }
}
