use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use app::gpu_arch::{GpuVendor, detect_vendor};
use app::opencl_diag::OpenClScan;

const DIAGNOSE_TIMEOUT: Duration = Duration::from_secs(8);
const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(20);
const KILL_GRACE_PERIOD: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SensorDevice {
    pub platform: u32,
    pub device: u32,
    pub vendor: GpuVendor,
    pub pci_bdf: Option<[u32; 3]>,
}

pub fn thermal_probe_valid(
    selected: Option<SensorDevice>,
    probed: Option<SensorDevice>,
    reading: Option<(f32, bool)>,
) -> bool {
    selected.is_some()
        && selected == probed
        && reading.is_some_and(|(temp, _)| crate::stats_poll::valid_gpu_temp(temp))
}

#[derive(Clone, Debug, Default)]
pub struct OpenClStatus {
    pub warnings: Vec<String>,
    /// A setup snapshot may help identify a card, but cannot authorise Start.
    pub cached: bool,
    devices: Vec<(SensorDevice, String)>,
    pub recommended_platform: Option<u32>,
    pub recommended_device: Option<u32>,
    pub recommended_slug: String,
    pub recommended_name: String,
    pub recommended_vram_mb: u64,
    pub recommended_compute_units: u32,
    usable_devices: Vec<(u32, u32)>,
}

impl OpenClStatus {
    pub fn has_usable_device(&self) -> bool {
        !self.cached
            && self
                .recommended_platform
                .zip(self.recommended_device)
                .is_some_and(|(platform, device)| self.selection_is_usable(platform, device))
    }

    pub fn selection_is_usable(&self, platform_id: u32, device_id: u32) -> bool {
        self.usable_devices.contains(&(platform_id, device_id))
    }

    pub fn selected_name(&self, platform: u32, device: u32) -> Option<&str> {
        self.devices
            .iter()
            .find(|(card, _)| (card.platform, card.device) == (platform, device))
            .map(|(_, name)| name.as_str())
    }

    pub fn sensor(&self, platform: u32, device: u32) -> Option<SensorDevice> {
        if self.cached || !self.selection_is_usable(platform, device) {
            return None;
        }
        self.devices.iter().find_map(|(card, _)| {
            ((card.platform, card.device) == (platform, device)).then_some(*card)
        })
    }

    pub fn probe_sensor(
        &self,
        platform: u32,
        device: u32,
        prefer_recommended: bool,
    ) -> Option<SensorDevice> {
        if !prefer_recommended && self.selection_is_usable(platform, device) {
            self.sensor(platform, device)
        } else {
            self.sensor(self.recommended_platform?, self.recommended_device?)
        }
    }

    pub fn selected_summary(&self, platform: u32, device: u32) -> String {
        if self.cached {
            return format!(
                "Saved scan · {} · awaiting live check",
                self.recommended_name
            );
        }
        if self.has_usable_device() {
            if !self.selection_is_usable(platform, device) {
                return format!("OpenCL {platform}:{device} unavailable · check IDs");
            }
            if self.recommended_platform != Some(platform)
                || self.recommended_device != Some(device)
            {
                return format!(
                    "{} · OpenCL {platform}:{device}",
                    self.selected_name(platform, device).unwrap_or("GPU")
                );
            }
        }
        self.device_summary()
    }

    pub fn device_summary(&self) -> String {
        if !self.has_usable_device() {
            return "No compatible OpenCL GPU detected".to_string();
        }
        let vram_gb = self.recommended_vram_mb as f64 / 1024.0;
        format!(
            "{} ({}, {:.1} GB VRAM, {} CU)",
            self.recommended_name, self.recommended_slug, vram_gb, self.recommended_compute_units
        )
    }
}

pub fn load_opencl_status(work_dir: &Path) -> OpenClStatus {
    match run_diagnose_exe(work_dir) {
        Ok(scan) => scan_to_status(&scan),
        Err(problem) => OpenClStatus {
            warnings: vec![problem],
            ..Default::default()
        },
    }
}

/// Fast startup path: use the last setup scan without launching a process.
/// A live scan is scheduled by the panel after its first frame is available.
pub fn load_cached_opencl_status(work_dir: &Path) -> OpenClStatus {
    read_cached_scan(work_dir)
        .map(|scan| OpenClStatus {
            cached: true,
            ..scan_to_status(&scan)
        })
        .unwrap_or_default()
}

fn run_diagnose_exe(work_dir: &Path) -> Result<OpenClScan, String> {
    let exe = work_dir.join(format!("diagnose_opencl{}", std::env::consts::EXE_SUFFIX));
    if !exe.is_file() {
        return Err(format!(
            "Missing {}. Extract the complete miner archive.",
            exe.display()
        ));
    }
    let mut command = Command::new(&exe);
    crate::platform::configure_background_command(&mut command);
    command.arg("--json");
    let out = run_command_with_timeout(&mut command, DIAGNOSE_TIMEOUT)
        .map_err(|error| format!("Cannot run diagnose_opencl: {error}"))?
        .ok_or_else(|| {
            "GPU scan timed out after 8 s. Check the OpenCL driver and retry.".to_owned()
        })?;
    if !out.status.success() {
        return Err(format!(
            "GPU scan failed ({}). Check the vendor OpenCL driver.",
            out.status
        ));
    }
    serde_json::from_slice(&out.stdout)
        .map_err(|_| "Invalid GPU report. Use diagnose_opencl from the same package.".to_owned())
}

fn run_command_with_timeout(
    command: &mut Command,
    timeout: Duration,
) -> io::Result<Option<Output>> {
    // Large multi-GPU JSON reports exceed the Windows pipe buffer. Drain
    // stdout while the child runs, retaining the deadline and a size cap.
    command.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn()?;
    let deadline = Instant::now() + timeout;
    let stdout = child.stdout.take().expect("piped diagnostic stdout");
    let (send, receive) = std::sync::mpsc::channel();
    if let Err(error) = thread::Builder::new()
        .name("opencl-report".into())
        .spawn(move || {
            let mut bytes = Vec::new();
            let result = stdout
                .take(2 * 1024 * 1024)
                .read_to_end(&mut bytes)
                .map(|_| bytes);
            let _ = send.send(result);
        })
    {
        terminate_child_bounded(&mut child);
        return Err(error);
    }

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                let Ok(stdout) = receive.recv_timeout(remaining) else {
                    return Ok(None);
                };
                return Ok(Some(Output {
                    status,
                    stdout: stdout?,
                    stderr: Vec::new(),
                }));
            }
            Ok(None) if Instant::now() >= deadline => {
                terminate_child_bounded(&mut child);
                return Ok(None);
            }
            Ok(None) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                thread::sleep(remaining.min(PROCESS_POLL_INTERVAL));
            }
            Err(error) => {
                terminate_child_bounded(&mut child);
                return Err(error);
            }
        }
    }
}

fn terminate_child_bounded(child: &mut Child) {
    let _ = child.kill();
    let deadline = Instant::now() + KILL_GRACE_PERIOD;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return,
            Ok(None) => thread::sleep(PROCESS_POLL_INTERVAL),
        }
    }
}

fn read_cached_scan(work_dir: &Path) -> Option<OpenClScan> {
    let cache = work_dir.join("diagnose-opencl.json");
    let raw = std::fs::read_to_string(&cache).ok()?;
    serde_json::from_str(&raw).ok()
}

fn scan_to_status(scan: &OpenClScan) -> OpenClStatus {
    let recommended = scan.recommended.as_ref();
    let recommended_entry = recommended.and_then(|selection| {
        scan.platforms
            .iter()
            .find(|p| p.index == selection.platform_id)
            .and_then(|p| p.devices.iter().find(|d| d.index == selection.device_id))
    });
    let recommended = recommended.filter(|_| recommended_entry.is_some_and(|d| d.is_discrete));
    OpenClStatus {
        cached: false,
        devices: scan
            .platforms
            .iter()
            .flat_map(|p| {
                p.devices.iter().filter(|d| d.is_discrete).map(move |d| {
                    (
                        SensorDevice {
                            platform: p.index,
                            device: d.index,
                            vendor: detect_vendor(&d.vendor, &d.name),
                            pci_bdf: d.pci_bdf,
                        },
                        d.name.clone(),
                    )
                })
            })
            .collect(),
        warnings: scan.warnings.clone(),
        recommended_platform: recommended.map(|r| r.platform_id),
        recommended_device: recommended.map(|r| r.device_id),
        recommended_slug: recommended
            .map(|r| r.device_slug.clone())
            .unwrap_or_default(),
        recommended_name: recommended
            .map(|r| r.device_name.clone())
            .unwrap_or_default(),
        recommended_vram_mb: recommended_entry.map(|d| d.vram_mb).unwrap_or(0),
        recommended_compute_units: recommended_entry.map(|d| d.compute_units).unwrap_or(0),
        usable_devices: scan
            .platforms
            .iter()
            .flat_map(|p| {
                p.devices
                    .iter()
                    .filter(|d| d.is_discrete)
                    .map(move |d| (p.index, d.index))
            })
            .collect(),
    }
}

/// Apply the scan recommendation on first run, or repair a saved selection
/// that disappeared after a driver update.
pub fn apply_recommended_opencl(
    status: &OpenClStatus,
    platform_id: &mut u32,
    device_id: &mut u32,
    opencl_configured_in_ini: bool,
) -> Option<String> {
    if !status.has_usable_device() {
        return None;
    }
    if opencl_configured_in_ini && status.selection_is_usable(*platform_id, *device_id) {
        return None;
    }
    let (rp, rd) = (status.recommended_platform?, status.recommended_device?);
    let changed = rp != *platform_id || rd != *device_id;
    *platform_id = rp;
    *device_id = rd;
    if !changed && opencl_configured_in_ini {
        return None;
    }
    Some(format!(
        "OpenCL: automatic device {} / platform {} ({})",
        rd, rp, status.recommended_name
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIMEOUT_CHILD_ENV: &str = "HACASH_PANEL_TIMEOUT_CHILD";

    fn timeout_test_command(mode: &str) -> Command {
        let mut command = Command::new(std::env::current_exe().expect("test executable"));
        command
            .arg("--exact")
            .arg("opencl_status::tests::timeout_child_entrypoint")
            .arg("--nocapture")
            .env(TIMEOUT_CHILD_ENV, mode);
        command
    }

    #[test]
    fn timeout_child_entrypoint() {
        if std::env::var(TIMEOUT_CHILD_ENV).as_deref() == Ok("many-gpus") {
            println!("{}", "x".repeat(256 * 1024));
        }
        if std::env::var(TIMEOUT_CHILD_ENV).as_deref() == Ok("slow") {
            thread::sleep(Duration::from_secs(5));
        }
    }

    #[test]
    fn bounded_command_collects_successful_output() {
        let mut command = timeout_test_command("fast");
        let output = run_command_with_timeout(&mut command, Duration::from_secs(2))
            .expect("command should run")
            .expect("command should not time out");
        assert!(output.status.success());
    }

    #[test]
    fn large_reports_do_not_deadlock_the_probe_pipe() {
        let mut command = timeout_test_command("many-gpus");
        let output = run_command_with_timeout(&mut command, Duration::from_secs(3))
            .expect("test diagnostic")
            .expect("drained before timeout");
        assert!(output.status.success());
        assert!(output.stdout.len() >= 256 * 1024);
    }

    #[test]
    fn bounded_command_kills_a_hung_diagnostic() {
        let mut command = timeout_test_command("slow");
        let started = Instant::now();
        let output = run_command_with_timeout(&mut command, Duration::from_millis(80))
            .expect("timeout should be handled");
        assert!(output.is_none());
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn cached_gpu_cannot_select_or_start_a_worker() {
        let status = OpenClStatus {
            cached: true,
            recommended_platform: Some(0),
            recommended_device: Some(3),
            usable_devices: vec![(0, 3)],
            ..Default::default()
        };
        let (mut p, mut d) = (0, 0);
        assert!(!status.has_usable_device());
        assert_eq!(
            apply_recommended_opencl(&status, &mut p, &mut d, false),
            None
        );
        assert_eq!((p, d), (0, 0));
        assert!(status.selected_summary(p, d).contains("Saved scan"));
    }

    #[test]
    fn selected_device_is_distinct_from_recommended_and_missing_ids() {
        let primary = SensorDevice {
            platform: 0,
            device: 3,
            vendor: GpuVendor::Nvidia,
            pci_bdf: Some([5, 0, 0]),
        };
        let manual = SensorDevice {
            platform: 2,
            device: 0,
            vendor: detect_vendor("AMD", "Radeon"),
            pci_bdf: Some([9, 0, 0]),
        };
        let mut status = OpenClStatus {
            recommended_platform: Some(0),
            recommended_device: Some(3),
            recommended_name: "Primary".into(),
            usable_devices: vec![(0, 3), (2, 0)],
            devices: vec![(primary, "Primary".into()), (manual, "Manual".into())],
            ..Default::default()
        };
        assert!(status.selected_summary(2, 0).contains("Manual"));
        assert!(!status.selected_summary(2, 0).contains("Primary"));
        assert!(status.selected_summary(0, 1).contains("unavailable"));
        assert!(status.selected_summary(0, 3).contains("Primary"));
        assert_eq!(status.probe_sensor(2, 0, false), Some(manual));
        assert_eq!(status.probe_sensor(2, 0, true), Some(primary));
        assert_eq!(status.probe_sensor(0, 7, false), Some(primary));
        assert_eq!(status.sensor(0, 0), None);
        assert!(thermal_probe_valid(
            Some(manual),
            Some(manual),
            Some((64.0, false))
        ));
        assert!(!thermal_probe_valid(
            Some(primary),
            Some(manual),
            Some((64.0, true))
        ));
        assert!(!thermal_probe_valid(Some(manual), Some(manual), None));
        assert!(!thermal_probe_valid(
            Some(manual),
            Some(manual),
            Some((0.0, true))
        ));
        let changed_bus = SensorDevice {
            pci_bdf: Some([10, 0, 0]),
            ..manual
        };
        assert!(!thermal_probe_valid(
            Some(manual),
            Some(changed_bus),
            Some((64.0, true))
        ));
        status.cached = true;
        assert_eq!(status.probe_sensor(2, 0, false), None);
        assert_eq!(status.probe_sensor(2, 0, true), None);
    }

    #[test]
    fn stale_saved_selection_is_repaired() {
        let status = OpenClStatus {
            recommended_platform: Some(2),
            recommended_device: Some(1),
            recommended_name: "Test GPU".into(),
            usable_devices: vec![(2, 1)],
            ..Default::default()
        };
        let mut platform = 0;
        let mut device = 0;
        assert!(apply_recommended_opencl(&status, &mut platform, &mut device, true).is_some());
        assert_eq!((platform, device), (2, 1));
    }

    #[test]
    fn valid_manual_selection_is_preserved() {
        let status = OpenClStatus {
            recommended_platform: Some(2),
            recommended_device: Some(1),
            usable_devices: vec![(0, 0), (2, 1)],
            ..Default::default()
        };
        let mut platform = 0;
        let mut device = 0;
        assert!(apply_recommended_opencl(&status, &mut platform, &mut device, true).is_none());
        assert_eq!((platform, device), (0, 0));
    }
}
