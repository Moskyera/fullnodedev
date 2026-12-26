//! OpenCL platform/device enumeration and context initialization.

use std::ffi::CString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::efficiency::clamp_workgroups_for_vram_with_floor;
use crate::gpu_arch::{self, ArchLimits, GpuVendor};
use crate::gpu_oom::is_opencl_oom_error;
use crate::opencl_diag::OpenClScan;
use ocl::enums::{DeviceInfo, DeviceInfoResult};
use ocl::{Context, Device, Program};

use super::compile::{
    OPENCL_CACHE_PREFIX, compile_program_from_source, newest_opencl_source_mtime,
    opencl_cache_fingerprint, prune_opencl_cache, read_cached_program_binary,
};
use super::resources::{
    OpenCLResources, build_opencl_resources, create_command_queue, device_compute_units,
    device_global_mem_bytes,
};

fn parse_device_ids(deviceids: &str) -> Result<Option<Vec<u32>>, String> {
    if deviceids.trim().is_empty() {
        return Ok(None);
    }

    let mut parsed = Vec::new();
    for raw in deviceids.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            return Err("device_ids contains an empty item".to_string());
        }
        let id = token
            .parse::<u32>()
            .map_err(|_| format!("invalid OpenCL device id '{token}'"))?;
        if !parsed.contains(&id) {
            parsed.push(id);
        }
    }
    Ok(Some(parsed))
}

fn opencl_kernel_path(opencldir: &Path, diamond_mining: bool) -> PathBuf {
    let filename = if diamond_mining {
        "x16rs_diamond.cl"
    } else {
        "x16rs_main.cl"
    };
    opencldir.join(filename)
}

fn validated_device_ids(configured: &[u32], available: usize) -> Vec<u32> {
    let mut valid = Vec::with_capacity(configured.len().min(available));
    for &device_id in configured {
        let in_range = usize::try_from(device_id)
            .ok()
            .is_some_and(|index| index < available);
        if in_range && !valid.contains(&device_id) {
            valid.push(device_id);
        }
    }
    valid
}

fn next_recovery_workgroups(current: u32, floor: u32) -> Option<u32> {
    let floor = floor.max(1);
    if current <= floor {
        None
    } else {
        Some((current / 2).max(floor))
    }
}

/// Total VRAM and the largest single buffer allowed by a driver are distinct
/// limits. The largest worker buffer stores one 32-byte result per nonce.
fn limit_single_buffer(
    requested: u32,
    floor: u32,
    local_size: u32,
    unit_size: u32,
    max_bytes: u64,
) -> Result<u32, String> {
    let per_group = u64::from(local_size)
        .checked_mul(u64::from(unit_size))
        .and_then(|n| n.checked_mul(super::resources::HASH_WIDTH as u64))
        .filter(|&n| n > 0)
        .ok_or_else(|| "invalid OpenCL buffer dimensions".to_string())?;
    if max_bytes == 0 {
        return Ok(requested);
    }
    let fits = (max_bytes / per_group).min(u64::from(requested)) as u32;
    if fits < floor.max(1).min(requested) {
        return Err(format!(
            "single buffer limit {max_bytes} bytes allows {fits} work groups, below the minimum {floor}"
        ));
    }
    Ok(fits)
}

fn is_integrity_failure(message: &str) -> bool {
    message.contains("integrity self-test failed")
}

/// Each attempt builds the buffers and runs verification. Retry only resource
/// failures, strictly decreasing to the device floor, and retain the last cause.
fn allocate_with_recovery<T>(
    mut groups: u32,
    floor: u32,
    quiet: bool,
    mut allocate: impl FnMut(u32) -> Result<T, String>,
) -> Result<T, (u32, String)> {
    loop {
        let error = match allocate(groups) {
            Ok(resources) => return Ok(resources),
            Err(error) => error,
        };
        // A CPU/GPU comparison failure is deterministic. A smaller allocation
        // must never turn a known integrity failure into a successful startup.
        if is_integrity_failure(&error) || !is_opencl_oom_error(&error) {
            return Err((groups, error));
        }
        let Some(next) = next_recovery_workgroups(groups, floor) else {
            return Err((groups, error));
        };
        if !quiet {
            wlogerr!(
                "[OpenCL] Resource failure at work_groups={groups}. Retrying at {next}. {error}"
            );
        }
        groups = next;
    }
}

pub fn initialize_opencl(
    diamond_mining: bool,
    opencldir: &String,
    platformid: &u32,
    deviceids: &String,
    workgroups: &u32,
    localsize: &u32,
    unitsize: &u32,
    cached_scan: Option<&OpenClScan>,
    quiet: bool,
) -> Vec<OpenCLResources> {
    initialize_opencl_with_report(
        diamond_mining,
        opencldir,
        platformid,
        deviceids,
        workgroups,
        localsize,
        unitsize,
        cached_scan,
        quiet,
        &mut false,
    )
}

/// A failed self-test must stop retries for that device, including attempts
/// to rebuild its context after a transient fault.
fn report_integrity_failure(device_id: u32, error: &str, failed: &mut bool) -> bool {
    if !is_integrity_failure(error) {
        return false;
    }
    *failed = true;
    wlogerr!(
        "[OpenCL] device {device_id} GPU hash integrity self-test failed. Device disabled for this session. Stop and choose No GPU with at least one CPU thread for CPU-only mining. {error}"
    );
    true
}

pub(crate) fn initialize_opencl_with_report(
    diamond_mining: bool,
    opencldir: &String,
    platformid: &u32,
    deviceids: &String,
    workgroups: &u32,
    localsize: &u32,
    unitsize: &u32,
    cached_scan: Option<&OpenClScan>,
    quiet: bool,
    integrity_failed: &mut bool,
) -> Vec<OpenCLResources> {
    if *localsize != 256 {
        wlogerr!(
            "[Warn] OpenCL local_size={} is incompatible with kernel fixed local arrays(256), fallback to CPU miner.",
            localsize
        );
        return Vec::new();
    }

    let opencl_path = Path::new(opencldir);
    if !opencl_path.is_dir() {
        wlogerr!("[OpenCL] Kernel directory not found: {opencldir}");
        return Vec::new();
    }
    let kernel_path = opencl_kernel_path(opencl_path, diamond_mining);

    let scan = match cached_scan {
        Some(s) => s,
        None => {
            let fresh = crate::opencl_diag::scan_opencl();
            return initialize_opencl_with_report(
                diamond_mining,
                opencldir,
                platformid,
                deviceids,
                workgroups,
                localsize,
                unitsize,
                Some(&fresh),
                quiet,
                integrity_failed,
            );
        }
    };
    for w in &scan.warnings {
        wlogerr!("[OpenCL] {}", w);
    }

    let mut cnf_devices = match parse_device_ids(deviceids) {
        Ok(Some(ids)) => ids,
        Ok(None) => {
            let mut ids = crate::opencl_diag::discrete_device_indices(&scan.platforms, *platformid);
            if ids.is_empty() {
                if let Some(rec) = &scan.recommended {
                    ids.push(rec.device_id);
                }
            }
            ids
        }
        Err(error) => {
            wlogerr!("[OpenCL] Invalid device_ids configuration: {error}");
            return Vec::new();
        }
    };
    let primary_device = *cnf_devices.first().unwrap_or(platformid);
    let (resolved_platform, resolved_device, notes) =
        crate::opencl_diag::resolve_opencl_selection(&scan.platforms, *platformid, primary_device);
    if !quiet {
        for n in &notes {
            wlogln!("{}", n);
        }
    }
    if !cnf_devices.is_empty() {
        cnf_devices[0] = resolved_device;
    } else {
        cnf_devices.push(resolved_device);
    }
    let amd_icd_count = crate::opencl_diag::count_amd_platforms(&scan.platforms);

    // Not Platform::list(): that panics when no vendor driver is registered,
    // which would take the miner down instead of letting it fall back to CPU.
    let platforms = crate::opencl_diag::platform_list();
    let Some(platform) = platforms.get(resolved_platform as usize).cloned() else {
        if platforms.is_empty() {
            wlogerr!(
                "[OpenCL] No OpenCL platform is available on this machine. Install the GPU \
                 driver's OpenCL runtime, then run ./list_opencl to confirm it. Mining \
                 continues on the CPU."
            );
        } else {
            wlogerr!(
                "[OpenCL] Platform {} is unavailable ({} platform(s) detected)",
                resolved_platform,
                platforms.len()
            );
        }
        return Vec::new();
    };

    let name = platform.name().unwrap_or_else(|_| "unknown".into());
    let vendor = platform.vendor().unwrap_or_else(|_| "unknown".into());
    let version: String = platform.version().unwrap_or_else(|_| "unknown".into());
    if !quiet {
        wlogln!("Platform name: {}", name);
        wlogln!("Manufacturer: {}", vendor);
        wlogln!("Version: {}", version);
    }

    // Resolve exact device indices. `Device::by_idx_wrap` is intentionally not
    // used here because it maps an invalid index back onto another GPU.
    let available_devices = match Device::list_all(&platform) {
        Ok(devices) => devices,
        Err(error) => {
            wlogerr!("[OpenCL] Cannot enumerate devices: {error}");
            return Vec::new();
        }
    };
    for &device_id in &cnf_devices {
        let in_range = usize::try_from(device_id)
            .ok()
            .is_some_and(|index| index < available_devices.len());
        if !in_range {
            wlogerr!(
                "[OpenCL] Device {device_id} is unavailable ({} device(s) detected)",
                available_devices.len()
            );
        }
    }
    let devices: Vec<(u32, Device)> = validated_device_ids(&cnf_devices, available_devices.len())
        .into_iter()
        .filter_map(|device_id| {
            available_devices
                .get(device_id as usize)
                .cloned()
                .map(|device| (device_id, device))
        })
        .collect();

    let mut opencl_resource_devices = Vec::with_capacity(devices.len());
    for (device_id, device) in devices {
        let device_name = device
            .name()
            .unwrap_or_else(|_| format!("device-{device_id}"));
        let device_vendor = device.vendor().unwrap_or_default();
        let vendor = gpu_arch::detect_vendor(&device_vendor, &device_name);
        let vram_bytes = device_global_mem_bytes(&device);
        let compute_units = device_compute_units(&device);
        let arch_limits = ArchLimits::for_slug(&gpu_arch::arch_slug(&device_name));
        let mut wg = gpu_arch::tune_workgroups(*workgroups, compute_units, vendor, arch_limits);
        if !quiet && compute_units > 0 {
            wlogln!(
                "[OpenCL] CU={} tuned work_groups={} (config {})",
                compute_units,
                wg,
                workgroups
            );
        }
        if vram_bytes > 0 {
            let clamped = clamp_workgroups_for_vram_with_floor(
                vram_bytes,
                *localsize,
                *unitsize,
                wg,
                arch_limits.panel_min_wg,
            );
            if clamped < wg {
                wlogln!(
                    "[efficiency] VRAM clamp: work_groups {} -> {} ({} MB available)",
                    wg,
                    clamped,
                    vram_bytes / (1024 * 1024)
                );
                wg = clamped;
            }
        }
        if let Ok(DeviceInfoResult::MaxMemAllocSize(bytes)) =
            device.info(DeviceInfo::MaxMemAllocSize)
        {
            match limit_single_buffer(
                wg,
                arch_limits.init_buffer_floor_wg,
                *localsize,
                *unitsize,
                bytes,
            ) {
                Ok(limit) => {
                    if limit < wg && !quiet {
                        wlogln!(
                            "[OpenCL] Device {device_id} single buffer limit {bytes} bytes. Reducing work_groups {wg} -> {limit}."
                        );
                    }
                    wg = limit;
                }
                Err(error) => {
                    wlogerr!("[OpenCL] Skipping device {device_id}. {error}");
                    continue;
                }
            }
        }

        wlogln!("-----------------------------------------");
        wlogln!("Device {}: {}", device_id, device_name);
        wlogln!("-----------------------------------------");

        // Create context
        let context = match Context::builder()
            .platform(platform)
            .devices(device)
            .build()
        {
            Ok(context) => context,
            Err(e) => {
                wlogerr!("[OpenCL] Cannot create context for {device_name}: {e}");
                continue;
            }
        };

        let slug = gpu_arch::arch_slug(&device_name);
        let amd_plat_count = crate::opencl_diag::count_amd_platforms(&scan.platforms);
        let capped = arch_limits.workgroups_cap(wg, amd_plat_count);
        if capped < wg && !quiet {
            wlogln!(
                "[OpenCL] {}: work_groups {} -> {} ({} AMD platform(s))",
                slug,
                wg,
                capped,
                amd_plat_count
            );
            wg = capped;
        } else if capped < wg {
            wg = capped;
        }
        let amd_fast = vendor == GpuVendor::Amd;
        if amd_fast {
            wlogln!("AMD fast-path: enabling OpenCL amd_bfe optimizations for this device");
        }
        if vendor == GpuVendor::Nvidia {
            wlogln!("NVIDIA OpenCL path: arch={}", slug);
        }
        let safe_name = gpu_arch::safe_device_filename(&device_name);
        let diamond_tag = if diamond_mining { "_dia" } else { "" };
        let driver_version = device
            .info(DeviceInfo::DriverVersion)
            .map(|info| format!("{info:?}"))
            .unwrap_or_else(|_| "unknown-driver".to_string());
        let compile_identity = format!(
            "{name}|{vendor:?}|{version}|{device_name}|{device_vendor}|{driver_version}|{slug}|{}|{diamond_mining}",
            gpu_arch::compile_defines(vendor, &slug, amd_fast)
        );
        let cache_fingerprint =
            match opencl_cache_fingerprint(opencl_path, &kernel_path, &compile_identity) {
                Ok(fingerprint) => fingerprint,
                Err(error) => {
                    wlogerr!("[OpenCL] Invalid kernel source tree: {error}");
                    continue;
                }
            };
        let binary_path = opencl_path.join(format!(
            "{OPENCL_CACHE_PREFIX}{safe_name}_{device_id}_{slug}_{cache_fingerprint:016x}{diamond_tag}.bin"
        ));

        // Recompile when any .cl under opencldir is newer than the cached binary.
        let need_recompile = if binary_path.exists() {
            match (
                fs::metadata(&binary_path).and_then(|meta| meta.modified()),
                newest_opencl_source_mtime(opencl_path, &kernel_path),
            ) {
                (Ok(binary_modified), Ok(kernel_modified)) => kernel_modified > binary_modified,
                _ => true,
            }
        } else {
            true
        };

        let compile = || {
            wlogln!("Compiling...");
            compile_program_from_source(
                &context,
                &device,
                &kernel_path,
                &binary_path,
                opencl_path,
                vendor,
                &slug,
                amd_fast,
            )
        };

        let program = if !need_recompile {
            wlogln!("Loading OpenCL from the binary...");
            let cached = read_cached_program_binary(&binary_path)
                .ok()
                .and_then(|binary_data| {
                    Program::with_binary(
                        &context,
                        &[device],
                        &[&binary_data[..]],
                        &CString::default(),
                    )
                    .ok()
                });
            if cached.is_none() {
                wlogerr!("[OpenCL] Cached binary is invalid; recompiling from source");
            }
            cached.or_else(|| compile())
        } else {
            compile()
        };
        let Some(program) = program else {
            wlogerr!("[OpenCL] Skipping {device_name}: program initialization failed");
            continue;
        };
        if let Err(error) = prune_opencl_cache(opencl_path, &binary_path) {
            wlogerr!("[OpenCL] Cannot prune stale cache binaries: {error}");
        }

        let (queue, out_of_order) = match create_command_queue(&context, &device) {
            Ok(queue) => queue,
            Err(e) => {
                wlogerr!("[OpenCL] Skipping {device_name}: {e}");
                continue;
            }
        };

        let needs_queue_finish =
            gpu_arch::ArchLimits::needs_amd_queue_finish(&slug, amd_icd_count > 1);
        let resources =
            allocate_with_recovery(wg, arch_limits.init_buffer_floor_wg, quiet, |groups| {
                let global_work_size = groups
                    .checked_mul(*localsize)
                    .ok_or_else(|| "OpenCL launch size overflow".to_string())?;
                build_opencl_resources(
                    &program,
                    &queue,
                    groups,
                    *unitsize,
                    global_work_size,
                    vendor,
                    vram_bytes,
                    diamond_mining,
                    out_of_order,
                    needs_queue_finish,
                    &slug,
                )
            });
        match resources {
            Ok(mut res) => {
                if res.workgroups < wg && !quiet {
                    wlogln!(
                        "[OpenCL] Device {device_id} recovered with work_groups={}",
                        res.workgroups
                    );
                }
                res.platform_index = resolved_platform;
                res.device_index = device_id;
                opencl_resource_devices.push(res);
            }
            Err((groups, error)) => {
                if !report_integrity_failure(device_id, &error, integrity_failed) {
                    wlogerr!(
                        "[OpenCL] Skipping device {device_id} at work_groups={groups}. {error}"
                    );
                }
            }
        }
    }

    opencl_resource_devices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_buffer_can_be_smaller_than_the_total_vram_budget() {
        let bytes_per_group = 256 * 192 * 32;
        assert_eq!(limit_single_buffer(64, 32, 256, 192, 0), Ok(64));
        assert_eq!(
            limit_single_buffer(64, 32, 256, 192, 80 * bytes_per_group),
            Ok(64)
        );
        assert_eq!(
            limit_single_buffer(64, 32, 256, 192, 48 * bytes_per_group),
            Ok(48)
        );
        assert_eq!(
            limit_single_buffer(64, 32, 256, 192, 32 * bytes_per_group),
            Ok(32)
        );
        assert!(limit_single_buffer(64, 32, 256, 192, 32 * bytes_per_group - 1).is_err());
        assert!(limit_single_buffer(64, 32, 256, 0, u64::MAX).is_err());
        assert!(limit_single_buffer(64, 32, u32::MAX, u32::MAX, u64::MAX).is_err());
    }

    #[test]
    fn allocation_retries_only_pressure_and_includes_verification_on_every_attempt() {
        let mut attempts = Vec::new();
        let result = allocate_with_recovery(768, 256, true, |groups| {
            attempts.push(groups);
            match groups {
                768 => Err("buffer: CL_MEM_OBJECT_ALLOCATION_FAILURE".into()),
                384 => Err("X16RS repeat=16 self-test dispatch: CL_OUT_OF_RESOURCES".into()),
                256 => Ok(groups),
                _ => panic!("unexpected allocation at {groups}"),
            }
        });
        assert_eq!(result, Ok(256));
        assert_eq!(attempts, [768, 384, 256]);
    }

    #[test]
    fn allocation_stops_at_the_floor_and_keeps_the_final_error() {
        let mut attempts = Vec::new();
        let result = allocate_with_recovery::<()>(48, 32, true, |groups| {
            attempts.push(groups);
            Err(if groups == 48 {
                "buffer: CL_OUT_OF_RESOURCES".into()
            } else {
                "readback: CL_OUT_OF_HOST_MEMORY".into()
            })
        });
        assert_eq!(attempts, [48, 32]);
        assert_eq!(result, Err((32, "readback: CL_OUT_OF_HOST_MEMORY".into())));
    }

    #[test]
    fn a_mismatch_or_unrelated_driver_fault_cannot_be_retried_as_memory_pressure() {
        for error in [
            "X16RS repeat=16 integrity self-test failed: CPU/GPU disagreement",
            "gfx1201 Groestl integrity self-test failed: CL_OUT_OF_RESOURCES",
            "X16RS repeat=16 self-test dispatch: error -54",
            "CL_INVALID_KERNEL_ARGS",
        ] {
            for after_pressure in [false, true] {
                let mut attempts = Vec::new();
                let result = allocate_with_recovery::<()>(128, 32, true, |groups| {
                    attempts.push(groups);
                    if groups == 128 && after_pressure {
                        Err("CL_OUT_OF_RESOURCES".into())
                    } else {
                        Err(error.into())
                    }
                });
                let expected = if after_pressure {
                    vec![128, 64]
                } else {
                    vec![128]
                };
                assert_eq!(attempts, expected);
                assert_eq!(result, Err((*attempts.last().unwrap(), error.into())));
            }
        }
    }

    #[test]
    fn a_failed_startup_or_rebuild_check_is_distinct_from_a_resource_error() {
        let mut failed = false;
        assert!(!report_integrity_failure(
            0,
            "CL_OUT_OF_RESOURCES",
            &mut failed
        ));
        assert!(!failed);
        assert!(report_integrity_failure(
            0,
            "gfx1201 Groestl integrity self-test failed: test data",
            &mut failed
        ));
        assert!(failed);
        assert!(!report_integrity_failure(
            1,
            "self-test input buffer: out of resources",
            &mut failed
        ));
        assert!(failed);
    }

    #[test]
    fn device_id_parser_distinguishes_blank_from_invalid() {
        assert_eq!(parse_device_ids("").unwrap(), None);
        assert_eq!(parse_device_ids("0, 2,0").unwrap(), Some(vec![0, 2]));
        assert!(parse_device_ids("bogus").is_err());
        assert!(parse_device_ids("0,,1").is_err());
    }

    #[test]
    fn device_ids_are_exact_bounded_and_unique() {
        assert_eq!(validated_device_ids(&[0, 99], 1), vec![0]);
        assert_eq!(validated_device_ids(&[1, 0], 2), vec![1, 0]);
        assert_eq!(validated_device_ids(&[0, 0], 1), vec![0]);
        assert!(validated_device_ids(&[0], 0).is_empty());
    }

    #[test]
    fn recovery_workgroups_always_try_the_arch_floor() {
        assert_eq!(next_recovery_workgroups(48, 32), Some(32));
        assert_eq!(next_recovery_workgroups(33, 32), Some(32));
        assert_eq!(next_recovery_workgroups(32, 32), None);
        assert_eq!(next_recovery_workgroups(768, 256), Some(384));
        assert_eq!(next_recovery_workgroups(384, 256), Some(256));
        assert_eq!(next_recovery_workgroups(256, 256), None);
    }

    #[test]
    fn kernel_path_does_not_require_a_trailing_separator() {
        let directory = Path::new("folder with spaces").join("opencl");
        assert_eq!(
            opencl_kernel_path(&directory, false),
            directory.join("x16rs_main.cl")
        );
        assert_eq!(
            opencl_kernel_path(&directory, true),
            directory.join("x16rs_diamond.cl")
        );
    }
}
