// Offline OpenCL benchmark. Count completed, full 16-round HAC hashes only.
// Recompute the best nonce of every dispatch on the CPU before reporting a rate.

#[cfg(feature = "ocl")]
use std::time::{Duration, Instant};

/// A height whose block_hash_repeat is the mainnet maximum of 16.
/// 800_000 / 50_000 + 1 = 17 -> clamped to 16 by x16rs::block_hash_repeat.
#[cfg(any(feature = "ocl", feature = "cuda", test))]
pub const MAINNET_REPEAT16_HEIGHT: u64 = 800_000;

#[cfg(feature = "ocl")]
const WARMUP_BATCHES: u32 = 3;
#[cfg(feature = "ocl")]
const MIN_VALID_SAMPLES: u32 = 5;

/// Fully-instrumented result of one measurement run at a fixed height/repeat.
#[cfg(any(feature = "ocl", feature = "cuda", test))]
#[derive(Clone, Debug)]
pub struct RepeatBenchReport {
    pub height: u64,
    pub repeat: u32,
    pub batch: u32,
    pub nonce_start: u32,
    pub nonce_end: u32,
    pub total_nonces: u64,
    pub measured_batches: u32,
    pub cpu_verified_batches: u32,
    pub kernel_seconds: f64,
    pub wall_seconds: f64,
    /// Complete hashes per wall-clock second, including CPU verification.
    pub nonces_per_sec: f64,
}

#[cfg(any(feature = "ocl", feature = "cuda", test))]
impl RepeatBenchReport {
    /// Human-readable, copy-pasteable proof block for a community post.
    pub fn render(&self) -> String {
        format!(
            "  height           : {height}\n  \
             x16rs repeat     : {repeat}  (kernel inner loop ran {repeat}x per nonce)\n  \
             launch batch     : {batch} nonces/dispatch\n  \
             nonce range      : [{start}, {end})  ({total} nonces completed)\n  \
             measured batches : {mb}\n  \
             CPU-verified     : {cv}/{mb} batches (GPU best-nonce re-hashed with x16rs::block_hash, byte-equal)\n  \
             dispatch time    : {kt:.3}s (host timing, summed)\n  \
             wall time        : {wt:.3}s (including verification)\n  \
             hashrate         : {rate}  @ repeat={repeat}",
            height = self.height,
            repeat = self.repeat,
            batch = self.batch,
            start = self.nonce_start,
            end = self.nonce_end,
            total = self.total_nonces,
            mb = self.measured_batches,
            cv = self.cpu_verified_batches,
            kt = self.kernel_seconds,
            wt = self.wall_seconds,
            rate = fmt_rate(self.nonces_per_sec),
        )
    }
}

/// Format a nonces/sec figure as H/s, kH/s or MH/s (self-contained; does not
/// depend on basis::difficulty so this module stays drop-in).
#[cfg(any(feature = "ocl", feature = "cuda", test))]
pub fn fmt_rate(hps: f64) -> String {
    if hps >= 1_000_000.0 {
        format!("{:.2} MH/s", hps / 1_000_000.0)
    } else if hps >= 1_000.0 {
        format!("{:.2} kH/s", hps / 1_000.0)
    } else {
        format!("{:.2} H/s", hps)
    }
}

/// Re-hash the GPU's returned best nonce on the CPU and byte-compare.
/// Returns Ok(()) only when the GPU output is provably correct for `height`.
#[cfg(any(feature = "ocl", feature = "cuda", test))]
pub fn cpu_verify_batch(
    height: u64,
    block_intro: &[u8],
    nonce_start: u32,
    batch: u32,
    result_nonce: u32,
    result_hash: &[u8; 32],
) -> Result<(), String> {
    if batch == 0 {
        return Err("zero-size batch".to_string());
    }
    if result_hash.iter().all(|b| *b == 0) {
        return Err("GPU returned a zero hash".to_string());
    }
    if *result_hash == [u8::MAX; 32] {
        return Err("GPU returned no best hash".to_string());
    }
    if result_nonce.wrapping_sub(nonce_start) >= batch {
        return Err(format!(
            "GPU nonce {result_nonce} is outside batch starting at {nonce_start}"
        ));
    }
    if block_intro.len() < 83 {
        return Err("block intro too short".to_string());
    }
    let mut verify_intro = block_intro.to_vec();
    verify_intro[79..83].copy_from_slice(&result_nonce.to_be_bytes());
    let expected = x16rs::block_hash(height, &verify_intro);
    if expected != *result_hash {
        return Err(format!(
            "CPU verification FAILED: nonce={result_nonce} gpu={} cpu={}",
            hex::encode(result_hash),
            hex::encode(expected)
        ));
    }
    Ok(())
}

/// Run at the mainnet round count, with the matching height encoded in the header.
#[cfg(feature = "ocl")]
fn measure_repeat16(
    opencl: &crate::opencl_gpu::OpenCLResources,
    workgroups: u32,
    localsize: u32,
    unitsize: u32,
    seconds: u64,
    mut check_temperature: impl FnMut(bool) -> Result<(), String>,
) -> Result<RepeatBenchReport, String> {
    use field::Serialize;
    use protocol::block::BlockIntro;

    let height = MAINNET_REPEAT16_HEIGHT;
    let repeat = x16rs::block_hash_repeat(height) as u32;
    if repeat != 16 {
        return Err("benchmark requires 16 rounds".into());
    }
    let mut intro = BlockIntro::default();
    intro.head.height = height.into();
    let block_intro = intro.serialize();

    let batch_u64 = (workgroups as u64)
        .saturating_mul(localsize as u64)
        .saturating_mul(unitsize as u64);
    if batch_u64 == 0 || batch_u64 > u32::MAX as u64 {
        return Err(format!(
            "invalid launch size wg={workgroups} local={localsize} unit_size={unitsize}"
        ));
    }
    let batch = batch_u64 as u32;

    let mut run_batch = |nonce_start: u32| -> Result<f64, String> {
        check_temperature(false)?;
        let started = Instant::now();
        let (result_nonce, result_hash) = crate::opencl_gpu::block::do_group_block_mining_opencl(
            opencl,
            height,
            block_intro.clone(),
            nonce_start,
            workgroups,
            localsize,
            unitsize,
        )
        .map_err(|e| e.display())?;
        let used = started.elapsed().as_secs_f64();
        if !used.is_finite() || used <= 0.0 {
            return Err("invalid kernel duration".to_string());
        }
        cpu_verify_batch(
            height,
            &block_intro,
            nonce_start,
            batch,
            result_nonce,
            &result_hash,
        )?;
        Ok(used)
    };

    // Warm-up (JIT / clocks / caches), not counted.
    let mut nonce = 0u32;
    for w in 0..WARMUP_BATCHES {
        run_batch(nonce).map_err(|e| format!("warm-up batch {} failed: {e}", w + 1))?;
        nonce = nonce.wrapping_add(batch);
    }

    let nonce_start = nonce;
    let wall_start = Instant::now();
    let deadline = wall_start + Duration::from_secs(seconds.max(3));
    let mut kernel_seconds = 0.0f64;
    let mut measured_batches = 0u32;
    let mut cpu_verified_batches = 0u32;
    let mut total_nonces = 0u64;
    while Instant::now() < deadline {
        let used = run_batch(nonce)
            .map_err(|e| format!("measured batch {} failed: {e}", measured_batches + 1))?;
        // run_batch only returns Ok after a successful CPU verification.
        measured_batches += 1;
        cpu_verified_batches += 1;
        kernel_seconds += used;
        total_nonces = total_nonces.saturating_add(batch as u64);
        nonce = nonce.wrapping_add(batch);
    }
    let wall_seconds = wall_start.elapsed().as_secs_f64();
    check_temperature(true)?;

    if measured_batches < MIN_VALID_SAMPLES {
        return Err(format!(
            "only {measured_batches} valid samples (minimum {MIN_VALID_SAMPLES})"
        ));
    }
    if kernel_seconds <= 0.0 {
        return Err("zero measured kernel time".to_string());
    }
    let nonces_per_sec = total_nonces as f64 / wall_seconds;

    Ok(RepeatBenchReport {
        height,
        repeat,
        batch,
        nonce_start,
        nonce_end: nonce,
        total_nonces,
        measured_batches,
        cpu_verified_batches,
        kernel_seconds,
        wall_seconds,
        nonces_per_sec,
    })
}

/// Initialize a single OpenCL device and report full 16-round hashes.
#[cfg(feature = "ocl")]
fn run_repeat16(cnf: &crate::poworker::PoWorkConf, seconds: u64) {
    wlogln!("[repeat16] Mainnet-representative benchmark (x16rs repeat=16).");
    wlogln!(
        "[repeat16] Every measured batch is CPU-verified with x16rs::block_hash before it counts."
    );

    let scan = crate::opencl_diag::scan_opencl();
    let init_unitsize = cnf.unitsize.max(1);
    let resources = crate::opencl_gpu::initialize_opencl(
        false,
        &cnf.opencldir,
        &cnf.platformid,
        &cnf.deviceids,
        &cnf.workgroups,
        &cnf.localsize,
        &init_unitsize,
        Some(&scan),
        false,
    );
    if resources.is_empty() {
        wlogln!("[repeat16] No OpenCL devices.");
        return;
    }
    if resources.len() != 1 {
        wlogln!(
            "[repeat16] Detected {} devices. Run one device at a time (set [gpu] device_ids to a single id) so the number is unambiguous.",
            resources.len()
        );
        return;
    }
    let opencl = &resources[0];

    let seconds = seconds.max(15);
    let groups = opencl.workgroups.min(cnf.workgroups);
    let eff = &cnf.efficiency;
    let pci = scan.pci_bdf(opencl.platform_index, opencl.device_index);
    let thermal = crate::efficiency::detect_device_sensor(
        &eff.thermal_file,
        eff.thermal_gpu_index,
        opencl.vendor,
        pci,
    );
    let limit = eff.max_temp_c;
    if let Some((source, initial)) = &thermal {
        wlogln!("[repeat16] {} initial {:.1} C", source.label(), initial);
        if limit > 0 && *initial >= limit as f32 {
            wlogerr!("[repeat16] REJECTED: temperature already at or above {limit} C.");
            return;
        }
    } else if limit > 0 {
        wlogerr!("[repeat16] REJECTED: no matching sensor for configured temperature limit.");
        return;
    }
    let mut last = Instant::now();
    let guard = |force: bool| -> Result<(), String> {
        if limit == 0 || (!force && last.elapsed() < Duration::from_secs(1)) {
            return Ok(());
        }
        let temp = thermal
            .as_ref()
            .and_then(|(source, _)| source.read_c())
            .ok_or("lost selected GPU temperature sensor")?;
        if temp >= limit as f32 {
            return Err(format!("GPU at {temp:.1} C reached the {limit} C limit"));
        }
        last = Instant::now();
        Ok(())
    };
    wlogln!(
        "[repeat16] work_groups={groups}, local_size={}, unit_size={}",
        cnf.localsize,
        cnf.unitsize
    );
    let r16 = measure_repeat16(opencl, groups, cnf.localsize, cnf.unitsize, seconds, guard);
    wlogln!("\n================ REPEAT-16 (MAINNET) ================");
    match &r16 {
        Ok(rep) => wlogln!("{}", rep.render()),
        Err(e) => wlogln!("  REJECTED: {e}"),
    }
    wlogln!("====================================================");
}

/// When explicitly requested, exit after benchmarking, even on invalid input.
#[cfg(feature = "ocl")]
pub fn run_from_env(cnf: &crate::poworker::PoWorkConf) -> bool {
    let Some(raw) = std::env::var_os("HACASH_REPEAT16_BENCH_SECONDS") else {
        return false;
    };
    let secs: u64 = raw.to_string_lossy().trim().parse().unwrap_or(0);
    if !(1..=86400).contains(&secs) {
        wlogerr!("[repeat16] Set a duration of 1 to 86400 seconds. Mining was not started.");
        return true;
    }
    run_repeat16(cnf, secs);
    true
}

#[cfg(not(feature = "ocl"))]
pub fn run_from_env(_cnf: &crate::poworker::PoWorkConf) -> bool {
    if std::env::var_os("HACASH_REPEAT16_BENCH_SECONDS").is_some() {
        wlogerr!("[repeat16] Requires an OpenCL worker. Mining was not started.");
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mainnet_height_yields_repeat_16() {
        assert_eq!(x16rs::block_hash_repeat(MAINNET_REPEAT16_HEIGHT), 16);
    }

    #[test]
    fn fmt_rate_scales_units() {
        assert_eq!(fmt_rate(250.0), "250.00 H/s");
        assert_eq!(fmt_rate(2_500.0), "2.50 kH/s");
        assert_eq!(fmt_rate(15_800_000.0), "15.80 MH/s");
    }

    #[test]
    fn cpu_verify_rejects_zero_and_out_of_range() {
        let intro = vec![0u8; 90];
        assert!(cpu_verify_batch(MAINNET_REPEAT16_HEIGHT, &intro, 0, 8, 0, &[0u8; 32]).is_err());
        assert!(cpu_verify_batch(MAINNET_REPEAT16_HEIGHT, &intro, 0, 8, 99, &[1u8; 32]).is_err());
    }
}
