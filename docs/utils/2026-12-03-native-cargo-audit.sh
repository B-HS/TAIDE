#!/bin/bash
set -u
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
OUT=${1:?output directory}
LOCK_DIRECTORIES=(
    .
    native/taide-native-app
    native/taide-native-ui
    native/taide-native-editor
    native/taide-native-syntax
    native/taide-native-terminal
    native/taide-native-retained
    native/taide-remote-web
)
STATUS=0
FETCH_FLAG=
mkdir -p "$OUT"
for directory in "${LOCK_DIRECTORIES[@]}"; do
    name=$(echo "$directory" | tr '/.' '--')
    cargo audit $FETCH_FLAG --json --file "$ROOT/$directory/Cargo.lock" >"$OUT/$name.json" 2>"$OUT/$name.stderr"
    code=$?
    echo "$directory $code"
    if [ "$code" != 0 ]; then
        STATUS=1
    fi
    FETCH_FLAG=--no-fetch
done
exit "$STATUS"
