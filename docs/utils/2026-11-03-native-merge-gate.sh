#!/bin/bash
set -u
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
OUT=${1:?log directory}
TARGET=(--locked --target-dir "${TAIDE_NATIVE_TARGET_DIR:-$ROOT/experiments/native-shell-spike/target}")
if [ "${TAIDE_NATIVE_GATE_ONLINE:-0}" != 1 ]; then
    TARGET+=(--offline)
fi
APP_TIMEOUT_SECONDS=7200
CRATE_TIMEOUT_SECONDS=3600
STATUS=0
limit() {
    local seconds=$1
    shift
    if command -v timeout >/dev/null 2>&1; then
        timeout "$seconds" "$@"
    else
        "$@"
    fi
}
report() {
    echo "$1 $2"
    if [ "$2" != 0 ]; then
        STATUS=1
    fi
}
clippy() {
    local name=$1 crate=$2
    shift 2
    limit "$CRATE_TIMEOUT_SECONDS" cargo clippy --manifest-path "$ROOT/native/taide-native-$crate/Cargo.toml" --all-targets --no-deps "${TARGET[@]}" "$@" -- -D warnings >"$OUT/clippy/$name.log" 2>&1
    report "clippy-$name" $?
}
mkdir -p "$OUT"
cargo build --quiet --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" --example native-lsp-mock "${TARGET[@]}"
report lsp-mock $?
limit "$APP_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" "${TARGET[@]}" --no-fail-fast -- --test-threads=4 >"$OUT/app.log" 2>&1
app_status=$?
if [ "$app_status" -ne 0 ]; then
    limit "$APP_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" "${TARGET[@]}" --no-fail-fast -- --test-threads=1 >"$OUT/app-retry.log" 2>&1
    app_status=$?
fi
report app "$app_status"
limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" --features inspection "${TARGET[@]}" --lib --no-fail-fast -- --test-threads=4 emmet_tests sticky_definition_tests >"$OUT/app-inspection.log" 2>&1
report app-inspection $?
limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-ui/Cargo.toml" --features native-host,inspection "${TARGET[@]}" --no-fail-fast >"$OUT/ui.log" 2>&1
report ui $?
for crate in editor syntax; do
    limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-$crate/Cargo.toml" "${TARGET[@]}" --no-fail-fast >"$OUT/$crate.log" 2>&1
    report "$crate" $?
done
limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-terminal/Cargo.toml" --workspace "${TARGET[@]}" --no-fail-fast >"$OUT/terminal.log" 2>&1
report terminal $?
limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/Cargo.toml" -p taide-infra -p taide-model -p taide-file -p taide-git "${TARGET[@]}" --no-fail-fast >"$OUT/shared.log" 2>&1
report shared $?
cargo check --quiet --manifest-path "$ROOT/native/taide-remote-web/Cargo.toml" --target wasm32-unknown-unknown --lib --features web-entry "${TARGET[@]}" >"$OUT/remote-web.log" 2>&1
report remote-web $?
limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-remote-web/Cargo.toml" --features inspection "${TARGET[@]}" --no-fail-fast >"$OUT/remote-web-host.log" 2>&1
report remote-web-host $?
cargo check --quiet --manifest-path "$ROOT/native/taide-remote-web/tests/browser-probe/Cargo.toml" --target wasm32-unknown-unknown --lib "${TARGET[@]}" >"$OUT/remote-web-probe.log" 2>&1
report remote-web-probe $?
mkdir -p "$OUT/clippy"
clippy app app
clippy app-inspection app --features inspection
clippy ui ui --features native-host,inspection
for crate in editor syntax retained; do
    clippy "$crate" "$crate"
done
clippy terminal terminal --workspace
for crate in app ui editor syntax terminal; do
    cargo fmt --manifest-path "$ROOT/native/taide-native-$crate/Cargo.toml" -- --check >/dev/null 2>&1
    report "fmt-$crate" $?
done
for log in "$OUT"/*.log; do
    echo "== $(basename "$log") ok=$(grep -c '^test result: ok' "$log")"
    grep -E ' \.\.\. FAILED$|^error(\[|:)| has been running for over ' "$log" | sort -u
done
exit "$STATUS"
