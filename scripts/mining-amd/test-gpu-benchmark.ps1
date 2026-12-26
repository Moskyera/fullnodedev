# Tests only the builder and result gate. No executable, network or GPU required.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'run-gpu-benchmark.ps1')
$source = @'
connect = invalid.invalid
api_token = synthetic
pool_worker = ignore
[efficiency]
max_temp_c = 73
thermal_gpu_index = 1
mode = profit
[gpu]
use_opencl = true
use_cuda = false
cpu_assist = true
gpu_profile = amd_balanced
device_ids = 1
opencl_dir = ../../x16rs/opencl/
'@
$ini = New-BenchmarkIni $source
foreach ($line in @('benchmark_seconds = 90','mode = max','cpu_assist = false','max_temp_c = 73',
                    'device_ids = 1','thermal_gpu_index = 1','opencl_dir = ../../x16rs/opencl/')) {
    if (!$ini.Contains($line)) { throw "Missing $line" }
}
if ($ini -match 'invalid.invalid|api_token|pool_worker|synthetic') { throw 'Copied network settings' }
$report = 'workload : x16rs repeat = 16 (height 800000)'
$settled = $ini.Replace('benchmark_seconds = 90','benchmark_seconds = 0')
if (!(Test-BenchmarkReport $report $settled)) { throw 'Rejected a settled 16-round tuning report' }
if ((Test-BenchmarkReport $report $ini) -or (Test-BenchmarkReport 'x16rs repeat = 16' $settled) -or
    (Test-BenchmarkReport ($report + ' repeat=1') $settled) -or
    (Test-BenchmarkReport ($report.Replace('= 16','= 1')) $settled)) {
    throw 'Accepted an incomplete or mixed-workload report'
}
$refused = $false
try { $null = New-BenchmarkIni ($source.Replace('use_opencl = true','use_opencl = false')) } catch { $refused = $true }
if (!$refused) { throw 'Enabled a benchmark on a non-OpenCL config' }
Write-Host 'GPU benchmark preparation tests passed without starting a worker.'
