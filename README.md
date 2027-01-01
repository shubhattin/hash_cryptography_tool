# Hash Cryptography Tool

Hashing, password hashing, and text encryption in your browser: **[hash.shubhattin.in](https://hash.shubhattin.in)**

Nothing you type is sent anywhere. All the cryptography is Rust, compiled to WebAssembly.

## Tools

| Page | What you can do |
| --- | --- |
| [**Hashes**](https://hash.shubhattin.in) | SHA-256, SHA-512, SHA3-256 and SHA3-512 digests, Base64, and random UUIDs, salts and codes |
| [**Passwords**](https://hash.shubhattin.in/pass_hash) | Hash and verify with Argon2, bcrypt, scrypt (including the Better Auth preset) or salted SHA |
| [**Encrypt**](https://hash.shubhattin.in/encrypt) | Lock text with a passphrase, and unlock it again |

### Encryption algorithms

Decrypting detects the algorithm and its settings from the text, so you only choose when encrypting. The Argon2id memory, passes and lanes can be changed; the table shows the defaults.

| Algorithm | Key from passphrase | Use it for |
| --- | --- | --- |
| **XChaCha20-Poly1305** | Argon2id, 32 MiB | Almost everything. This is the default. |
| **AES-256-GCM + HKDF** | Argon2id, 32 MiB | When you want a NIST standard cipher |
| **AES-256-GCM-SIV** | Argon2id, 64 MiB | Extra safety margin, a little slower |
| **Legacy AES-256-GCM** | SHA-256 | Text for older copies of this tool |

The payload format is documented in [`encrypt_argon2.rs`](src/utils/encrypt_argon2.rs).

## Development

You need [Rust](https://rustup.rs) and [cargo-leptos](https://github.com/leptos-rs/cargo-leptos). The browser tests also need [uv](https://docs.astral.sh/uv/).

```sh
cargo install cargo-leptos --locked

cargo leptos watch           # dev server at http://127.0.0.1:3000
cargo test --lib             # unit tests
./scripts/build.sh           # production build in target/site
./scripts/test-browser.sh    # browser tests against that build
```

Every pull request runs these tests. Pushes to `main` run them again, then deploy to GitHub Pages.

Built with [Leptos](https://leptos.dev/), [Tailwind CSS](https://tailwindcss.com/), [rust-ui](https://leptos.rust-ui.com) components and the [Catppuccin](https://tweakcn.com/r/themes/catppuccin.json) theme. The code layout and conventions are in [AGENTS.md](AGENTS.md).

## History

Earlier versions used [SvelteKit](https://github.com/shubhattin/hash_cryptography_tool/tree/8aab7cf9615c2189a3b8268c069280da9b49dc85), and before that [FastAPI and htmx](https://github.com/shubhattin/hash_cryptography_tool/tree/694834ecd6fd9f0a283d8f4992a6e57b345953da).
