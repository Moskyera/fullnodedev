HAC Miner - FULL PACKAGE (Linux x86_64)
By Mosky
=======================================

FOR: A new Ubuntu/Debian PC. Fullnode, miners and panel are included.

MAINNET DB1
-----------
Extract to a new folder. Start the bundled fullnode using the panel.
Use hacash-db1.ini and its separate hacash_mainnet_db1 data. Keep the
node API on 127.0.0.1:8080. Never copy a DB8 directory or its legacy INI.
Wait for the tip to synchronize and check your public reward address.
The full node is built from hacash/fullnode a22f762 (Hacash 1.4.1).

VERIFY THE WORKER
-----------------
If the log reports a GPU integrity error, stop the worker. In Settings
select No GPU and at least one CPU thread, then restart. Both packages
include poworker-cpu. Check the log for CPU work and confirm that the
reward address belongs to you.

Version 0.5.16 fixes incorrect GPU results reproduced on the RX 9070 XT.
Extract the entire archive into a new folder, including x16rs/opencl.
Look for "X16RS repeat=16 CPU/GPU integrity self-test passed" in the log.
HAC speeds count complete 16-round hashes. Run Auto Tune again before
comparing rates. Keep the CPU checks enabled on every device.

CHECK THE DOWNLOAD BEFORE YOU RUN IT
------------------------------------
These binaries can hold mining rewards and wallet keys. Every release is signed
by GitHub with build provenance attestation, and verifying it is the only check
that detects tampering. With the GitHub CLI (gh) installed, run this in the
folder holding the downloaded hacash-miner-full-linux-x86_64 .tar.gz:

  gh attestation verify <file>.tar.gz --repo Moskyera/fullnodedev

If verification fails, delete the file and do not run it.

The .sha256 files are NOT a signature. They only catch a truncated or corrupted
download, and they come from the same place as the archives, so a matching
checksum is not proof the file is genuine. The attestation is the real check.

QUICK START
-----------
1. Extract the .tar.gz archive.
2. Open a terminal in the extracted folder.
3. Run: ./SETUP-LINUX.sh
   If the file is not executable, run: bash SETUP-LINUX.sh
4. Enter your public reward address starting with 1. Never enter a private
   key. Check your hardware and settings before pressing Start.

HAC on GPU uses OpenCL. Detection and Auto Tune happen in the panel.
HAC on CPU uses poworker-cpu without OpenCL. Select No GPU and at least one
CPU thread. Both HAC workers read poworker.config.ini.
HACD requires a separate compatible diamond mining node.

IMPORTANT GPU DRIVER NOTE
-------------------------
SETUP-LINUX.sh can install the standard Linux libraries, but the GPU's OpenCL
driver comes from AMD/Intel/NVIDIA. For AMD Radeon, follow the current ROCm
Linux instructions and install the OpenCL runtime. Verify it with: ./list_opencl

RX 9070 / RX 9070 XT users should use a current AMD-supported Ubuntu + ROCm
combination from the official compatibility matrix.

MINER FLEET
-----------
On each remote panel enable Settings -> Miner Fleet -> LAN sharing. On the main
panel open Dashboard -> Manage miners and add its address and token. The Fleet
API is read-only and disabled by default.

Detailed help: MINING-LINUX.md

