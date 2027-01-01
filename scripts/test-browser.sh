#!/usr/bin/env bash
# Browser tests against the production build. Run scripts/build.sh first.
set -euo pipefail
cd "$(dirname "$0")/.."

uv=(uv run --no-project --with pytest==9.2.0 --with pytest-playwright==0.10.0 --with playwright==1.66.1)
# `--with-deps` also installs system libraries (with sudo), so only CI asks for it.
"${uv[@]}" playwright install ${CI:+--with-deps} --only-shell chromium
"${uv[@]}" pytest -p no:cacheprovider tests/browser "$@"
