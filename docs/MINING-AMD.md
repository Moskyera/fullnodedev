# AMD GPU + Ryzen CPU mining (HAC & HACD)

This Mosky HAC miner uses **OpenCL**. AMD Radeon, NVIDIA and Intel OpenCL devices are supported; CUDA is intentionally not part of the release.

HACD mining is CPU/fullnode-only and never uses OpenCL.

## What mines what

| Asset | Worker | Hardware path |
|-------|--------|---------------|
| **HAC** (blocks) | `poworker` | OpenCL GPU, with optional CPU assist |
| **HAC** (blocks) | `poworker-cpu` | CPU only, no OpenCL loader needed |
| **HACD** (diamonds) | `diaworker` | CPU/fullnode only |

## If GPU verification fails

The worker checks the best result and every reported GPU share on the CPU. If any check fails, it discards the entire GPU batch and disables that device for the session. Other working GPUs and configured CPU threads can continue. The affected worker waits half a second between small CPU batches of up to 64 nonces. This limited recovery can still produce a valid result, so a successful submission alone cannot confirm that a GPU is working.

Version 0.5.16 corrects a SHA-512 buffer overrun reproduced on a Radeon RX 9070 XT with AMD OpenCL 3686.0. Extract the entire release into a new folder and run Auto Tune again. If a device still fails a check, switch to CPU mode.

1. Stop the worker and open **Settings**.
2. Choose **No GPU** and start with **one CPU thread**.
3. Check your reward address and connection settings, then press **Start**. Look for CPU activity in the dashboard.

The dashboard keeps the warning visible until the next worker session. A failed startup self-test also excludes that device. If no GPU passes the startup checks, the worker stops. The panel waits for a manual start after an integrity failure.

### Offline verification for maintainers

The Windows RX 9070 XT check used AMD-APP 3686.0 with no CPU assist.
The fixed-work test used height 800,000, four headers, four warm-up batches
and nine runs of twelve batches each. At 64 × 256 × 64 the median was
26.37 MH/s. A separate timed run completed 475,004,928 full hashes in
18.030 seconds including CPU verification of 453 batch winners (26.35 MH/s).
These measurements describe this card and driver. They do not predict pool payouts.

To repeat the timed check in PowerShell, select one OpenCL device, then run
the following commands in the extracted folder.

```powershell
$env:HACASH_REPEAT16_BENCH_SECONDS = "30"
try { .\poworker.exe } finally { Remove-Item Env:\HACASH_REPEAT16_BENCH_SECONDS }
```

These focused tests use simulated failures and fixed inputs. They require no pool connection, wallet, or active mining. The OpenCL build needs the OpenCL development library.

```sh
cargo test --locked --offline -p app --lib --features ocl -- gpu_oom::tests mining_batch::tests opencl_gpu::init::tests
cargo test --locked --offline -p miner-panel -- dashboard::tests i18n::dash_label_tests
```

## Quick start (Linux)

See **[MINING-LINUX.md](MINING-LINUX.md)** for full Debian/Ubuntu/ROCm setup.

```bash
chmod +x scripts/mining-amd/*.sh
./scripts/mining-amd/build-amd-miner.sh
./scripts/mining-amd/install-configs.sh
./scripts/mining-amd/list-opencl-devices.sh
./scripts/mining-amd/start-amd-hac-mining.sh
```

## Quick start (Windows)

**End users (GitHub Releases):**

- **`hacash-miner-full-windows-x64*.zip`** for a clean PC: fullnode + miners + panel → run `SETUP.bat`
- **`hacash-miner-only-windows-x64*.zip`** when you already have a fullnode: run `SETUP-MINER.bat`

**Maintainers:** push a new SemVer tag such as `vX.Y.Z`, or run **Actions → Release (Windows + Linux miners) → Run workflow** for artifacts without publishing a tagged release.

1. Install a current **AMD Adrenalin** driver with its OpenCL runtime.
2. Build miners with OpenCL:
   ```bat
   scripts\mining-amd\BUILD-AMD-MINER.bat
   ```
3. Install AMD-tuned configs:
   ```bat
   scripts\mining-amd\INSTALL-CONFIGS.bat
   ```
4. List your GPU platform/device IDs:
   ```bat
   scripts\mining-amd\LIST-OPENCL-DEVICES.bat
   ```
5. Configure the workers (or use the panel):
   - HAC `poworker.config.ini`: set OpenCL `platform_id` / `device_ids`
   - HACD `diaworker.config.ini`: leave `supervene = 0` to fit the machine
     (every logical CPU but two); GPU keys stay disabled
6. Run fullnode (`hacash.exe`) with RPC enabled (`[server] enable = true`).
7. Start mining:
   ```bat
   scripts\mining-amd\START-AMD-HAC-MINING.bat
   scripts\mining-amd\START-AMD-HACD-MINING.bat
   ```

## Fullnode config

For both reward fields, use your own **public receiving address starting
with `1`**. Never enter a private key. Replace the placeholders below before
enabling mining.

### HAC block rewards

```ini
[miner]
enable = true
reward = YOUR_HAC_PUBLIC_ADDRESS
```

### HACD diamonds (required for diaworker)

```ini
[diamondminer]
enable = true
reward = YOUR_HACD_PUBLIC_ADDRESS
```

HACD also requires a separate private `bid_password` for the bidding account.
See the [mainnet diamond setup](../mainnet-configs/MAINNET-DIAMOND.md) before enabling it.

HACD mining is CPU/fullnode-only. In `diaworker.config.ini`, keep
`use_opencl = false`. Leave `supervene = 0` and the worker takes every logical
CPU but two, which is measured to be roughly 20x one thread on a 32-thread CPU;
set a number only to take less.

## HAC GPU section reference

The packaged first-run baseline is deliberately conservative. The panel detects the actual GPU, applies its architecture limits and Auto Tune measures the selected mode.

```ini
[gpu]
use_opencl = true
cpu_assist = true
gpu_profile = amd_balanced
platform_id = 0
device_ids = 0
opencl_dir = ../../x16rs/opencl/
work_groups = 64
local_size = 256
unit_size = 64
```

### Nominal profile candidates (`gpu_profile`)

These are generic starting candidates. Runtime device limits always win, and Auto Tune writes the exact measured values.

| Profile | Nominal work_groups | Nominal unit_size | Purpose |
|---------|---------------------|-------------------|---------|
| `amd_eco` | 768 | 128 | Low-power candidate |
| `amd_balanced` | 1024 | 128 | General AMD baseline |
| `amd_profit` | 1536 | 96 | Efficiency candidate |
| `amd_performance` | 2048 | 96 | Performance candidate for older RX architectures |
| `amd_max` | 4096 | 128 | Aggressive generic candidate; use only through Auto Tune |

**RX 9070 XT / gfx1201** uses the RDNA4 preset. Start with `64 × 256 × 64` and run Auto Tune on the selected card. The preset allows 32 to 64 work groups and up to 192 nonces per thread. Keep the OpenCL local size at 256.

The worker checks the maximum buffer size reported by the driver. On allocation or resource errors it retries with fewer work groups down to the device floor. Each attempt must pass CPU verification. A wrong hash disables the card for this session.

Auto Tune is fail-closed for more than one selected GPU because one INI currently stores one shared WG/US pair. Use one `poworker` instance/config per GPU, especially for heterogeneous cards, and aggregate them with Miner Fleet.

### Cost-aware mining (`[efficiency]`)

```ini
[efficiency]
mode = profit              ; eco | profit | max
power_cost_kwh = 0.15
gpu_watts = 0              ; 0 = estimate from profile
hac_price = 0              ; set for estimated net EUR/day
dynamic_supervene = true
supervene_min = 2
supervene_max = 10
oom_fallback = true
max_temp_c = 0             ; off by default
throttle_work_groups = 32
thermal_gpu_index = 0
thermal_file =
idle_start_hour = 255
benchmark_seconds = 0      ; the panel controls Auto Tune
```

On Windows, the RX 9070 XT uses the AMD driver sensor with the same PCI bus, device and function as the selected OpenCL card. The reading is the highest available edge, memory or hotspot temperature. On Linux, check the selected AMD SMI index. A configured `thermal_file` takes precedence for a single card. It accepts degrees Celsius or a Linux hwmon `tempN_input` value in millidegrees.

With a positive `max_temp_c`, the worker needs a matching sensor. Live mining reduces work at the limit and pauses five degrees above it. Three missed samples trigger a conservative cap. The offline 16-round benchmark stops at the limit or if the selected sensor stops reporting. A zero limit leaves live monitoring in reporting mode.

Hashrate units are selected automatically (`H/s`, `kH/s` or `MH/s`). Watts, kH/J and daily values are estimates unless an external telemetry source is supplied.

Scripts:
- `CONFIGURE-MINING.bat`: pick CPU + GPU
- `BENCHMARK-AMD.bat`: run the benchmark helper

Use the panel Auto Tune for GPU WG/US values. `TUNE-AMD-EFFICIENCY.bat` only adjusts basic CPU `supervene` settings.

### HAC hybrid mining

With `cpu_assist = true`, the GPU runs OpenCL and Ryzen threads mine on CPU **in parallel**, better total hashrate than GPU-only.

## AMD optimizations

When AMD is detected, the OpenCL compiler enables the `amd_bfe` path (`NO_AMD_OPS=0`). Cache names include the sanitized device, device id, architecture and optional diamond suffix: `DeviceName_<id>_<arch>[_dia].bin`.

Every OpenCL block device must pass a 16-round test using its production kernel. The worker checks up to 1,024 nonce and hash pairs plus the winning pair against the CPU. The gfx1201 also runs its Groestl check. Every production GPU candidate is CPU-verified before submission.

### Measuring 16-round HAC throughput

Select one device. Set `HACASH_REPEAT16_BENCH_SECONDS=30` for one run of `poworker` and clear it before starting normal mining. This offline test uses a header at height 800,000. It excludes warm-up and divides completed nonces by elapsed time including verification of each batch winner. The panel omits rates for earlier blocks with fewer rounds. HACD has its own separate workload.

## HAC CPU-only fallback (Ryzen, no GPU)

In the panel choose HAC, **No GPU** and at least one CPU thread. The panel
uses the bundled `poworker-cpu` binary, which runs without OpenCL. Both HAC
workers use the same `poworker.config.ini` and `poworker.log`.

For manual CPU-only HAC, run `poworker-cpu` after setting a positive thread
count at the top of `poworker.config.ini` and disabling both GPU backends:

```ini
supervene = 8

[gpu]
use_opencl = false
use_cuda = false
```

## Troubleshooting

| Problem | Fix |
|---------|-----|
| `no OpenCL platforms` | Install AMD GPU drivers / OpenCL ICD |
| `use_opencl=true but no ocl feature` | Rebuild with `--features ocl` |
| `OpenCL dir not found` | Run miners from `target/debug` or `target/release`; check `opencl_dir` |
| diaworker idle | Enable `[diamondminer]` on fullnode |
| Low or unstable hashrate | Let the first kernel compile finish, then run panel Auto Tune; after a driver update remove only the stale `.bin` cache |

## Manual build

Build HAC OpenCL tools and HACD/fullnode separately so `hacash` and `diaworker` remain CPU-only:

```bash
cargo build --locked --release --features ocl \
  --bin poworker --bin list_opencl --bin diagnose_opencl
cargo build --locked --release --bin hacash --bin diaworker --bin poworker-cpu
cargo build --locked --release -p miner-panel

./target/release/list_opencl
./target/release/poworker
# HACD only after [diamondminer] is configured:
./target/release/diaworker
```
