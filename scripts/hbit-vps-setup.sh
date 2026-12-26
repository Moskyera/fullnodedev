#!/usr/bin/env bash
# Offline checks only. Create the blank node profile once. Leave the wallet,
# accounting, password, chain data and all running services alone.
set -euo pipefail
umask 077
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

fail=0
bad() { printf 'FAIL  %s\n' "$*" >&2; fail=1; }
for file in hacash hbit-pool-server hbit-pool-payout START-NODE.sh hbit-wait-for-node.sh; do
  [[ -f "$file" && -x "$file" ]] || bad "$file is missing or not executable."
done
for file in hacash.config.ini.example hbit-db1.py DEPLOY.md; do
  [[ -f "$file" && -r "$file" ]] || bad "$file is missing or unreadable."
done
[[ "$(uname -s)" == Linux && "$(uname -m)" == x86_64 ]] || bad "Use Linux x86_64 for this archive."
command -v python3 >/dev/null || bad "Install Python 3.8 or newer for the DB1 checks."
avail_gb=$(df -Pk . | awk 'NR==2 {print int($4/1048576)}')
[[ "${avail_gb:-0}" -ge 10 ]] || bad "Provide at least 10 GB of free space and monitor chain growth."
if (( fail )); then exit 1; fi

if [[ -L hacash.config.ini ]]; then
  bad "Use a regular hacash.config.ini in this directory."
  exit 1
fi
if [[ ! -e hacash.config.ini ]]; then
  cp -n hacash.config.ini.example hacash.config.ini
  echo 'Created hacash.config.ini with a blank reward. Edit it and run this check again.'
fi
if [[ ! -f hacash.config.ini ]]; then
  bad "Expected a regular hacash.config.ini."
  exit 1
fi
if grep -qiE '^[[:space:]]*fast_sync[[:space:]]*=[[:space:]]*true' hacash.config.ini; then
  bad "Keep fast_sync = false so the node checks proof of work while synchronizing."
  fail=1
else
  python3 -I ./hbit-db1.py --check hacash.config.ini || fail=1
fi
if [[ -n "${HBIT_NODE_API_TOKEN:-}" ]]; then
  bad "Unset HBIT_NODE_API_TOKEN. This node supports only the local profile in DEPLOY.md."
fi

password_file=${HBIT_WALLET_PASSWORD_FILE:-}
if [[ -n "${HBIT_WALLET_PASSWORD:-}" && -n "$password_file" ]]; then
  bad "Configure only one pool passphrase source."
elif [[ -n "$password_file" ]]; then
  if [[ ! -f "$password_file" || -L "$password_file" || ! -r "$password_file" || ! -s "$password_file" ]]; then
    bad "HBIT_WALLET_PASSWORD_FILE must name a readable, nonempty regular file."
  elif [[ ! -O "$password_file" || ! "$(stat -c '%a' -- "$password_file")" =~ ^[46]00$ ]]; then
    bad "The passphrase file must belong to this user and have mode 0400 or 0600."
  fi
elif [[ -z "${HBIT_WALLET_PASSWORD:-}" ]]; then
  bad "Set HBIT_WALLET_PASSWORD_FILE in this shell before starting the pool. Read DEPLOY.md first."
fi
if (( fail )); then
  echo 'Fix the settings above and rerun ./SETUP-POOL.sh. Nothing has started.' >&2
  exit 1
fi

cat <<'NEXT'
Checks passed. HBIT will validate the passphrase at startup.
For an upgrade, stop here and follow DEPLOY.md to retain the original pool identity.

1. Open a separate terminal without the pool password, enter this directory
   and run the node. Leave that terminal open.
     ./START-NODE.sh
   This uses the isolated DB1 directory and HACASH_DB_SYNC=1.
2. In this terminal, wait for a recent mainnet block and a matching template.
     ./hbit-wait-for-node.sh http://127.0.0.1:8080 0
   Compare the printed height and hash with an independent, trusted source.
3. For a new private pool only, keep the same passphrase setting and run
     ./hbit-pool-server http://127.0.0.1:8080 pool-wallet.key 127.0.0.1:9777 20 mainnet 300
   Confirm the pool address and ENCRYPTED status. Back up the wallet, ledger
   and settlement lock together before allowing any miners. Read POOL-OPERATOR.md.
NEXT
