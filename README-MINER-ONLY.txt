HAC Miner - WORKERS ONLY (Windows x64)
By Mosky
======================================

FOR: You have a compatible pool or an existing mining node.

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
folder holding the downloaded hacash-miner-only-windows-x64 .zip:

  gh attestation verify <file>.zip --repo Moskyera/fullnodedev

If verification fails, delete the file and do not run it.

The .sha256 files are NOT a signature. They only catch a truncated or corrupted
download, and they come from the same place as the archives, so a matching
checksum is not proof the file is genuine. The attestation is the real check.

QUICK START
-----------
1. Extract ZIP to a folder
2. Run SETUP-MINER.bat
3. Open miner-panel.exe and choose:
   - HAC: OpenCL GPU is detected automatically; Auto Tune is available.
   - HAC on CPU: select No GPU and at least one CPU thread.
   - HACD: CPU/full-node mining; choose CPU threads (OpenCL is not used).
4. Enter your public reward address starting with 1. Never enter a private
   key. Check your settings before pressing Start.

INCLUDED
--------
  miner-panel.exe  GUI
  poworker.exe     HAC miner
  poworker-cpu.exe HAC CPU worker without OpenCL, using poworker.config.ini
  diaworker.exe    HACD miner
  list_opencl.exe  GPU device list
  diagnose_opencl.exe  GPU diagnostics and automatic selection
  x16rs/opencl/    OpenCL kernels

MINER FLEET (MULTIPLE MINERS)
-----------------------------
1. On each remote panel: Settings → Miner Fleet → enable LAN sharing.
2. Copy its LAN address/port and access token.
3. On the main panel: Dashboard → Manage miners → Add miner.
The dashboard totals hashrate, online panels, power and daily cost. The LAN API is read-only and disabled by default.

NOT INCLUDED (you must have these)
----------------------------------
  A compatible mining node or a payout pool is required.

Default connect: 127.0.0.1:8080

CLEAN PC?
---------
Download hacash-miner-full-windows-x64*.zip instead.
