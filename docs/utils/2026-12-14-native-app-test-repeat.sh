#!/usr/bin/env bash
set -u

if [ "$#" -lt 5 ]; then
  echo "usage: $0 <manifest-path> <target-dir> <test-filter> <count> <test-threads> [--features=<list>] [extra libtest args...]" >&2
  exit 2
fi

manifest="$1"
target="$2"
filter="$3"
count="$4"
threads="$5"
shift 5

cargo_args=()
test_args=()
for arg in "$@"; do
  case "$arg" in
    --features=*) cargo_args+=("$arg") ;;
    *) test_args+=("$arg") ;;
  esac
done

log="$target/test-repeat-last.log"
failed=0
for run in $(seq 1 "$count"); do
  started=$(date +%s)
  cargo test --quiet --manifest-path "$manifest" --lib --locked --offline --target-dir "$target" \
    ${cargo_args[@]+"${cargo_args[@]}"} -- "$filter" --test-threads="$threads" \
    ${test_args[@]+"${test_args[@]}"} >"$log" 2>&1
  status=$?
  elapsed=$(( $(date +%s) - started ))
  result=$(grep -E "^test result:" "$log" | tail -n 1)
  if [ "$status" -eq 0 ]; then
    echo "run $run/$count: ok (${elapsed}s) $result"
  else
    failed=$((failed + 1))
    echo "run $run/$count: FAILED exit=$status (${elapsed}s) $result"
    grep -E -A 3 "panicked at|^error" "$log" | sed 's/^/    /'
  fi
done
echo "summary: $((count - failed)) ok, $failed failed, filter=$filter, test-threads=$threads"
[ "$failed" -eq 0 ]
