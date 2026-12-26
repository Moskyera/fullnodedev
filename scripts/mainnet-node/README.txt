Hacash mainnet 1.4.1 | DB1 | Windows and Linux x64

This package builds the Hacash project's fullnode binary at the source commit
listed in SOURCE-COMMIT.txt. GitHub build provenance is issued by Moskyera/fullnodedev.

1. Before opening the archive, check its .sha256 file and run
   gh attestation verify <archive> --repo Moskyera/fullnodedev
2. Extract into a fresh writable folder on a local disk. Stay in that folder.
   The mainnet configuration is included. Do not reuse legacy settings, a
   DB8 directory, or the database of a running wallet. Leave HACASH_DATA_DIR
   unset. Use a separate port if another program is already using 8080.
3. Windows: double-click START-NODE.bat.
   Linux: bash START-NODE.sh
   Always use the launcher. It sets HACASH_DB_SYNC=1 to keep synchronous writes enabled.
   The data folder is hacash_mainnet_db1 next to the launcher. Do not run two copies.
   If initial sync is busy, Ctrl+C can take a minute to complete.
   If the node reports a storage mismatch, stop and preserve the original
   database. Re-extract into a new folder for a fresh sync. Never remove
   verification checks or reuse a damaged directory.
4. Visit http://127.0.0.1:8080/status on this computer. Expect chain_id 0.
   Check for peers and increasing height. Initial sync can take time. Check
   the tip height and hash against an independent source before using funds.
   Visit http://127.0.0.1:8080/query/block/intro?height=1 after synchronization
   begins. The Hacash mainnet block-one hash is
   001e231cb03f9938d54f04407797b8188f0375eb10f0bcb426dccae87dcadb56
5. Stop with Ctrl+C and wait for the process to exit before copying data.

The HTTP API has no access token. Keep it on loopback. Outbound P2P uses
TCP 3337. No inbound P2P port is needed. Mining is disabled. Never put a
private key or wallet recovery phrase into this configuration.

This node uses /status. It does not expose the legacy HPAY Fast Pay Hub
capabilities API. For mining, select a compatible mainnet miner package.
