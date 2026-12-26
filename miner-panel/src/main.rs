mod assets;
mod config;
mod connect;
mod currency;
mod dashboard;
mod db1;
mod fleet;
mod fonts;
mod hacash_config;
mod help_options;
mod history;
mod i18n;
mod mining_control;
mod mining_kind;
mod node_sync;
mod opencl_status;
mod platform;
mod preflight;
mod presets;
mod public_pool;
mod stats_poll;
mod theme;
mod ui_dashboard_tab;
mod ui_help_tab;
mod ui_logs_tab;
mod ui_settings;
mod ui_settings_tab;
mod worker_log_tail;

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use app::efficiency::{EfficiencyMode, MiningStatsSnapshot};
use app::gpu_arch::{GpuVendor, profile_vendor};
use config::{
    BenchmarkConfigBackup, PanelSettings, apply_benchmark_ini, apply_loaded_ini,
    commit_benchmark_backup, create_benchmark_backup, interrupted_benchmark_backup, load_panel_ini,
    recover_interrupted_benchmark, restore_benchmark_backup, write_diaworker_config,
    write_poworker_benchmark_config, write_poworker_config,
};
use connect::{
    ConnectMode, PoolInfo, SOLO_DEFAULT, connect_port, load_pool_directory, normalize_connect,
};

/// Small UI preference file kept next to the panel, so the view a user picked
/// is still there next time they open it.
fn ui_prefs_path(work_dir: &std::path::Path) -> std::path::PathBuf {
    work_dir.join("panel-ui.json")
}

fn load_simple_mode(work_dir: &std::path::Path) -> bool {
    std::fs::read_to_string(ui_prefs_path(work_dir))
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|v| v.get("simple_mode").and_then(|b| b.as_bool()))
        .unwrap_or(true) // a first-time user starts in the simple view
}

fn save_simple_mode(work_dir: &std::path::Path, simple: bool) {
    let _ = std::fs::write(
        ui_prefs_path(work_dir),
        format!("{{\n  \"simple_mode\": {simple}\n}}\n"),
    );
}
use currency::{Currency, load_currency, save_currency};
use eframe::egui;
use hacash_config::{
    DiamondMinerSettings, find_hacash_config, read_diamond_miner, read_reward_wallet,
    validate_bid_password, validate_diamond_settings, validate_hacd_wallet, validate_wallet,
    write_diamond_miner, write_hac_miner_only,
};
use i18n::{Lang, Strings, load_lang, save_lang, strings};
use mining_kind::{MiningKind, load_mining_kind, save_mining_kind};
use presets::resolve_panel_tuning;
use presets::{CpuPreset, GpuPreset, cpu_presets, gpu_idx_for_opencl, gpu_presets};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 820.0])
            .with_min_inner_size([900.0, 650.0]),
        ..Default::default()
    };
    eframe::run_native(
        "HAC Miner Panel",
        options,
        Box::new(|cc| Ok(Box::new(MinerApp::new(cc)))),
    )
}

#[derive(Clone, Copy)]
enum OpenClAction {
    InitialScan { preserve_selection: bool },
    AutoDetect,
    StartMining,
    AutoTune,
}

struct OpenClProbeResult {
    status: opencl_status::OpenClStatus,
    /// `None` when thermal protection is disabled or no usable GPU exists.
    thermal_available: Option<bool>,
    /// Which vendor was asked, and whether anything on this machine reports that
    /// GPU's power draw. `None` when there was no usable GPU to ask about.
    ///
    /// It decides whether Eco, Profit balance and Maximum hashrate are three
    /// choices or one: with no per-candidate watt figure the tuner divides every
    /// shape by the same configured constant, so all three rank identically and
    /// an operator who picks Eco is handed Max. That is worth a line next to the
    /// picker, and this is what tells the picker.
    ///
    /// The vendor is carried with the answer because the answer is only about
    /// that vendor: an AMD card measured through the display driver says nothing
    /// about the Intel card the operator switched the picker to a second later.
    /// A mismatch means the panel has not asked yet, and it says nothing.
    power_measured: Option<(GpuVendor, bool)>,
}

struct MinerApp {
    work_dir: PathBuf,
    config_path: PathBuf,
    dia_config_path: PathBuf,
    hacash_config_path: PathBuf,
    stats_path: PathBuf,
    poworker_path: PathBuf,
    cpu_worker_path: PathBuf,
    diaworker_path: PathBuf,
    wallet: String,
    hac_wallet: String,
    hacd_wallet: String,
    mining_kind: MiningKind,
    bid_password: String,
    bid_min: String,
    bid_max: String,
    bid_step: String,
    cpu_presets: Vec<CpuPreset>,
    gpu_presets: Vec<GpuPreset>,
    lang: Lang,
    currency: Currency,
    cpu_idx: usize,
    gpu_idx: usize,
    mode_idx: usize,
    power_cost: f32,
    hac_price: f32,
    platform_id: u32,
    device_id: u32,
    use_cuda: bool,
    connect: String,
    connect_mode: ConnectMode,
    pool_preset_idx: usize,
    /// Built-in pools plus any from a `pools.json` next to the exe (updatable).
    pool_directory: Vec<PoolInfo>,
    /// poworker knobs surfaced in the GUI so no file editing is ever needed.
    nonce_max: u32,
    notice_wait: u64,
    /// Result text of the last "Test connection" / "Test upstream" reachability probe.
    connect_test_status: preflight::Reachability,
    upstream_test_status: preflight::Reachability,
    /// Newcomer view: three steps and one button. Remembered across restarts.
    simple_mode: bool,
    /// Does this package ship a full node? A miner-only package does not, and
    /// then "mine with my own full node" cannot work: the setup screen greys
    /// that choice out and says why, instead of letting Start fail later.
    /// Re-checked periodically so dropping hacash.exe in works without a restart.
    fullnode_present: bool,
    fullnode_checked_at: Instant,
    max_temp_c: u32,
    pause_unprofitable: bool,
    work_groups: u32,
    unit_size: u32,
    gpu_profile: String,
    benchmarking: bool,
    benchmark_child: Option<Child>,
    benchmark_log_rx: Option<Receiver<String>>,
    benchmark_stop_rx: Option<Receiver<Result<(), String>>>,
    benchmark_stop_message: Option<String>,
    benchmark_config_backup: Option<BenchmarkConfigBackup>,
    benchmark_last_log: String,
    stats_next_read: Instant,
    pending_start: Option<mining_control::PendingStart>,
    /// Set only while a solo start is waiting for the node to catch up.
    /// Drives the progress bar; None means nothing is syncing.
    sync_status: Option<node_sync::SyncStatus>,
    mining: bool,
    child: Option<Child>,
    worker_stop_rx: Option<Receiver<Result<(), String>>>,
    worker_stop_failed: bool,
    restart_worker: Option<(PathBuf, Instant)>,
    restart_attempts: u8,
    worker_started_at: Option<Instant>,
    stats: MiningStatsSnapshot,
    status_msg: String,
    log_rx: Option<Receiver<String>>,
    fullnode_log_rx: Option<Receiver<String>>,
    last_worker_log: String,
    tab: usize,
    logo_texture: Option<egui::TextureHandle>,
    opencl_status: opencl_status::OpenClStatus,
    /// What the last probe found out about a GPU's power sensor, and which
    /// vendor it asked. `None` until a probe has answered, which is why the mode
    /// picker says nothing rather than guessing before then.
    power_measured: Option<(GpuVendor, bool)>,
    opencl_probe_rx: Option<Receiver<OpenClProbeResult>>,
    pending_opencl_action: Option<OpenClAction>,
    auto_select_detected_gpu: bool,
    fleet: fleet::FleetState,
    /// Host public free-IP pool (hac-pool) from this panel.
    public_pool: public_pool::PublicPoolSettings,
    public_pool_child: Option<Child>,
    public_pool_running: bool,
    public_pool_status: String,
}

impl MinerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        fonts::setup_fonts(&cc.egui_ctx);
        theme::setup_theme(&cc.egui_ctx);
        let work_dir = exe_dir();
        let logo_texture = assets::load_logo(&cc.egui_ctx, &work_dir);
        let config_path = work_dir.join("poworker.config.ini");
        let interrupted_benchmark_recovery = recover_interrupted_benchmark(&config_path);
        let pending_recovery_backup = if interrupted_benchmark_recovery.is_err() {
            interrupted_benchmark_backup(&config_path)
        } else {
            None
        };
        let dia_config_path = work_dir.join("diaworker.config.ini");
        let hacash_config_path = find_hacash_config(&work_dir);
        let mining_kind = load_mining_kind(&work_dir);
        let diamond = read_diamond_miner(&hacash_config_path);
        let hac_wallet = read_reward_wallet(&hacash_config_path);
        let hacd_wallet = diamond.reward.clone();
        let wallet = match mining_kind {
            MiningKind::Hacd => hacd_wallet.clone(),
            MiningKind::Hac => hac_wallet.clone(),
        };
        let stats_path = work_dir.join("miner-stats.json");
        let fleet = fleet::FleetState::load(&work_dir, &stats_path);
        let public_pool = public_pool::load_settings(&work_dir);
        let poworker_path = platform::find_worker(&work_dir, "poworker");
        let cpu_worker_path =
            work_dir.join(format!("poworker-cpu{}", std::env::consts::EXE_SUFFIX));
        let diaworker_path = platform::find_worker(&work_dir, "diaworker");
        let cpus = cpu_presets();
        let gpus = gpu_presets();
        let lang = load_lang(&work_dir);
        let currency = load_currency(&work_dir, lang);
        let t = strings(lang);
        let mut cpu_idx = 0usize;
        let mut gpu_idx = 6usize; // rx9070xt default
        let mut mode_idx = 1usize;
        let mut power_cost = currency.default_power_cost();
        let mut hac_price = 0.0f32;
        let mut platform_id = 0u32;
        let mut device_id = 0u32;
        let mut use_cuda = false;
        let mut connect = SOLO_DEFAULT.to_string();
        let mut max_temp_c = 0u32;
        let mut pause_unprofitable = false;
        let ini_path = work_dir.join("poworker.config.ini");
        let loaded_ini = load_panel_ini(&ini_path);
        let opencl_configured_in_ini =
            loaded_ini.platform_id.is_some() || loaded_ini.device_id.is_some();
        apply_loaded_ini(
            &loaded_ini,
            &cpus,
            &gpus,
            &mut cpu_idx,
            &mut gpu_idx,
            &mut mode_idx,
            &mut platform_id,
            &mut device_id,
            &mut connect,
            &mut power_cost,
            &mut hac_price,
            &mut max_temp_c,
            &mut pause_unprofitable,
            &mut use_cuda,
            currency,
        );
        if mining_kind == MiningKind::Hacd {
            // The thread count above came from `poworker.config.ini`, which is
            // the only file the rest of these settings live in. A HACD operator's
            // thread count is written to `diaworker.config.ini` and was never
            // read back, so every restart threw the choice away and the panel
            // showed a number the diamond miner was not running. Read the file
            // this mode actually writes.
            if let Some(sv) = load_panel_ini(&dia_config_path).supervene {
                if let Some(i) = presets::cpu_idx_for_supervene(&cpus, sv) {
                    cpu_idx = i;
                }
            }
            if cpus[cpu_idx].supervene == 0 {
                // The smallest rung was the old substitute and it is the wrong
                // one: a diamond miner that must pick something picks the machine.
                cpu_idx = presets::hacd_default_idx(&cpus).unwrap_or(cpu_idx);
            }
        }
        let mode = match mode_idx {
            0 => EfficiencyMode::Eco,
            2 => EfficiencyMode::Max,
            _ => EfficiencyMode::Profit,
        };
        let mut work_groups = 0u32;
        let mut unit_size = 0u32;
        let mut gpu_profile = String::new();
        if loaded_ini.work_groups.is_some()
            || loaded_ini.unit_size.is_some()
            || loaded_ini.gpu_profile.is_some()
            || loaded_ini.gpu_slug.is_some()
        {
            apply_benchmark_ini(
                &loaded_ini,
                &gpus,
                &mut gpu_idx,
                &mut work_groups,
                &mut unit_size,
                &mut gpu_profile,
                mode,
            );
        } else {
            let tuning = resolve_panel_tuning(&gpus[gpu_idx], mode);
            work_groups = tuning.work_groups;
            unit_size = tuning.unit_size;
            gpu_profile = tuning.profile.to_string();
        }
        let opencl_status = opencl_status::load_cached_opencl_status(&work_dir);
        let gpu_configured_in_ini = loaded_ini.gpu_slug.is_some();
        // The setup file is a hint only. Use live IDs and capabilities to select
        // a preset, even when a previous run left a valid-looking JSON report.
        let status_msg = if mining_kind == MiningKind::Hacd {
            "HACD · CPU".to_string()
        } else if gpus[gpu_idx].slug == "none" {
            "HAC · CPU".to_string()
        } else {
            t.label_opencl.to_string()
        };
        let connect_mode = ConnectMode::for_connect(&connect);
        let pool_directory = load_pool_directory(&work_dir);
        let simple_mode = load_simple_mode(&work_dir);
        let fullnode_present = platform::find_fullnode(&work_dir).is_file();
        let mut app = Self {
            work_dir,
            config_path,
            dia_config_path,
            hacash_config_path,
            stats_path,
            poworker_path,
            cpu_worker_path,
            diaworker_path,
            wallet,
            hac_wallet,
            hacd_wallet,
            mining_kind,
            bid_password: diamond.bid_password,
            bid_min: diamond.bid_min,
            bid_max: diamond.bid_max,
            bid_step: diamond.bid_step,
            cpu_presets: cpus,
            gpu_presets: gpus,
            lang,
            currency,
            cpu_idx,
            gpu_idx,
            mode_idx,
            power_cost,
            hac_price,
            platform_id,
            device_id,
            use_cuda,
            connect,
            connect_mode,
            pool_preset_idx: 0,
            pool_directory,
            nonce_max: u32::MAX,
            notice_wait: 45,
            connect_test_status: Default::default(),
            upstream_test_status: Default::default(),
            simple_mode,
            fullnode_present,
            fullnode_checked_at: Instant::now(),
            max_temp_c,
            pause_unprofitable,
            work_groups,
            unit_size,
            gpu_profile,
            benchmarking: false,
            benchmark_child: None,
            benchmark_log_rx: None,
            benchmark_stop_rx: None,
            benchmark_stop_message: None,
            benchmark_config_backup: pending_recovery_backup,
            benchmark_last_log: String::new(),
            stats_next_read: Instant::now(),
            pending_start: None,
            sync_status: None,
            mining: false,
            child: None,
            worker_stop_rx: None,
            worker_stop_failed: false,
            restart_worker: None,
            restart_attempts: 0,
            worker_started_at: None,
            stats: MiningStatsSnapshot::default(),
            status_msg,
            log_rx: None,
            tab: 0,
            fullnode_log_rx: None,
            last_worker_log: String::new(),
            logo_texture,
            opencl_status,
            power_measured: None,
            opencl_probe_rx: None,
            pending_opencl_action: None,
            auto_select_detected_gpu: !gpu_configured_in_ini,
            fleet,
            public_pool,
            public_pool_child: None,
            public_pool_running: false,
            public_pool_status: String::new(),
        };
        if mining_kind == MiningKind::Hac && app.gpu_presets[app.gpu_idx].slug != "none" {
            app.request_opencl_probe(OpenClAction::InitialScan {
                preserve_selection: opencl_configured_in_ini,
            });
        }
        match interrupted_benchmark_recovery {
            Ok(true) => {
                app.status_msg =
                    "Recovered mining settings after an interrupted Auto Tune. Checking OpenCL..."
                        .to_string();
            }
            Err(error) => {
                app.status_msg =
                    format!("Auto Tune recovery needs attention: {error}. The backup was kept.");
            }
            Ok(false) => {}
        }
        app
    }

    fn miner_badge_state(&self) -> theme::MinerBadgeState {
        theme::miner_badge_state(self.mining, self.stats.paused_unprofitable)
    }

    fn miner_status_label(&self) -> &str {
        let t = self.t();
        match self.miner_badge_state() {
            theme::MinerBadgeState::Mining => t.mining_status,
            theme::MinerBadgeState::Paused => t.paused_unprofitable,
            theme::MinerBadgeState::Stopped => t.stopped_status,
        }
    }

    fn opencl_probe_active(&self) -> bool {
        self.opencl_probe_rx.is_some()
    }

    fn benchmark_operation_active(&self) -> bool {
        self.benchmarking
            || self.benchmark_stop_rx.is_some()
            || self.benchmark_config_backup.is_some()
    }

    fn benchmark_stopping(&self) -> bool {
        self.benchmark_stop_rx.is_some()
    }

    fn worker_stopping(&self) -> bool {
        self.worker_stop_rx.is_some()
    }

    fn worker_stop_needs_restart(&self) -> bool {
        self.worker_stop_failed
    }

    fn worker_operation_active(&self) -> bool {
        self.mining
            || self.pending_start.is_some()
            || self.restart_worker.is_some()
            || self.worker_stopping()
            || self.worker_stop_needs_restart()
            || matches!(self.pending_opencl_action, Some(OpenClAction::StartMining))
    }

    fn mining_settings_locked(&self) -> bool {
        self.worker_operation_active()
            || self.benchmark_operation_active()
            || self.opencl_probe_active()
    }

    fn efficiency_mode(&self) -> EfficiencyMode {
        match self.mode_idx {
            0 => EfficiencyMode::Eco,
            2 => EfficiencyMode::Max,
            _ => EfficiencyMode::Profit,
        }
    }

    fn apply_panel_tuning(&mut self) {
        let gpu = &self.gpu_presets[self.gpu_idx];
        let tuning = resolve_panel_tuning(gpu, self.efficiency_mode());
        self.work_groups = tuning.work_groups;
        self.unit_size = tuning.unit_size;
        self.gpu_profile = tuning.profile.to_string();
    }

    fn t(&self) -> Strings {
        let mut t = strings(self.lang);
        if self.official_full() {
            self.db1_labels(&mut t);
        }
        t
    }

    fn cpu_label(&self, idx: usize) -> &str {
        &self.cpu_presets[idx].label
    }

    /// CPU threads the panel will really write for the currently selected
    /// worker. Not always the picker's raw number: see
    /// `config::effective_supervene`. Every place that shows the operator a
    /// thread count goes through here, so the dashboard cannot claim one number
    /// while the config file holds another.
    fn configured_cpu_threads(&self) -> u32 {
        config::effective_supervene(
            self.cpu_presets[self.cpu_idx].supervene,
            self.gpu_presets[self.gpu_idx].slug,
            self.mining_kind == MiningKind::Hacd,
        )
    }

    fn gpu_label(&self, idx: usize) -> &str {
        self.gpu_presets[idx].label
    }

    fn mode_label(&self, idx: usize) -> &str {
        let t = self.t();
        match idx {
            0 => t.mode_eco,
            2 => t.mode_max,
            _ => t.mode_profit,
        }
    }

    fn convert_money(&mut self, from: Currency, to: Currency) {
        if from == to {
            return;
        }
        self.power_cost = Currency::convert(self.power_cost as f64, from, to) as f32;
        let (min, max) = to.power_cost_range();
        self.power_cost = self.power_cost.clamp(min, max);
    }

    fn set_currency(&mut self, currency: Currency) {
        if self.currency == currency {
            return;
        }
        let from = self.currency;
        self.convert_money(from, currency);
        self.currency = currency;
        save_currency(&self.work_dir, currency);
    }

    fn set_lang(&mut self, lang: Lang) {
        if self.lang == lang {
            return;
        }
        let new_currency = Currency::default_for_lang(lang);
        self.convert_money(self.currency, new_currency);
        self.lang = lang;
        self.currency = new_currency;
        save_lang(&self.work_dir, lang);
        save_currency(&self.work_dir, new_currency);
        let t = strings(lang);
        if self.mining {
            self.status_msg = t.mining_active.to_string();
        } else {
            self.status_msg = t.ready_status.to_string();
        }
    }

    fn panel_settings(&self) -> PanelSettings {
        PanelSettings {
            cpu: self.cpu_presets[self.cpu_idx].clone(),
            gpu: self.gpu_presets[self.gpu_idx].clone(),
            gpu_profile: self.gpu_profile.clone(),
            mode: self.efficiency_mode(),
            power_cost_kwh: Currency::convert(self.power_cost as f64, self.currency, Currency::Eur),
            hac_price: Currency::convert(self.hac_price as f64, Currency::Usd, Currency::Eur),
            platform_id: self.platform_id,
            device_id: self.device_id,
            use_cuda: self.use_cuda,
            connect: self.connect.clone(),
            stats_file: self.stats_path.to_string_lossy().to_string(),
            opencl_dir: opencl_dir_for(&self.work_dir),
            max_temp_c: self.max_temp_c,
            pause_if_unprofitable: self.pause_unprofitable && self.mining_kind == MiningKind::Hac,
            benchmark_seconds: 0,
            idle_start_hour: 255,
            idle_end_hour: 255,
            benchmark_fine_sweep: true,
            thermal_gpu_index: self.device_id,
            work_groups: self.work_groups,
            unit_size: self.unit_size,
            nonce_max: self.nonce_max,
            notice_wait: self.notice_wait,
            // In Pool mode the address the user already typed doubles as the
            // pool payout address, so payouts need no extra step. Solo leaves it
            // empty, keeping worker requests identical to a plain fullnode's.
            pool_worker: match self.connect_mode {
                ConnectMode::Pool => self.wallet.trim().to_string(),
                ConnectMode::Solo => String::new(),
            },
        }
    }

    /// Master Panel tab: the fleet worker table (local miner + remote/VPS miners).
    fn ui_master(&mut self, ui: &mut egui::Ui) {
        self.fleet.show_master(ui, &self.stats);
    }

    fn set_mining_kind(&mut self, kind: MiningKind) {
        if kind == self.mining_kind {
            return;
        }
        match self.mining_kind {
            MiningKind::Hac => self.hac_wallet = self.wallet.trim().to_string(),
            MiningKind::Hacd => self.hacd_wallet = self.wallet.trim().to_string(),
        }
        self.mining_kind = kind;
        self.wallet = match kind {
            MiningKind::Hac => self.hac_wallet.clone(),
            MiningKind::Hacd => self.hacd_wallet.clone(),
        };
        if kind == MiningKind::Hacd && self.cpu_presets[self.cpu_idx].supervene == 0 {
            if let Some(idx) = presets::hacd_default_idx(&self.cpu_presets) {
                self.cpu_idx = idx;
            }
        }
        self.status_msg = match kind {
            MiningKind::Hac => "HAC".to_string(),
            MiningKind::Hacd => "HACD · CPU".to_string(),
        };
        save_mining_kind(&self.work_dir, kind);
        if kind == MiningKind::Hac && self.gpu_presets[self.gpu_idx].slug != "none" {
            self.request_opencl_probe(OpenClAction::InitialScan {
                preserve_selection: true,
            });
        }
    }

    fn request_opencl_probe(&mut self, action: OpenClAction) {
        if self.opencl_probe_active() {
            // Reuse the live scan already in flight. Thermal capability is
            // always collected when enabled, so queued Start/Auto Tune can
            // safely resume from the same result.
            self.pending_opencl_action = Some(action);
            self.status_msg = "Checking OpenCL GPU...".to_string();
            return;
        }
        let work_dir = self.work_dir.clone();
        let platform_id = self.platform_id;
        let device_id = self.device_id;
        let thermal_required = self.max_temp_c > 0;
        let prefer_recommended = self.auto_select_detected_gpu
            || matches!(
                action,
                OpenClAction::AutoDetect
                    | OpenClAction::InitialScan {
                        preserve_selection: false
                    }
            );
        // The vendor decides which sensor could answer at all: AMD through the
        // display driver or rocm-smi/amd-smi, NVIDIA through nvidia-smi, Intel
        // through nothing. Taken from the chosen preset, which is the same thing
        // `write_poworker_config` writes into `gpu_profile`.
        let vendor = profile_vendor(self.gpu_presets[self.gpu_idx].profile);
        let (tx, rx) = mpsc::channel();
        let spawn_result = thread::Builder::new()
            .name("hacash-opencl-probe".to_string())
            .spawn(move || {
                let status = opencl_status::load_opencl_status(&work_dir);
                let sensor_device =
                    if !prefer_recommended && status.selection_is_usable(platform_id, device_id) {
                        device_id
                    } else {
                        status.recommended_device.unwrap_or(device_id)
                    };
                let thermal_available = if thermal_required && status.has_usable_device() {
                    Some(app::efficiency::read_thermal_c_with_gpu("", sensor_device).is_some())
                } else {
                    None
                };
                let power_measured = status.has_usable_device().then(|| {
                    (
                        vendor,
                        app::efficiency::board_power_is_measurable("", sensor_device, vendor),
                    )
                });
                let _ = tx.send(OpenClProbeResult {
                    status,
                    thermal_available,
                    power_measured,
                });
            });
        match spawn_result {
            Ok(_) => {
                self.opencl_probe_rx = Some(rx);
                self.pending_opencl_action = Some(action);
                self.status_msg = "Checking OpenCL GPU...".to_string();
            }
            Err(error) => {
                self.status_msg = format!("Could not start the OpenCL check: {error}");
            }
        }
    }

    fn cancel_opencl_probe(&mut self) {
        if self.opencl_probe_rx.take().is_some() {
            self.pending_opencl_action = None;
            self.status_msg = "OpenCL check cancelled.".to_string();
        }
    }

    fn apply_detected_gpu_preset(&mut self, reset_tuning: bool) -> bool {
        let Some(idx) = gpu_idx_for_opencl(
            &self.gpu_presets,
            &self.opencl_status.recommended_name,
            &self.opencl_status.recommended_slug,
            self.opencl_status.recommended_vram_mb,
        ) else {
            return false;
        };
        if idx != self.gpu_idx || reset_tuning {
            self.gpu_idx = idx;
            // This reset is essential on first run: setup configs can contain
            // generic amd_profit/WG1536/US96 values that are unsafe for the
            // actual GPU discovered asynchronously.
            self.apply_panel_tuning();
        }
        true
    }

    fn validate_opencl_probe(
        &mut self,
        result: OpenClProbeResult,
        force_recommended_selection: bool,
        require_start_checks: bool,
    ) -> Result<(), String> {
        let status = result.status;
        // Recorded whatever the rest of this validation decides, including on
        // the error paths below: whether the card reports watts is a fact about
        // the machine, and the mode picker needs it even when the probe found a
        // problem worth refusing on.
        self.power_measured = result.power_measured;
        if !status.has_usable_device() {
            let detail = status.warnings.first().cloned().unwrap_or_else(|| {
                format!(
                    "No compatible OpenCL GPU. Check the vendor driver with {}.",
                    crate::platform::find_worker(&self.work_dir, "list_opencl").display()
                )
            });
            self.opencl_status = status;
            return Err(detail);
        }
        if force_recommended_selection
            || !status.selection_is_usable(self.platform_id, self.device_id)
        {
            let _ = opencl_status::apply_recommended_opencl(
                &status,
                &mut self.platform_id,
                &mut self.device_id,
                !force_recommended_selection,
            );
        }
        self.opencl_status = status;
        if !require_start_checks {
            return Ok(());
        }
        let kernel_dir = PathBuf::from(opencl_dir_for(&self.work_dir));
        if !kernel_dir.join("x16rs_main.cl").is_file() {
            return Err(format!(
                "OpenCL kernels are missing: {}",
                kernel_dir.display()
            ));
        }
        if self.max_temp_c > 0 && result.thermal_available != Some(true) {
            return Err(
                "GPU temperature sensor is unavailable. Keep Max temperature at 0 (off), or install a supported GPU sensor CLI: rocm-smi / amd-smi for AMD, or nvidia-smi for NVIDIA."
                    .into(),
            );
        }
        Ok(())
    }

    fn poll_opencl_probe(&mut self) {
        let result = match self.opencl_probe_rx.as_ref().map(Receiver::try_recv) {
            Some(Ok(result)) => result,
            Some(Err(mpsc::TryRecvError::Empty)) | None => return,
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.opencl_probe_rx = None;
                self.pending_opencl_action = None;
                self.status_msg = "The OpenCL check stopped unexpectedly.".to_string();
                return;
            }
        };
        self.opencl_probe_rx = None;
        let Some(action) = self.pending_opencl_action.take() else {
            return;
        };
        let first_run_auto_select = self.auto_select_detected_gpu;
        let (force_recommended_selection, require_start_checks) = match action {
            OpenClAction::InitialScan { preserve_selection } => {
                (!preserve_selection || first_run_auto_select, false)
            }
            OpenClAction::AutoDetect => (true, true),
            OpenClAction::StartMining | OpenClAction::AutoTune => (first_run_auto_select, true),
        };
        if let Err(error) =
            self.validate_opencl_probe(result, force_recommended_selection, require_start_checks)
        {
            self.status_msg = format!("OpenCL: {error}");
            return;
        }

        let explicitly_detect = matches!(action, OpenClAction::AutoDetect);
        let tune_action = matches!(action, OpenClAction::AutoTune);
        let selected_is_recommended = self.platform_id
            == self.opencl_status.recommended_platform.unwrap_or(u32::MAX)
            && self.device_id == self.opencl_status.recommended_device.unwrap_or(u32::MAX);
        if first_run_auto_select || explicitly_detect || (tune_action && selected_is_recommended) {
            let reset_tuning = first_run_auto_select || explicitly_detect;
            if self.apply_detected_gpu_preset(reset_tuning) && first_run_auto_select {
                self.auto_select_detected_gpu = false;
            }
        }

        match action {
            OpenClAction::InitialScan { .. } | OpenClAction::AutoDetect => {
                self.status_msg = self
                    .opencl_status
                    .selected_summary(self.platform_id, self.device_id);
            }
            OpenClAction::StartMining => self.start_mining_after_opencl(),
            OpenClAction::AutoTune => self.run_benchmark_after_opencl(),
        }
    }

    /// Switch between the newcomer view and the full settings, and remember it.
    fn set_simple_mode(&mut self, simple: bool) {
        if self.simple_mode == simple {
            return;
        }
        self.simple_mode = simple;
        save_simple_mode(&self.work_dir, simple);
    }

    /// Is there a full node binary this panel could actually start?
    ///
    /// Cheap to call every frame: the filesystem is only asked every two
    /// seconds, which is often enough that a user who copies hacash.exe next to
    /// the panel sees the solo option come alive while they watch.
    fn refresh_fullnode_presence(&mut self) {
        if self.fullnode_checked_at.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.fullnode_checked_at = Instant::now();
        self.fullnode_present = platform::find_fullnode(&self.work_dir).is_file();
    }

    fn set_connect_mode(&mut self, mode: ConnectMode) {
        self.connect_mode = mode;
        if mode == ConnectMode::Solo {
            self.connect = SOLO_DEFAULT.to_string();
        }
    }

    fn apply_pool_preset(&mut self, idx: usize) {
        self.pool_preset_idx = idx;
        let Some(p) = self.pool_directory.get(idx).cloned() else {
            return;
        };
        // Empty connect = a pool whose address comes from its web config
        // generator; keep whatever the user has typed and let the note guide them.
        if !p.connect.is_empty() {
            self.connect = p.connect;
        }
        if let Some(v) = p.nonce_max {
            self.nonce_max = v;
        }
        if let Some(v) = p.notice_wait {
            self.notice_wait = v;
        }
    }

    /// Re-read `pools.json` next to the exe so freshly published pools appear
    /// without restarting the panel.
    fn refresh_pool_directory(&mut self) {
        self.pool_directory = load_pool_directory(&self.work_dir);
        if self.pool_preset_idx >= self.pool_directory.len() {
            self.pool_preset_idx = 0;
        }
    }

    /// Does this machine report the SELECTED GPU's power draw?
    ///
    /// `None` until a probe has answered about the vendor now selected. That is
    /// not the same as "no sensor": the panel has not asked, and a picker that
    /// warned on a question it never put would be as wrong as one that stayed
    /// quiet on a question it did.
    pub(crate) fn selected_gpu_power_measured(&self) -> Option<bool> {
        let vendor = profile_vendor(self.gpu_presets[self.gpu_idx].profile);
        match self.power_measured {
            Some((probed, measured)) if probed == vendor => Some(measured),
            _ => None,
        }
    }

    /// Is CUDA the backend this panel would actually write?
    ///
    /// The same three conditions `write_poworker_config` applies, so the button
    /// and the file can never disagree: a stale `use_cuda` on an AMD preset is
    /// written as `false` and must not be reported here as CUDA.
    pub(crate) fn cuda_backend_selected(&self) -> bool {
        let gpu = &self.gpu_presets[self.gpu_idx];
        self.mining_kind == MiningKind::Hac
            && config::cuda_backend_selected(self.use_cuda, gpu.slug, gpu.profile)
    }

    fn run_benchmark(&mut self) {
        let t = self.t();
        if self.mining_settings_locked() {
            return;
        }
        if self.mining_kind == MiningKind::Hacd {
            self.status_msg = "Auto Tune is for HAC OpenCL GPUs; HACD uses CPU mining.".to_string();
            return;
        }
        if self.gpu_presets[self.gpu_idx].slug == "none" {
            self.status_msg = t.no_gpu.to_string();
            return;
        }
        // Refused here rather than spent: with CUDA selected the panel writes
        // `use_cuda = true` / `use_opencl = false`, poworker's tuner refuses that
        // config, and every second of the wait and the settings rollback that
        // followed bought nothing. The button says the same sentence.
        if self.cuda_backend_selected() {
            self.status_msg = t.autotune_cuda_unsupported.to_string();
            return;
        }
        self.request_opencl_probe(OpenClAction::AutoTune);
    }

    fn run_benchmark_after_opencl(&mut self) {
        let t = self.t();
        if !self.poworker_path.exists() {
            self.status_msg = format!("{}\n{}", t.poworker_not_found, self.poworker_path.display());
            return;
        }
        let s = self.panel_settings();
        let backup = match create_benchmark_backup(&self.config_path) {
            Ok(backup) => backup,
            Err(error) => {
                self.status_msg = format!("Could not back up Auto Tune settings: {error}");
                return;
            }
        };
        if let Err(error) = write_poworker_benchmark_config(&self.config_path, &s, 90) {
            let restore = restore_benchmark_backup(&self.config_path, &backup);
            self.status_msg = match restore {
                Ok(()) => format!("{} {error}", t.save_error_prefix),
                Err(restore_error) => format!(
                    "{} {error}; exact config restore also failed: {restore_error}",
                    t.save_error_prefix
                ),
            };
            return;
        }
        self.benchmark_config_backup = Some(backup);
        mining_control::clear_worker_stats(&mut self.stats, &self.stats_path);
        let mut cmd = Command::new(&self.poworker_path);
        cmd.current_dir(&self.work_dir)
            .arg(&self.config_path)
            .env_remove("HACASH_REPEAT16_BENCH_SECONDS");
        match Self::spawn_worker_with_logs(&mut cmd) {
            Ok((child, rx)) => {
                self.benchmark_child = Some(child);
                self.benchmark_log_rx = Some(rx);
                self.benchmark_last_log.clear();
                self.benchmarking = true;
                self.stats_next_read = Instant::now();
                self.status_msg = t.benchmark_running.to_string();
            }
            Err(error) => {
                let restore = self.restore_exact_benchmark_config();
                self.status_msg = match restore {
                    Ok(()) => format!("{} {error}", t.start_failed_prefix),
                    Err(restore_error) => format!(
                        "{} {error}; exact config restore failed: {restore_error}",
                        t.start_failed_prefix
                    ),
                };
            }
        }
    }

    fn restore_exact_benchmark_config(&mut self) -> Result<(), String> {
        let Some(backup) = self.benchmark_config_backup.as_ref() else {
            return Ok(());
        };
        restore_benchmark_backup(&self.config_path, backup).map_err(|error| error.to_string())?;
        self.benchmark_config_backup = None;
        Ok(())
    }

    fn commit_benchmark_config(&mut self) -> Result<(), String> {
        let Some(backup) = self.benchmark_config_backup.as_ref() else {
            return Err("Auto Tune backup marker is missing".to_string());
        };
        commit_benchmark_backup(backup).map_err(|error| error.to_string())?;
        self.benchmark_config_backup = None;
        Ok(())
    }

    fn poll_benchmark_stop(&mut self) -> bool {
        let result = match self.benchmark_stop_rx.as_ref().map(Receiver::try_recv) {
            Some(Ok(result)) => result,
            Some(Err(mpsc::TryRecvError::Empty)) => return true,
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                Err("worker reaper stopped unexpectedly".to_string())
            }
            None => return false,
        };
        self.benchmark_stop_rx = None;
        self.benchmarking = false;
        self.benchmark_log_rx = None;
        mining_control::clear_worker_stats(&mut self.stats, &self.stats_path);
        let base = self
            .benchmark_stop_message
            .take()
            .unwrap_or_else(|| "Auto Tune stopped.".to_string());
        match result {
            Ok(()) => match self.restore_exact_benchmark_config() {
                Ok(()) => self.status_msg = base,
                Err(error) => {
                    self.status_msg = format!(
                        "{base} Exact settings restore failed: {error}. The recovery backup was kept."
                    );
                }
            },
            Err(error) => {
                self.status_msg = format!(
                    "Could not confirm Auto Tune stopped: {error}. Settings stay locked and the recovery backup was kept."
                );
            }
        }
        true
    }

    fn poll_benchmark(&mut self) {
        if self.poll_benchmark_stop() {
            return;
        }
        if !self.benchmarking {
            return;
        }
        let t = self.t();
        if let Some(rx) = &self.benchmark_log_rx {
            while let Ok(line) = rx.try_recv() {
                if !line.trim().is_empty() {
                    self.benchmark_last_log = line;
                }
            }
        }

        let wait_result = match self.benchmark_child.as_mut() {
            Some(child) => child.try_wait(),
            None => {
                self.benchmarking = false;
                self.benchmark_log_rx = None;
                mining_control::clear_worker_stats(&mut self.stats, &self.stats_path);
                self.status_msg = match self.restore_exact_benchmark_config() {
                    Ok(()) => {
                        "Auto Tune stopped because its worker process is unavailable. Previous settings were restored."
                            .to_string()
                    }
                    Err(error) => format!(
                        "Auto Tune worker is unavailable and exact settings restore failed: {error}"
                    ),
                };
                return;
            }
        };
        let exit = match wait_result {
            Ok(Some(exit)) => exit,
            Ok(None) => return,
            Err(error) => {
                if let Some(child) = self.benchmark_child.take() {
                    self.benchmark_stop_rx = Some(mining_control::queue_child_termination(child));
                    self.benchmark_stop_message = Some(format!(
                        "{} benchmark status failed: {error}. Previous settings were restored.",
                        t.start_failed_prefix
                    ));
                    self.status_msg = "Stopping Auto Tune safely...".to_string();
                } else {
                    self.benchmarking = false;
                    let restore = self.restore_exact_benchmark_config();
                    self.status_msg = match restore {
                        Ok(()) => {
                            format!("{} benchmark status failed: {error}", t.start_failed_prefix)
                        }
                        Err(restore_error) => format!(
                            "{} benchmark status failed: {error}; restore failed: {restore_error}",
                            t.start_failed_prefix
                        ),
                    };
                }
                return;
            }
        };

        self.benchmark_child = None;
        self.benchmark_log_rx = None;
        self.benchmarking = false;
        if !exit.success() {
            mining_control::clear_worker_stats(&mut self.stats, &self.stats_path);
            let base = format!("{} benchmark exited with {exit}", t.start_failed_prefix);
            self.status_msg = match self.restore_exact_benchmark_config() {
                Ok(()) => format!("{base}. Previous settings were restored."),
                Err(error) => format!("{base}; exact settings restore failed: {error}"),
            };
            return;
        }
        let loaded = load_panel_ini(&self.config_path);
        if loaded.benchmark_seconds != Some(0) {
            mining_control::clear_worker_stats(&mut self.stats, &self.stats_path);
            let base = if self.benchmark_last_log.is_empty() {
                "OpenCL benchmark did not produce a valid profile.".to_string()
            } else {
                format!("OpenCL benchmark failed: {}", self.benchmark_last_log)
            };
            self.status_msg = match self.restore_exact_benchmark_config() {
                Ok(()) => format!("{base} Previous settings were restored."),
                Err(error) => format!("{base} Exact settings restore failed: {error}"),
            };
            return;
        }
        if let Err(error) = self.commit_benchmark_config() {
            let restore = self.restore_exact_benchmark_config();
            self.status_msg = match restore {
                Ok(()) => format!(
                    "Auto Tune result could not be committed ({error}); previous settings were restored."
                ),
                Err(restore_error) => format!(
                    "Auto Tune result could not be committed ({error}) and restore failed: {restore_error}"
                ),
            };
            return;
        }
        let mode = self.efficiency_mode();
        apply_benchmark_ini(
            &loaded,
            &self.gpu_presets,
            &mut self.gpu_idx,
            &mut self.work_groups,
            &mut self.unit_size,
            &mut self.gpu_profile,
            mode,
        );
        mining_control::clear_worker_stats(&mut self.stats, &self.stats_path);
        self.status_msg = t.benchmark_done.to_string();
    }

    fn stop_benchmark(&mut self) {
        if self.benchmark_stop_rx.is_some() {
            return;
        }
        let was_active = self.benchmark_operation_active() || self.benchmark_child.is_some();
        if let Some(child) = self.benchmark_child.take() {
            self.benchmark_stop_rx = Some(mining_control::queue_child_termination(child));
            self.benchmark_stop_message =
                Some("Auto Tune cancelled. Previous mining settings were restored.".to_string());
            self.status_msg = "Stopping Auto Tune safely...".to_string();
            return;
        }
        self.benchmarking = false;
        self.benchmark_log_rx = None;
        if was_active {
            mining_control::clear_worker_stats(&mut self.stats, &self.stats_path);
            self.benchmark_last_log.clear();
            self.status_msg = match self.restore_exact_benchmark_config() {
                Ok(()) => {
                    "Auto Tune cancelled. Previous mining settings were restored.".to_string()
                }
                Err(error) => format!(
                    "Auto Tune cleanup failed: {error}. The exact recovery backup was kept."
                ),
            };
        }
    }

    fn diamond_settings(&self) -> DiamondMinerSettings {
        DiamondMinerSettings {
            reward: self.wallet.clone(),
            bid_password: self.bid_password.clone(),
            bid_min: self.bid_min.clone(),
            bid_max: self.bid_max.clone(),
            bid_step: self.bid_step.clone(),
        }
    }

    fn save_config(&mut self) -> bool {
        let t = self.t();
        let normalized_connect = match normalize_connect(&self.connect) {
            Ok(connect) => connect,
            Err(e) => {
                self.status_msg = format!("Invalid connection: {e}");
                return false;
            }
        };
        self.connect = normalized_connect;
        if self.official_full()
            && self.connect_mode == ConnectMode::Pool
            && connect::is_local_connect(&self.connect)
            && connect_port(&self.connect) == Some(8080)
        {
            self.status_msg = if self.mining_kind == MiningKind::Hacd {
                self.db1_diamond_notice()
            } else if self.lang == Lang::El {
                "Επίλεξε τον τοπικό κόμβο για το 127.0.0.1:8080."
            } else {
                "Choose the local node for 127.0.0.1:8080."
            }
            .into();
            return false;
        }
        if self.managed_db1() {
            if self.mining_kind == MiningKind::Hacd {
                self.status_msg = self.db1_diamond_notice().to_owned();
                return false;
            }
            if self.connect != SOLO_DEFAULT {
                self.status_msg = format!("DB1 · RPC {SOLO_DEFAULT}");
                return false;
            }
        }
        let wallet_check = match self.mining_kind {
            MiningKind::Hac => validate_wallet(&self.wallet),
            MiningKind::Hacd => validate_hacd_wallet(&self.wallet),
        };
        if let Err(e) = wallet_check {
            self.status_msg = if e == "empty" {
                t.wallet_required.to_string()
            } else {
                let hint = match self.mining_kind {
                    MiningKind::Hac => t.wallet_hint,
                    MiningKind::Hacd => t.hacd_wallet_hint,
                };
                format!("{} {hint}", t.wallet_invalid_prefix)
            };
            return false;
        }
        if self.mining_kind == MiningKind::Hacd && !self.official_full() {
            // The node refuses a blank password AND the publicly known "123456"
            // (its private key is public). Catching both here keeps the user in
            // the panel with a readable message instead of a startup panic.
            if let Err(reason) = validate_bid_password(&self.bid_password) {
                self.status_msg = if reason == "well_known" {
                    t.bid_password_insecure.to_string()
                } else {
                    t.bid_password_required.to_string()
                };
                return false;
            }
        }
        if self.mining_kind == MiningKind::Hacd && !self.official_full() {
            if let Err(e) = validate_diamond_settings(&self.diamond_settings()) {
                self.status_msg = e;
                return false;
            }
        }
        if !self.power_cost.is_finite()
            || self.power_cost < 0.0
            || !self.hac_price.is_finite()
            || self.hac_price < 0.0
        {
            self.status_msg = "Power cost and HAC price must be valid non-negative numbers.".into();
            return false;
        }
        self.wallet = self.wallet.trim().to_string();
        match self.mining_kind {
            MiningKind::Hac => self.hac_wallet = self.wallet.clone(),
            MiningKind::Hacd => self.hacd_wallet = self.wallet.clone(),
        }
        let s = self.panel_settings();
        let rpc_port = if self.connect_mode == ConnectMode::Solo {
            connect_port(&self.connect)
        } else {
            None
        };
        save_mining_kind(&self.work_dir, self.mining_kind);
        if self.official_full() && self.connect_mode == ConnectMode::Pool {
            // External work is configured at its source. Never save a pool
            // address or a remote node's bidding credentials into DB1.
            let (path, result) = match self.mining_kind {
                MiningKind::Hac => (
                    &self.config_path,
                    write_poworker_config(&self.config_path, &s),
                ),
                MiningKind::Hacd => (
                    &self.dia_config_path,
                    write_diaworker_config(&self.dia_config_path, &s),
                ),
            };
            if let Err(error) = result {
                self.status_msg = format!("{} {error}", t.save_error_prefix);
                return false;
            }
            self.status_msg = format!("{} {}", t.saved_prefix, path.display());
            return true;
        }
        match self.mining_kind {
            MiningKind::Hac => {
                if let Err(e) = write_poworker_config(&self.config_path, &s) {
                    self.status_msg = format!("{} {e}", t.save_error_prefix);
                    return false;
                }
                if let Err(e) =
                    write_hac_miner_only(&self.hacash_config_path, &self.wallet, rpc_port)
                {
                    self.status_msg = format!("{} {e}", t.save_error_prefix);
                    return false;
                }
                self.status_msg = format!(
                    "{} {} + {}",
                    t.saved_prefix,
                    self.config_path.display(),
                    self.hacash_config_path.display()
                );
            }
            MiningKind::Hacd => {
                if let Err(e) = write_diaworker_config(&self.dia_config_path, &s) {
                    self.status_msg = format!("{} {e}", t.save_error_prefix);
                    return false;
                }
                if let Err(e) = write_diamond_miner(
                    &self.hacash_config_path,
                    &self.wallet,
                    &self.diamond_settings(),
                    rpc_port,
                ) {
                    self.status_msg = format!("{} {e}", t.save_error_prefix);
                    return false;
                }
                self.status_msg = format!(
                    "{} {} + {}",
                    t.saved_prefix,
                    self.dia_config_path.display(),
                    self.hacash_config_path.display()
                );
            }
        }
        true
    }
}

/// The five screens. `tab` keeps its historical indices, because
/// `ui_settings_tab` writes it too and renumbering would be a rename that buys
/// nothing; a new screen takes the next free number rather than a tidy one.
const TAB_SETUP: usize = 0;
const TAB_OVERVIEW: usize = 1;
const TAB_HELP: usize = 2;
const TAB_MASTER: usize = 3;
const TAB_LOGS: usize = 4;

/// Cut a label down so a long pool address cannot push the value out of the
/// sidebar. Counts characters, not bytes, so it cannot split a Thai or Cyrillic
/// name in the middle of one.
fn shorten(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let kept: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{kept}\u{2026}")
}

impl MinerApp {
    /// Name of the screen currently shown, for the header strip.
    fn page_title(&self) -> &'static str {
        let t = self.t();
        match self.tab {
            TAB_SETUP => t.tab_settings,
            TAB_HELP => t.tab_help,
            TAB_MASTER => t.nav_master_panel,
            TAB_LOGS => i18n::log_labels(self.lang).nav_logs,
            _ => t.tab_dashboard,
        }
    }

    /// What the worker is actually pointed at, in a few characters.
    ///
    /// A pool is named only while the address in the settings box is still the
    /// one that preset wrote. The moment the operator edits it, the address is
    /// the truth and the preset name would be a comfortable lie.
    fn sidebar_connection_label(&self, t: &Strings) -> String {
        if self.connect_mode == ConnectMode::Solo {
            return shorten(t.connect_solo, 20);
        }
        let named = self
            .pool_directory
            .get(self.pool_preset_idx)
            .filter(|p| !p.connect.is_empty() && p.connect == self.connect)
            .map(|p| p.name.as_str());
        shorten(named.unwrap_or(self.connect.as_str()), 20)
    }

    /// The left navigation column from mockup 1: brand, two labelled groups of
    /// screens, and the live status block pinned to the bottom.
    ///
    /// Five entries, not the mockup's nine. "HAC Mining", "HACD Mining",
    /// "Pools", "Hardware" and "Full Node" are drawn there as separate
    /// destinations, and this build has no such screens: they are sections
    /// inside Setup and the Overview. A nav item that leads nowhere is worse
    /// than an absent one, so they are absent. "Logs" is here because the
    /// worker's own output is now read and kept, so there is a screen behind it.
    fn ui_sidebar(&mut self, ctx: &egui::Context, t: &Strings) {
        let (online, total) = self.fleet.workers_online();
        let fleet_badge = format!("{online}/{total}");
        let live =
            self.mining && stats_poll::snapshot_is_live(&self.stats, stats_poll::now_unix_ms());
        egui::SidePanel::left("nav")
            .resizable(false)
            .exact_width(236.0)
            .frame(theme::sidebar_frame())
            .show(ctx, |ui| {
                // Nav items carry their own 40px height and read as a list, so
                // the page's 12px paragraph spacing between them is wrong here.
                ui.spacing_mut().item_spacing.y = 4.0;
                theme::sidebar_brand(
                    ui,
                    self.logo_texture.as_ref(),
                    "HAC Miner",
                    t.header_subtitle,
                );

                theme::nav_section_label(ui, t.nav_section_mining);
                if theme::nav_item(
                    ui,
                    self.tab == TAB_OVERVIEW,
                    theme::TabIcon::Overview,
                    t.tab_dashboard,
                    if live { Some("live") } else { None },
                ) {
                    self.tab = TAB_OVERVIEW;
                }
                if theme::nav_item(
                    ui,
                    self.tab == TAB_SETUP,
                    theme::TabIcon::Setup,
                    t.tab_settings,
                    None,
                ) {
                    self.tab = TAB_SETUP;
                }

                theme::nav_section_label(ui, t.nav_section_control);
                if theme::nav_item(
                    ui,
                    self.tab == TAB_MASTER,
                    theme::TabIcon::Fleet,
                    t.nav_master_panel,
                    Some(fleet_badge.as_str()),
                ) {
                    self.tab = TAB_MASTER;
                }
                // The badge is the number of lines actually held, so the entry
                // says whether there is anything to read before it is opened.
                let log_lines = worker_log_tail::line_count();
                let log_badge = (log_lines > 0).then(|| log_lines.to_string());
                if theme::nav_item(
                    ui,
                    self.tab == TAB_LOGS,
                    theme::TabIcon::Logs,
                    i18n::log_labels(self.lang).nav_logs,
                    log_badge.as_deref(),
                ) {
                    self.tab = TAB_LOGS;
                }
                if theme::nav_item(
                    ui,
                    self.tab == TAB_HELP,
                    theme::TabIcon::Help,
                    t.tab_help,
                    None,
                ) {
                    self.tab = TAB_HELP;
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    self.ui_sidebar_status(ui, t);
                });
            });
    }

    /// Four facts, none of them decorative: is the worker hashing, how far
    /// along is the node when it is catching up, what is the worker talking to,
    /// and has auto-recovery started spending its retries.
    fn ui_sidebar_status(&self, ui: &mut egui::Ui, t: &Strings) {
        use theme::colors;
        let (dot, tint) = match self.miner_badge_state() {
            theme::MinerBadgeState::Mining => (colors::ACCENT, colors::ACCENT),
            theme::MinerBadgeState::Paused => (colors::GOLD_DIM, colors::GOLD),
            theme::MinerBadgeState::Stopped => (colors::TEXT_DIM, colors::TEXT_MUTED),
        };
        let worker = shorten(self.miner_status_label(), 20);
        let connection = self.sidebar_connection_label(t);
        let retrying = self.restart_attempts > 0 || self.restart_worker.is_some();
        let recovery = if retrying {
            format!(
                "{}/{}",
                self.restart_attempts,
                stats_poll::MAX_RESTART_ATTEMPTS
            )
        } else {
            t.status_ready.to_string()
        };
        let sync = self
            .sync_status
            .as_ref()
            .map(|s| format!("{:.0}%", s.progress * 100.0));

        let mut rows = vec![theme::SidebarStatus {
            dot: Some(dot),
            label: t.status_worker,
            value: &worker,
            tint,
        }];
        // The node row appears only while a start is waiting on the node. The
        // panel does not otherwise know the chain tip, and inventing "Synced"
        // out of silence is the exact failure this block exists to prevent.
        if let Some(sync) = sync.as_ref() {
            rows.push(theme::SidebarStatus {
                dot: None,
                label: t.status_node,
                value: sync,
                tint: colors::ACCENT,
            });
        }
        rows.push(theme::SidebarStatus {
            dot: None,
            label: t.status_pool,
            value: &connection,
            tint: colors::TEXT,
        });
        rows.push(theme::SidebarStatus {
            dot: None,
            label: t.status_recovery,
            value: &recovery,
            tint: if retrying {
                colors::GOLD
            } else {
                colors::TEXT_MUTED
            },
        });
        theme::sidebar_status_card(ui, &rows);
    }
}

impl eframe::App for MinerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_opencl_probe();
        self.poll_stats();
        self.poll_public_pool();
        self.refresh_fullnode_presence();
        self.fleet.poll();
        ctx.request_repaint_after(Duration::from_millis(500));

        let t = self.t();
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{} v{}",
            t.window_title,
            env!("CARGO_PKG_VERSION")
        )));

        // The header is now a title strip, as in mockup 1: the product name,
        // then the name of the screen you are on. The logo moved into the
        // sidebar, which is where the mockup puts it and where it no longer
        // competes with the page heading directly beneath it.
        egui::TopBottomPanel::top("header")
            .frame(theme::header_frame())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(concat!(
                            "HAC MINER PANEL  v",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .size(12.5)
                        .strong()
                        .color(theme::colors::TEXT_MUTED),
                    );
                    ui.label(
                        egui::RichText::new("·")
                            .size(12.5)
                            .color(theme::colors::TEXT_DIM),
                    );
                    ui.label(
                        egui::RichText::new(self.page_title().to_uppercase())
                            .size(12.5)
                            .color(theme::colors::ACCENT),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("lang")
                            .icon(theme::combo_chevron)
                            .selected_text(self.lang.name())
                            .width(140.0)
                            .show_ui(ui, |ui| {
                                for lang in Lang::ALL {
                                    if ui
                                        .selectable_label(self.lang == lang, lang.name())
                                        .clicked()
                                    {
                                        self.set_lang(lang);
                                    }
                                }
                            });
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(t.label_language)
                                .color(theme::colors::TEXT_MUTED)
                                .size(13.0),
                        );
                        ui.add_space(14.0);
                        egui::ComboBox::from_id_salt("currency")
                            .icon(theme::combo_chevron)
                            .selected_text(self.currency.name())
                            .width(120.0)
                            .show_ui(ui, |ui| {
                                for c in Currency::ALL {
                                    if ui.selectable_label(self.currency == c, c.name()).clicked() {
                                        self.set_currency(c);
                                    }
                                }
                            });
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(t.label_currency)
                                .color(theme::colors::TEXT_MUTED)
                                .size(13.0),
                        );
                    });
                });
            });

        egui::TopBottomPanel::bottom("footer")
            .frame(theme::footer_frame())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let badge = self.miner_badge_state();
                    let badge_label = self.miner_status_label();
                    theme::footer_status_chip(ui, badge, badge_label);
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(&self.status_msg)
                            .color(theme::colors::TEXT_MUTED)
                            .size(13.0),
                    );
                    // In the footer on purpose: it is visible from every tab, so
                    // a user who wandered off to Settings still sees that the
                    // node is working rather than concluding it is broken. That
                    // is the whole failure this replaces, a stalled sync and a
                    // ready-looking panel being indistinguishable.
                    if let Some(sync) = self.sync_status.clone() {
                        let t = self.t();
                        ui.add_space(12.0);
                        ui.add(
                            egui::ProgressBar::new(sync.progress)
                                .desired_width(170.0)
                                .text(format!("{:.1}%", sync.progress * 100.0)),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {} ({} {})",
                                t.sync_title,
                                sync.height,
                                sync.blocks_behind(),
                                t.sync_behind
                            ))
                            .color(theme::colors::TEXT_MUTED)
                            .size(13.0),
                        )
                        .on_hover_text(t.sync_note);
                        // egui redraws on input; without this the bar would sit
                        // frozen while the node works, which looks like the very
                        // hang this is meant to disprove.
                        ctx.request_repaint_after(std::time::Duration::from_millis(500));
                    }
                });
            });

        self.ui_sidebar(ctx, &t);

        egui::CentralPanel::default()
            .frame(theme::content_frame())
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        TAB_SETUP => self.ui_settings(ui),
                        TAB_HELP => self.ui_help(ui),
                        TAB_MASTER => self.ui_master(ui),
                        TAB_LOGS => self.ui_logs(ui),
                        _ => self.ui_dashboard(ui),
                    });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // The app is already closing, so signal termination directly and do
        // not wait. Auto Tune's durable sidecar is recovered next launch.
        self.stop_mining_on_exit();
        public_pool::stop_pool(&mut self.public_pool_child);
        self.public_pool_running = false;
        if let Some(mut child) = self.benchmark_child.take() {
            let _ = child.kill();
        }
        self.benchmarking = false;
        self.benchmark_log_rx = None;
        self.fleet.stop();
    }
}

impl MinerApp {
    pub(crate) fn save_public_pool_settings(&mut self) {
        if let Err(e) = public_pool::save_settings(&self.work_dir, &self.public_pool) {
            self.public_pool_status = format!("Could not save pool settings: {e}");
        }
    }

    pub(crate) fn start_public_pool(&mut self) {
        if self.public_pool_running {
            self.public_pool_status = "Public pool already running.".into();
            return;
        }
        self.save_public_pool_settings();
        match public_pool::start_pool(&self.work_dir, &self.public_pool) {
            Ok(child) => {
                self.public_pool_child = Some(child);
                self.public_pool_running = true;
                if self.public_pool.mine_through_pool {
                    self.connect_mode = ConnectMode::Pool;
                    self.connect = public_pool::local_pool_connect(self.public_pool.http_port);
                }
                self.public_pool_status = format!(
                    "Public pool running - HTTP 0.0.0.0:{} · Stratum 0.0.0.0:{} · upstream {}",
                    self.public_pool.http_port,
                    self.public_pool.stratum_port,
                    self.public_pool.upstream
                );
                self.status_msg = self.public_pool_status.clone();
            }
            Err(e) => {
                self.public_pool_running = false;
                self.public_pool_status = e.clone();
                self.status_msg = e;
            }
        }
    }

    pub(crate) fn stop_public_pool(&mut self) {
        public_pool::stop_pool(&mut self.public_pool_child);
        self.public_pool_running = false;
        self.public_pool_status = "Public pool stopped.".into();
        self.status_msg = self.public_pool_status.clone();
    }

    pub(crate) fn poll_public_pool(&mut self) {
        if !self.public_pool_running {
            return;
        }
        if !public_pool::poll_pool(&mut self.public_pool_child) {
            self.public_pool_running = false;
            self.public_pool_status =
                "Public pool process exited. Start it again from Settings.".into();
        }
    }
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
}

fn opencl_dir_for(work_dir: &PathBuf) -> String {
    let packaged = work_dir.join("x16rs").join("opencl");
    if packaged.is_dir() {
        return format!("{}/", packaged.to_string_lossy().replace('\\', "/"));
    }

    // Developer builds run from target/debug and need the workspace kernels.
    // Release builds must use the kernels shipped beside the executable so a
    // missing package cannot silently compile sources from an unrelated tree.
    #[cfg(debug_assertions)]
    {
        let workspace = work_dir.join("..").join("..").join("x16rs").join("opencl");
        if workspace.is_dir() {
            return format!("{}/", workspace.to_string_lossy().replace('\\', "/"));
        }
    }

    format!("{}/", packaged.to_string_lossy().replace('\\', "/"))
}
