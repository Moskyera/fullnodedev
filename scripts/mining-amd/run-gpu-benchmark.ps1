# Run the worker's local X16RS Auto Tune and keep the live INI untouched.
param([ValidateSet('auto','release','debug')][string]$Build = 'auto')
$ErrorActionPreference = 'Stop'

function New-BenchmarkIni([string]$Source) {
    $section = ''
    $gpu = [ordered]@{}
    $safety = [ordered]@{}
    foreach ($raw in ($Source -split '\r?\n')) {
        $line = ($raw -replace '(^|\s)[;#].*$', '').Trim()
        if ($line -match '^\[\s*([a-z_]+)\s*\]$') { $section = $Matches[1]; continue }
        if ($line.StartsWith('[')) { $section = ''; continue }
        if ($line -notmatch '^([a-z_]+)\s*=\s*(.*)$') { continue }
        $key = $Matches[1].ToLowerInvariant()
        $value = $Matches[2]
        if ($section -eq 'gpu' -and $key -in @('use_opencl','use_cuda','gpu_profile','gpu_slug',
                'platform_id','device_ids','opencl_dir','work_groups','local_size','unit_size')) {
            $gpu[$key] = $value
        } elseif ($section -eq 'efficiency' -and $key -in @('max_temp_c','thermal_file','thermal_gpu_index','throttle_work_groups')) {
            $safety[$key] = $value
        }
    }
    if ($gpu['use_opencl'] -ne 'true' -or ($gpu.Contains('use_cuda') -and $gpu['use_cuda'] -ne 'false')) {
        throw 'Save an OpenCL GPU configuration in the panel first.'
    }
    # No wallet, pool or node settings. Max mode needs no network quote.
    $lines = @('connect = 127.0.0.1:1','supervene = 0','[efficiency]','mode = max',
        'benchmark_seconds = 90','benchmark_fine_sweep = true','dynamic_supervene = false')
    foreach ($key in $safety.Keys) { $lines += "$key = $($safety[$key])" }
    $lines += @('[gpu]','cpu_assist = false')
    foreach ($key in $gpu.Keys) { $lines += "$key = $($gpu[$key])" }
    return ($lines -join [Environment]::NewLine) + [Environment]::NewLine
}

function Test-BenchmarkReport([string]$Report, [string]$UpdatedIni) {
    return ($Report -match 'workload\s*:\s*x16rs repeat\s*=\s*16\b' -and
            $Report -notmatch '\brepeat\s*=\s*(?!16\b)[0-9]+' -and
            $UpdatedIni -match '(?m)^benchmark_seconds = 0\r?$')
}

if ($MyInvocation.InvocationName -eq '.') { return }
$target = Join-Path $PSScriptRoot '..\..\target'
if ($Build -eq 'auto') {
    $Build = if (Test-Path -LiteralPath (Join-Path $target 'release\poworker.exe')) { 'release' } else { 'debug' }
}
$bin = (Resolve-Path -LiteralPath (Join-Path $target $Build)).Path
$worker = Join-Path $bin 'poworker.exe'
$source = Join-Path $bin 'poworker.config.ini'
if (!(Test-Path -LiteralPath $worker -PathType Leaf)) { throw 'Build the OpenCL worker first.' }
$ini = New-BenchmarkIni ([IO.File]::ReadAllText($source))
$dir = Join-Path $bin ('autotune-' + [guid]::NewGuid().ToString('N'))
$cfg = Join-Path $dir 'poworker.config.ini'
$log = Join-Path $bin 'diagnose-benchmark.log'
$null = New-Item -ItemType Directory -Path $dir
$child = $null
try {
    [IO.File]::WriteAllText($cfg, $ini, [Text.UTF8Encoding]::new($false))
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $worker
    $start.WorkingDirectory = $bin
    $start.Arguments = '"' + $cfg + '"'
    $start.UseShellExecute = $false
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.EnvironmentVariables.Remove('HACASH_REPEAT16_BENCH_SECONDS')
    Write-Host 'Measuring 16 X16RS rounds per nonce. Allow 90 seconds plus startup and CPU verification.'
    $child = [Diagnostics.Process]::Start($start)
    $out = $child.StandardOutput.ReadToEndAsync()
    $err = $child.StandardError.ReadToEndAsync()
    while (!$child.WaitForExit(500)) { }
    $report = $out.Result + [Environment]::NewLine + $err.Result
    if ($child.ExitCode -ne 0 -or !(Test-BenchmarkReport $report ([IO.File]::ReadAllText($cfg)))) {
        throw 'No settled 16-round result. Verify the worker build, device selection and thermal limits.'
    }
    [IO.File]::WriteAllText($log, $report)
    Write-Host $report
    Write-Host "Report saved to $log. The live configuration is unchanged."
} finally {
    if ($child) {
        if (!$child.HasExited) { $child.Kill(); $child.WaitForExit() }
        $child.Dispose()
    }
    # Delete only the benchmark's temporary inputs and private rolling logs.
    foreach ($file in @('poworker.config.ini','poworker.log','poworker.log.1')) {
        [IO.File]::Delete((Join-Path $dir $file))
    }
    [IO.Directory]::Delete($dir, $false)
}
