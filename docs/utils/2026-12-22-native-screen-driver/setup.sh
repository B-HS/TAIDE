#!/bin/bash
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: setup.sh <parity-dir> <name> <worktree>" >&2
  exit 2
fi

SOURCE="$(cd "$(dirname "$0")" && pwd)/driver"
CRATE="$1/drivers/$2"
WORKTREE="$3"

mkdir -p "$CRATE/src" "$1/lanes/$2/scenarios" "$1/lanes/$2/shots" "$1/lanes/$2/compare"
cp "$SOURCE/src/main.rs" "$CRATE/src/main.rs"
sed "s|@WORKTREE@|$WORKTREE|g" "$SOURCE/Cargo.toml.template" > "$CRATE/Cargo.toml"
cp "$WORKTREE/native/taide-native-app/Cargo.lock" "$CRATE/Cargo.lock"
mkdir -p "$1/lanes/$2/rust-sample/src"
cp "$(dirname "$SOURCE")/rust-sample/Cargo.toml.template" "$1/lanes/$2/rust-sample/Cargo.toml"
cp "$(dirname "$SOURCE")/rust-sample/src/main.rs" "$1/lanes/$2/rust-sample/src/main.rs"
echo "$CRATE"
