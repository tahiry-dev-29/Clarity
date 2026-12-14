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

if ! cargo deb --version >/dev/null 2>&1; then
  echo "Installing cargo-deb..."
  cargo install cargo-deb
fi

cargo build --release
cargo deb --no-build

shopt -s nullglob
packages=(target/debian/clarity_*.deb)
if ((${#packages[@]} == 0)); then
  echo "No Clarity package found in target/debian." >&2
  exit 1
fi

latest_package="${packages[0]}"
for package in "${packages[@]:1}"; do
  if [[ "$package" -nt "$latest_package" ]]; then
    latest_package="$package"
  fi
done

echo "Installing release package: $latest_package"
sudo apt install --reinstall "./$latest_package"
