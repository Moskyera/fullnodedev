#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
unset HACASH_DATA_DIR
export HACASH_DB_SYNC=1
echo 'Mainnet DB1. Check http://127.0.0.1:8080/status after startup.'
echo 'Stop with Ctrl+C and wait for the node to finish writing to disk.'
exec ./bin/fullnode "$PWD/hacash-db1.ini"
