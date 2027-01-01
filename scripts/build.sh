#!/usr/bin/env bash
# Production build: compiles the WASM bundle and CSS, then renders every page to
# static HTML in target/site, which GitHub Pages serves as is.
set -euo pipefail
cd "$(dirname "$0")/.."

# Content-hashed `/pkg/*` names: Cloudflare lets browsers keep .js/.css for hours
# but not .wasm, so fixed names could pair an old script with a new binary after
# a deploy (the page shows but never becomes interactive).
export LEPTOS_HASH_FILES=true

rm -rf target/site
cargo leptos build --release
./target/release/hash_tool_rs --ssg-only
ls -la target/site target/site/pkg
