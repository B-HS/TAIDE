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
PANIC_CONTEXT_LINES=4
PANIC_LINE_WIDTH=2000
PANIC_REPORT_LINES=60
CLIPPY_CONTEXT_LINES=8
CLIPPY_REPORT_LINES=200
COLOR_CODES=$'s/\x1b\\[[0-9;]*m//g'
STATUS=0
KNOWN_GROUPS=" app app-extra ui crates "
SELECTED=" ${TAIDE_NATIVE_GATE_GROUPS:-app app-extra ui crates} "
for group in $SELECTED; do
    case "$KNOWN_GROUPS" in
        *" $group "*) ;;
        *)
            echo "unknown gate group: $group" >&2
            exit 2
            ;;
    esac
done
if [ -z "${SELECTED// /}" ]; then
    echo "no gate group selected" >&2
    exit 2
fi
wants() {
    case "$SELECTED" in
        *" $1 "*) return 0 ;;
        *) return 1 ;;
    esac
}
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
if wants app || wants app-extra; then
    cargo build --quiet --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" --example native-lsp-mock "${TARGET[@]}"
    report lsp-mock $?
fi
if wants app; then
    limit "$APP_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" "${TARGET[@]}" --no-fail-fast -- --test-threads=4 >"$OUT/app.log" 2>&1
    report app $?
fi
if wants app-extra; then
    limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-app/Cargo.toml" --features inspection "${TARGET[@]}" --lib --no-fail-fast -- --test-threads=4 emmet_tests sticky_definition_tests >"$OUT/app-inspection.log" 2>&1
    report app-inspection $?
fi
if wants ui; then
    limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-ui/Cargo.toml" --features native-host,inspection "${TARGET[@]}" --no-fail-fast >"$OUT/ui.log" 2>&1
    report ui $?
fi
if wants crates; then
    for crate in editor syntax; do
        limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-$crate/Cargo.toml" "${TARGET[@]}" --no-fail-fast >"$OUT/$crate.log" 2>&1
        report "$crate" $?
    done
    limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-terminal/Cargo.toml" --workspace "${TARGET[@]}" --no-fail-fast >"$OUT/terminal.log" 2>&1
    report terminal $?
    limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/native/taide-native-retained/Cargo.toml" --workspace "${TARGET[@]}" --no-fail-fast >"$OUT/retained.log" 2>&1
    report retained $?
    limit "$CRATE_TIMEOUT_SECONDS" cargo test --manifest-path "$ROOT/Cargo.toml" -p taide-infra -p taide-model -p taide-file -p taide-git "${TARGET[@]}" --no-fail-fast >"$OUT/shared.log" 2>&1
    report shared $?
fi
mkdir -p "$OUT/clippy"
if wants app-extra; then
    clippy app app
    clippy app-inspection app --features inspection
fi
if wants ui; then
    clippy ui ui --features native-host,inspection
fi
if wants crates; then
    for crate in editor syntax retained; do
        clippy "$crate" "$crate"
    done
    clippy terminal terminal --workspace
fi
for crate in app ui editor syntax terminal; do
    case "$crate" in
        app) group=app-extra ;;
        ui) group=ui ;;
        *) group=crates ;;
    esac
    if wants "$group"; then
        cargo fmt --manifest-path "$ROOT/native/taide-native-$crate/Cargo.toml" -- --check >/dev/null 2>&1
        report "fmt-$crate" $?
    fi
done
for log in "$OUT"/*.log; do
    [ -e "$log" ] || continue
    echo "== $(basename "$log") ok=$(grep -c '^test result: ok' "$log")"
    grep -E ' \.\.\. FAILED$|^error(\[|:)| has been running for over ' "$log" | sort -u
    grep -A "$PANIC_CONTEXT_LINES" -E "^thread '.*panicked at " "$log" | cut -c "1-$PANIC_LINE_WIDTH" | head -n "$PANIC_REPORT_LINES"
done
for log in "$OUT"/clippy/*.log; do
    [ -e "$log" ] || continue
    findings=$(sed "$COLOR_CODES" "$log" | grep -A "$CLIPPY_CONTEXT_LINES" -E '^error' | head -n "$CLIPPY_REPORT_LINES")
    [ -n "$findings" ] || continue
    echo "== clippy/$(basename "$log")"
    echo "$findings"
done
exit "$STATUS"
