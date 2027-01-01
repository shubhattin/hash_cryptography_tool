# Hash Cryptography Tool

A web tool for hashing, password verification, encoding, and text encryption, live at [hash.shubhattin.in](https://hash.shubhattin.in). Everything runs in your browser, and nothing you type is sent anywhere.

## What it does

### Hashes (`/`)

- **Digests:** SHA-256, SHA-512, SHA3-256, and SHA3-512 of UTF-8 text.
- **Base64:** encode and decode text.
- **Random values:** UUID v4, UUID v6, 16-byte hex salt, and alphanumeric codes.

### Passwords (`/pass_hash`)

- **Argon2:** hash and verify with Argon2id, Argon2i, or Argon2d.
- **bcrypt:** hash and verify with configurable cost.
- **scrypt:** hash and verify with custom parameters or the Better Auth preset.
- **Salted SHA:** hash and verify with SHA-256, SHA-512, SHA3-256, or SHA3-512.

### Encrypt (`/encrypt`)

- **AES-256-GCM:** encrypt and decrypt text with a passphrase.

## Run locally

Install `cargo-leptos` and start the dev server at `http://127.0.0.1:3000`:

```sh
cargo install cargo-leptos --locked
cargo leptos watch
```

Run tests or create a production build in `target/site`:

```sh
cargo test --lib
./scripts/build.sh
```

## Stack and deployment

Built with Rust, [Leptos](https://leptos.dev/) (static pages + hydration), [Tailwind CSS v4](https://tailwindcss.com/), shadcn-style [rust-ui](https://leptos.rust-ui.com) components, and the [Catppuccin](https://tweakcn.com/r/themes/catppuccin.json) theme.

Pushes to `main` deploy to GitHub Pages. Contributors can read [AGENTS.md](AGENTS.md) for codebase layout, conventions, and crypto formats.

## History

- [SvelteKit](https://kit.svelte.dev/) + [PicoCSS](https://picocss.com/) until [this commit](https://github.com/shubhattin/hash_cryptography_tool/tree/8aab7cf9615c2189a3b8268c069280da9b49dc85)
- [FastAPI](https://fastapi.tiangolo.com/) + [htmx](https://htmx.org/) + PicoCSS until [this commit](https://github.com/shubhattin/hash_cryptography_tool/tree/694834ecd6fd9f0a283d8f4992a6e57b345953da)
