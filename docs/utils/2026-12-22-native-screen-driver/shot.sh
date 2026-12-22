#!/bin/bash
set -euo pipefail

if [ "$#" -ne 4 ]; then
  echo "usage: shot.sh <parity-dir> <name> <target-dir> <scenario.json>" >&2
  exit 2
fi

PARITY="$1"
LANE="$PARITY/lanes/$2"
BINARY="$3/debug/native-screen-driver"
SCENARIO="$4"
LIMIT_SECONDS=300

mkdir -p "$LANE/shots" "$LANE/data" "$PARITY/claude"
rsync -a --delete "$PARITY/native-data-base/" "$LANE/data/"
if jq -e 'has("settings")' "$SCENARIO" > /dev/null; then
  jq -s '.[0] * .[1].settings' "$PARITY/native-data-base/settings.json" "$SCENARIO" > "$LANE/data/settings.json"
fi
jq --arg data "$LANE/data" --arg out "$LANE/shots" '.data_dir = $data | .out = $out' "$SCENARIO" > "$LANE/run.json"
CLAUDE_CONFIG_DIR="$PARITY/claude" RUST_BACKTRACE=1 exec perl -e 'alarm shift; exec @ARGV' "$LIMIT_SECONDS" "$BINARY" "$LANE/run.json"
