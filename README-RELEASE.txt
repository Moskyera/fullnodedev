HAC Miner - FULL PACKAGE (Windows x64)
By Mosky
======================================

FOR: Clean PC — everything in one ZIP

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

Version 0.5.15 fixes incorrect GPU results reproduced on the RX 9070 XT.
Extract the entire archive into a new folder, including x16rs/opencl.
Look for "X16RS repeat=16 CPU/GPU integrity self-test passed" in the log.
HAC speeds count complete 16-round hashes. Run Auto Tune again before
comparing rates. Keep the CPU checks enabled on every device.

CHECK THE DOWNLOAD BEFORE YOU RUN IT
------------------------------------
These binaries can hold mining rewards and wallet keys. Every release is signed
by GitHub with build provenance attestation, and verifying it is the only check
that detects tampering. With the GitHub CLI (gh) installed, run this in the
folder holding the downloaded hacash-miner-full-windows-x64 .zip:

  gh attestation verify <file>.zip --repo Moskyera/fullnodedev

If verification fails, delete the file and do not run it.

The .sha256 files are NOT a signature. They only catch a truncated or corrupted
download, and they come from the same place as the archives, so a matching
checksum is not proof the file is genuine. The attestation is the real check.

QUICK START
-----------
1. Extract ZIP to a folder (e.g. C:\HacashMiner)
2. Run SETUP.bat
3. Open miner-panel.exe and choose:
   - HAC: OpenCL GPU is detected automatically; Auto Tune is available.
   - HAC on CPU: select No GPU and at least one CPU thread.
   - HACD requires a separate compatible diamond mining node.
4. Enter your public reward address starting with 1. Never enter a private
   key. Check your settings before pressing Start.

INCLUDED
--------
  fullnode.exe       Fullnode (solo RPC port 8080)
  miner-panel.exe  GUI setup + dashboard
  poworker.exe     HAC block miner
  poworker-cpu.exe HAC CPU worker without OpenCL, using poworker.config.ini
  diaworker.exe    HACD diamond miner
  list_opencl.exe  GPU platform/device list
  diagnose_opencl.exe  GPU diagnostics and automatic selection
  SETUP.bat        First-time setup
  x16rs/opencl/    OpenCL kernels

MINER FLEET (MULTIPLE MINERS)
-----------------------------
1. On each remote panel: Settings → Miner Fleet → enable LAN sharing.
2. Copy its LAN address/port and access token.
3. On the main panel: Dashboard → Manage miners → Add miner.
The dashboard totals hashrate, online panels, power and daily cost. The LAN API is read-only and disabled by default.

ALREADY HAVE FULLNODE?
----------------------
Download hacash-miner-only-windows-x64*.zip (smaller, no fullnode.exe)

REQUIREMENTS
------------
  Windows 10/11 x64
  For HAC GPU mining: GPU drivers with OpenCL (CUDA is not used or required)
  For HACD: CPU + synchronized fullnode
  Visual C++ Redistributable 2015-2022 x64 (SETUP.bat can install)
