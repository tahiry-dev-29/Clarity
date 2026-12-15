#!/usr/bin/env bash
set -euo pipefail

project_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project_root"

if ! command -v cargo >/dev/null 2>&1; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust/Cargo is required to build Clarity." >&2
  exit 1
fi

cargo build --release "$@"
printf 'Release binary: %s/target/release/clarity\n' "$project_root"
