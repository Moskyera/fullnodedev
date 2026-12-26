#!/usr/bin/env bash
# AMD OpenCL diagnostic — Linux
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"

find_bin_dir() {
  local profile
  for profile in release debug; do
    if [[ -x "$REPO_ROOT/target/$profile/diagnose_opencl" ]]; then
      printf '%s\n' "$REPO_ROOT/target/$profile"
      return 0
    fi
  done
  return 1
}

echo "=== Hacash AMD GPU diagnostic ==="
echo "Repo: $REPO_ROOT"

BIN="$(find_bin_dir || true)"
if [[ -z "$BIN" ]]; then
  echo "Building..."
  (cd "$REPO_ROOT" && cargo build --locked --release --features ocl --bin diagnose_opencl --bin poworker)
  BIN="$(find_bin_dir || true)"
fi
if [[ -z "$BIN" ]]; then
  echo "diagnose_opencl was not produced by the release build." >&2
  exit 1
fi

echo "--- OpenCL scan ---"
"$BIN/diagnose_opencl" --report "$BIN/diagnose-opencl.json"

CFG="$BIN/poworker.config.ini"
if [[ -f "$CFG" ]]; then
  echo "--- GPU Auto Tune, 16 X16RS rounds per nonce, 90s plus startup and CPU verification ---"
  work="$(mktemp -d "$BIN/autotune-XXXXXXXX")"
  trap 'rm -f -- "$work/poworker.config.ini" "$work/poworker.log" "$work/poworker.log.1" "$work/report.log"; rmdir -- "$work"' EXIT
  bench="$work/poworker.config.ini"
  # Copy only launch settings and thermal guards. Max mode needs no network quote.
  awk '
    BEGIN {
      print "connect = 127.0.0.1:1\nsupervene = 0\n[efficiency]\nmode = max"
      print "benchmark_seconds = 90\nbenchmark_fine_sweep = true\ndynamic_supervene = false"
    }
    {
      sub(/(^|[[:space:]])[;#].*$/, "")
      sub(/^[[:space:]]+/, ""); sub(/[[:space:]]+$/, "")
      if ($0 ~ /^\[/) { section = tolower($0); next }
      pos = index($0, "="); if (!pos) next
      key = tolower(substr($0,1,pos-1)); sub(/[[:space:]]+$/, "", key)
      value = substr($0,pos+1); sub(/^[[:space:]]+/, "", value)
      if (section == "[efficiency]" && key ~ /^(max_temp_c|thermal_file|thermal_gpu_index|throttle_work_groups)$/)
        print key " = " value
      if (section == "[gpu]" && key ~ /^(use_opencl|use_cuda|gpu_profile|gpu_slug|platform_id|device_ids|opencl_dir|work_groups|local_size|unit_size)$/)
        gpu[key] = value
    }
    END {
      if (tolower(gpu["use_opencl"]) != "true" || ("use_cuda" in gpu && tolower(gpu["use_cuda"]) != "false")) exit 1
      print "[gpu]\ncpu_assist = false"
      for (key in gpu) print key " = " gpu[key]
    }
  ' "$CFG" > "$bench" || { echo "Save an OpenCL GPU configuration first." >&2; exit 1; }
  if ! (cd "$BIN" && unset HACASH_REPEAT16_BENCH_SECONDS && ./poworker "$bench") > "$work/report.log" 2>&1 ||
     ! grep -Eq 'workload[[:space:]]*:[[:space:]]*x16rs repeat[[:space:]]*=[[:space:]]*16([^0-9]|$)' "$work/report.log" ||
     grep -Eiq 'repeat[[:space:]]*=[[:space:]]*([1-9]|1[0-5])([^0-9]|$)' "$work/report.log" ||
     ! grep -qx 'benchmark_seconds = 0' "$bench"; then
    echo "No settled 16-round result. Verify the worker build, device selection and thermal limits." >&2
    exit 1
  fi
  tee "$BIN/diagnose-benchmark.log" < "$work/report.log"
  echo "The live configuration is unchanged."
fi

echo "Reports: $BIN/diagnose-opencl.json"
