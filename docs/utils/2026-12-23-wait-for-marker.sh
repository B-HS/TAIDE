#!/bin/bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: wait-for-marker.sh <marker file>" >&2
  exit 2
fi

LIMIT_SECONDS=540
INTERVAL_SECONDS=5
elapsed=0
while [ "$elapsed" -lt "$LIMIT_SECONDS" ]; do
  if [ -s "$1" ]; then
    head -n 1 "$1"
    exit 0
  fi
  sleep "$INTERVAL_SECONDS"
  elapsed=$((elapsed + INTERVAL_SECONDS))
done
echo waiting
