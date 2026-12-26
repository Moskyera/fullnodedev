#!/usr/bin/env bash
# The official node resolves relative INI paths beside its binary. Chain data
# is relative to the working directory, which the service isolates from HBIT.
set -euo pipefail
umask 077
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
if (( $# == 0 )); then
  cd "$here"
  config="$here/hacash.config.ini"
elif (( $# == 1 )) && [[ "$1" == /* ]]; then
  config=$1
else
  echo 'Usage: START-NODE.sh [/absolute/path/to/hacash-db1.config.ini]' >&2
  exit 2
fi
unset HBIT_WALLET_PASSWORD HBIT_WALLET_PASSWORD_FILE HBIT_NODE_API_TOKEN
export HACASH_DB_SYNC=1
python3 -I "$here/hbit-db1.py" --prepare "$config"
exec "$here/hacash" "$config"
