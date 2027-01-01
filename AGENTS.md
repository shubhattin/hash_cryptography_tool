# AGENTS.md

Notes for anyone (human or agent) changing this repo. The README covers what the
app is and how to run it.

## Stack

- One Rust crate (edition 2024, stable, see `rust-toolchain.toml`): **Leptos 0.8**,
  built with **cargo-leptos** (WASM bundle, Tailwind CSS, and a native binary).
- **No server in production.** Every route is `SsrMode::Static`: the native binary
  writes the HTML into `target/site` and GitHub Pages serves it. The same binary
  is the dev server.
- No JS toolchain: cargo-leptos runs the standalone Tailwind CLI. The browser tests use
  Playwright for Python through uv.

## Layout

- `src/app.rs`: HTML shell, `App`, routes. `/404` exists so that `404.html` is
  generated (GitHub Pages serves it for unknown paths).
- `src/pages/`: one module per route. `pages/pass_hash/` has a file per algorithm;
  each supplies parameters plus `hash` / `verify` functions to `forms.rs`.
- `src/components/`: app components. `components/ui/`: the primitives.
- `src/utils/`: the crypto (pure Rust, unit-tested natively) and `browser.rs`.

## Features and cfgs

- `ssr` (default) is the native side, `hydrate` the browser bundle. Browser-only code
  goes behind `#[cfg(feature = "hydrate")]`, or through `utils::browser`, which
  compiles to no-ops on the native side.
- Pages are rendered once, at build time. Anything random or browser-dependent must be
  set in an `Effect`, never while rendering, or it ends up in the HTML for everyone.

## UI

- Primitives follow rust-ui (`ui add <name>`, `ui_config.toml`) with shadcn class
  strings and controlled state. rust-ui's own helper crates need nightly, so `clx!` is
  vendored in `ui/macros.rs` and icons come from `icondata_lu` via `ui/icon.rs`.
- Theme: Catppuccin from tweakcn, as shadcn tokens in `style/tailwind.css`. Use token
  classes (`bg-card`, `text-muted-foreground`), never raw colours. To change the theme,
  replace the `:root` and `.dark` blocks.
- Fonts are self-hosted in `public/fonts`. The site promises that nothing leaves the
  browser: don't add third-party requests.
- Controls are native where possible (radio, select, range) for keyboard and screen readers.

## Crypto formats

People have stored hashes and payloads made by this site, so these must not change:

- Salted SHA: `hex(hash(password + salt_hex)) + salt_hex`.
- scrypt: `salt_hex:hash_hex`, without parameters.
- Better Auth scrypt: N=16384, r=16, p=1, 64 bytes, NFKC password, salt as hex text.
- Legacy AES-256-GCM: `base64(nonce)-base64(ciphertext + tag)`, key = SHA-256 of the passphrase.
- `{cipher}:{base64}`: Argon2id with an AEAD cipher. The layout is documented at the top of
  `utils/encrypt_argon2.rs`. The Argon2id settings are stored in the payload, so the defaults for new
  payloads can change. Any other change to the layout needs a new cipher name.

Hashing and key derivation block the main thread. `components::job::Job` waits one paint first so that the spinner shows.

## Commands

```sh
cargo leptos watch
cargo test --lib
cargo clippy --all-targets
cargo clippy --lib --no-default-features --features hydrate --target wasm32-unknown-unknown
cargo fmt
./scripts/build.sh
./scripts/test-browser.sh   # against the last production build
```

`app_checks.yml` runs all of these on pull requests. On `main`, `deploy.yml` runs them again and
publishes the site only if they pass.
