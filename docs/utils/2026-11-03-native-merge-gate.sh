#!/bin/bash
set -u
ROOT=/Users/hyunseokbyun/development/TAIDE
OUT=${1:?log directory}
TARGET=(--locked --offline --target-dir "$ROOT/experiments/native-shell-spike/target")
APP_TIMEOUT_SECONDS=7200
CRATE_TIMEOUT_SECONDS=3600
mkdir -p "$OUT"
cargo build --quiet --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" --example native-lsp-mock "${TARGET[@]}"
echo "lsp-mock $?"
timeout "$APP_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" "${TARGET[@]}" --no-fail-fast -- --test-threads=4 >"$OUT/app.log" 2>&1
echo "app $?"
timeout "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" --features inspection "${TARGET[@]}" --lib --no-fail-fast -- --test-threads=4 emmet_tests sticky_definition_tests >"$OUT/app-inspection.log" 2>&1
echo "app-inspection $?"
timeout "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-ui/Cargo.toml" --features native-host,inspection "${TARGET[@]}" --no-fail-fast >"$OUT/ui.log" 2>&1
echo "ui $?"
for crate in editor syntax terminal; do
    timeout "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-$crate/Cargo.toml" "${TARGET[@]}" --no-fail-fast >"$OUT/$crate.log" 2>&1
    echo "$crate $?"
done
timeout "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/Cargo.toml" -p taide-infra -p taide-file -p taide-git "${TARGET[@]}" --no-fail-fast >"$OUT/shared.log" 2>&1
echo "shared $?"
cargo check --quiet --manifest-path "$ROOT/native/taide-remote-web/Cargo.toml" --target wasm32-unknown-unknown --lib "${TARGET[@]}" >"$OUT/remote-web.log" 2>&1
echo "remote-web $?"
for crate in app ui editor syntax terminal; do
    cargo fmt --manifest-path "$ROOT/native/taide-native-$crate/Cargo.toml" -- --check >/dev/null 2>&1
    echo "fmt-$crate $?"
done
for log in "$OUT"/*.log; do
    echo "== $(basename "$log") ok=$(grep -c '^test result: ok' "$log")"
    grep -E ' \.\.\. FAILED$|^error(\[|:)| has been running for over ' "$log" | sort -u
done
