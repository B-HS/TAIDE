#!/bin/bash
set -u
DIR="${1:?marker directory}"
LIMIT_SECONDS=540
STEP_SECONDS=15
elapsed=0
while [ "$elapsed" -lt "$LIMIT_SECONDS" ]; do
    if [ -e "$DIR/cancelled" ]; then
        echo cancelled
        exit 0
    fi
    if [ -e "$DIR/ready" ]; then
        echo ready
        exit 0
    fi
    sleep "$STEP_SECONDS"
    elapsed=$((elapsed + STEP_SECONDS))
done
echo waiting
