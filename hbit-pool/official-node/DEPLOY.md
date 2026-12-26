# HBIT Pool 0.2.5 on Linux x86_64

The archive includes HBIT and the [official Hacash full node 1.4.1](https://github.com/hacash/fullnode/tree/a22f7622971c9f514d2798e6738b2d88303725c4) named `hacash`. The two commit IDs are in `SOURCE-COMMIT.txt` and `NODE-SOURCE-COMMIT.txt`. Verify the archive and attestation as described in `POOL-OPERATOR.md` before using any files. Use Bash, Python 3.8+ and a dedicated account on a trusted host. Reserve at least 10 GB of free space and monitor growth.

**Upgrading an existing pool?** Read “Preserve your pool” below first. The following walkthrough assumes a new pool with no existing miners or funds. The DB1 package has no verified end-to-end mainnet discovery, maturity or payout. Keep your trial private.

## First run in two terminals

1. **Prepare the node.** In a freshly extracted directory, run the following once.

   ```bash
   umask 077
   cp -n hacash.config.ini.example hacash.config.ini
   ```

   Edit `hacash.config.ini`. Put your own **public mainnet address** after `reward =` in `[miner]`. Verify it against your wallet. Leave the other settings in place. Never enter private keys or a passphrase here. The node serves templates for HBIT. HBIT builds its own coinbase paying its separate settlement wallet.

2. **Prepare the pool in terminal A.** Under your own account, create a private file outside the archive containing only a strong, unique passphrase on one line. Keep an offline copy. A new password cannot unlock an older wallet. Use a private editor, keeping the password out of command history. For a file named `.hbit-passphrase` in your home directory, run

   ```bash
   chmod 600 "$HOME/.hbit-passphrase"
   unset HBIT_WALLET_PASSWORD HBIT_NODE_API_TOKEN HACASH_DATA_DIR
   export HBIT_WALLET_PASSWORD_FILE="$HOME/.hbit-passphrase"
   ./SETUP-POOL.sh
   ```

   The check starts no services and reads no passphrase. Keep this terminal open. HBIT will validate the passphrase at startup.

3. **Start the node in terminal B.** Enter the same extracted directory in a separate shell without pool credentials.

   ```bash
   unset HACASH_DATA_DIR
   ./START-NODE.sh
   ```

   Keep this running. The wrapper sets `HACASH_DB_SYNC=1` for synchronous writes and uses a new `./hbit-mainnet-db1/` folder. Use the wrapper on every restart. Keep HTTP port 8080 on loopback. This node has no API token authentication. Port 3337 is for node peers.

4. **Wait in terminal A.** The final argument is a timeout in seconds. Zero waits until ready or interrupted.

   ```bash
   ./hbit-wait-for-node.sh http://127.0.0.1:8080 0
   ```

   The check requires mainnet block 1, a recent tip and a matching work template. It cannot prove synchronization. Compare the printed height and hash at that height with an independent, trusted source. Wait for the node to catch up if they differ. If the check stalls, inspect terminal B for configuration errors, peer connections and height progress. Check the system clock and make sure no other node occupies 8080 or 3337.

5. **Start a new private pool in terminal A.** Confirm the passphrase setting is still present in this shell.

   ```bash
   test -n "${HBIT_WALLET_PASSWORD_FILE:-}" && \
     ./hbit-pool-server http://127.0.0.1:8080 pool-wallet.key 127.0.0.1:9777 20 mainnet 300
   ```

   Check the reported pool address, `ENCRYPTED` status and mainnet height. From another shell inspect `http://127.0.0.1:9777/terms`. Stop and back up the pool before accepting miners. Read the firewall, share difficulty, payout and recovery sections of `POOL-OPERATOR.md` first. Keep 8080 private at all times. Stop the pool before stopping the node and allow both to exit cleanly.

## Preserve your pool

- Stop the server and any payout process. Back up the entire pool directory, including `pool-wallet.key`, `pool-wallet.key.state.json` and `pool-wallet.key.settle.lock`, as one consistent set. Preserve the existing passphrase separately. Never discard an accounting halt or delete a settlement lock. Follow `POOL-OPERATOR.md` for recovery.
- Extract the new archive separately. Stop the old node before using its ports. Start a **fresh** chain sync with the new DB1 example. Never reuse DB8 data, rename a chain folder, set `HACASH_DATA_DIR` or copy the old configuration. The wrapper refuses unrecognized nonempty folders. Leave old node data intact.
- Upgrade both HBIT binaries together. Keep the existing working directory, wallet path, passphrase source and share settings. A new wallet path creates a new pool identity. Confirm the original pool address after the restart. Keep miners disconnected until you have verified the tip and balances.

## Optional systemd installation

For a fresh service installation, use the following **instead of** the manual pool start. The service and manual paths are separate. The commands assume a dedicated system user and group both named `hbit`, a reviewed copy of `hacash.config.ini` from step 1 and a protected passphrase file from step 2. They reuse service names, so check for previous installations before copying anything. Do not overwrite any existing passphrase, wallet or ledger.

The packaged pool unit listens on **all interfaces on port 9777**. Block incoming traffic first. For private testing, change its listen argument to `127.0.0.1:9777` before installation. Only allow the intended miners after completing the private checks.

```bash
sudo install -d -m 755 /opt/hbit/bin /opt/hbit/docs
sudo install -d -m 750 -o root -g hbit /etc/hbit
sudo install -d -m 700 -o hbit -g hbit /var/lib/hbit/node-db1 /var/lib/hbit/pool
sudo install -m 755 hacash START-NODE.sh hbit-wait-for-node.sh hbit-pool-server hbit-pool-payout /opt/hbit/bin/
sudo install -m 644 hbit-db1.py /opt/hbit/bin/
sudo install -m 644 DEPLOY.md POOL-OPERATOR.md POOL-README.md /opt/hbit/docs/
sudo install -m 640 -o root -g hbit hacash.config.ini /etc/hbit/hacash-db1.config.ini
sudo install -m 400 -o hbit -g hbit "$HOME/.hbit-passphrase" /etc/hbit/wallet-passphrase
sudo install -m 644 systemd/hacash-node.service systemd/hbit-pool.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl start hacash-node
sudo journalctl -u hacash-node -f
```

Leave the log viewer with Ctrl+C. Run the readiness check from step 4 and independently verify the tip. Start the pool only after the firewall and original wallet path are confirmed.

```bash
sudo systemctl start hbit-pool
sudo journalctl -u hbit-pool -f
```

The node works under `/var/lib/hbit/node-db1/` with `HACASH_DB_SYNC=1`. The pool works under `/var/lib/hbit/pool/`. Verify the startup report before enabling either service at boot. Stop the pool first during maintenance. The repository's legacy Docker configuration is separate from this package.
