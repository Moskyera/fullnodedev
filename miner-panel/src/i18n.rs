#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    El,
    Tr,
    Zh,
    Ja,
    Es,
    Fr,
    Th,
    Ru,
}

impl Lang {
    pub fn repeat16(self) -> &'static str {
        match self {
            Lang::En => "X16RS · 16 rounds",
            Lang::El => "X16RS · 16 γύροι",
            Lang::Tr => "X16RS · 16 tur",
            Lang::Zh => "X16RS · 16 轮",
            Lang::Ja => "X16RS · 16 ラウンド",
            Lang::Es => "X16RS · 16 rondas",
            Lang::Fr => "X16RS · 16 tours",
            Lang::Th => "X16RS · 16 รอบ",
            Lang::Ru => "X16RS · 16 раундов",
        }
    }

    pub const ALL: [Lang; 9] = [
        Lang::En,
        Lang::El,
        Lang::Tr,
        Lang::Zh,
        Lang::Ja,
        Lang::Es,
        Lang::Fr,
        Lang::Th,
        Lang::Ru,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::El => "Ελληνικά",
            Lang::Tr => "Türkçe",
            Lang::Zh => "中文",
            Lang::Ja => "日本語",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::Th => "ไทย",
            Lang::Ru => "Русский",
        }
    }

    pub fn from_code(s: &str) -> Lang {
        match s.trim().to_lowercase().as_str() {
            "el" | "gr" => Lang::El,
            "tr" => Lang::Tr,
            "zh" | "cn" => Lang::Zh,
            "ja" | "jp" => Lang::Ja,
            "es" => Lang::Es,
            "fr" => Lang::Fr,
            "th" => Lang::Th,
            "ru" => Lang::Ru,
            _ => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::El => "el",
            Lang::Tr => "tr",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::Th => "th",
            Lang::Ru => "ru",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Strings {
    pub window_title: &'static str,
    pub header_subtitle: &'static str,
    pub tab_settings: &'static str,
    pub tab_dashboard: &'static str,
    pub tab_help: &'static str,
    /// Left sidebar. `nav_section_*` are group headings, drawn uppercase;
    /// `status_*` label the live block at the bottom of the sidebar.
    pub nav_section_mining: &'static str,
    pub nav_section_control: &'static str,
    pub nav_master_panel: &'static str,
    pub status_worker: &'static str,
    pub status_node: &'static str,
    pub status_pool: &'static str,
    pub status_recovery: &'static str,
    pub status_ready: &'static str,
    pub ready_status: &'static str,
    pub saved_prefix: &'static str,
    pub save_error_prefix: &'static str,
    pub poworker_not_found: &'static str,
    pub mining_active: &'static str,
    pub start_failed_prefix: &'static str,
    pub mining_stopped: &'static str,
    pub block_found: &'static str,
    pub miner_exited: &'static str,
    pub sync_title: &'static str,
    pub sync_note: &'static str,
    pub sync_behind: &'static str,
    pub fullnode_starting: &'static str,
    /// Shown between "the chain is caught up" and the worker actually
    /// starting. The node refuses to hand out work for the first 30
    /// seconds of its own life, so there is a real wait here that is
    /// neither starting nor syncing, and it needs its own words.
    pub node_warmup: &'static str,
    pub fullnode_not_ready: &'static str,
    pub fullnode_exe_not_found: &'static str,
    pub worker_error_prefix: &'static str,
    pub settings_intro: &'static str,
    pub label_cpu: &'static str,
    pub label_gpu: &'static str,
    pub label_backend: &'static str,
    pub label_mode: &'static str,
    pub mode_eco: &'static str,
    pub mode_profit: &'static str,
    pub mode_max: &'static str,
    /// Said next to the mode picker when this machine reports no power draw for
    /// the selected GPU.
    ///
    /// Without a per-candidate watt figure the tuner divides every shape by one
    /// configured constant, so hashes-per-joule and net-EUR are affine in the
    /// hashrate and Eco, Profit balance and Maximum hashrate rank identically.
    /// An operator who chose Eco is given Max. A mode that cannot differ must
    /// not silently pretend to, and this is where the choice is made.
    pub mode_no_power_sensor: &'static str,
    pub label_power_cost: &'static str,
    pub label_hac_price: &'static str,
    pub mining_hac: &'static str,
    pub mining_hacd: &'static str,
    pub label_bid_password: &'static str,
    pub label_bid_min: &'static str,
    pub label_bid_max: &'static str,
    pub label_bid_step: &'static str,
    pub bid_hint: &'static str,
    pub hacd_wallet_hint: &'static str,
    pub diaworker_not_found: &'static str,
    pub bid_password_required: &'static str,
    pub bid_password_insecure: &'static str,
    pub connect_solo: &'static str,
    pub connect_pool: &'static str,
    pub connect_pool_hint: &'static str,
    pub label_fullnode: &'static str,
    pub label_wallet: &'static str,
    pub wallet_hint: &'static str,
    pub wallet_required: &'static str,
    pub wallet_invalid_prefix: &'static str,
    pub wallet_restart_hint: &'static str,
    pub label_opencl: &'static str,
    pub platform: &'static str,
    pub device_hint: &'static str,
    pub btn_save: &'static str,
    pub btn_start_mining: &'static str,
    pub btn_stop: &'static str,
    pub mining_status: &'static str,
    pub stopped_status: &'static str,
    pub paused_unprofitable: &'static str,
    pub stat_hashrate: &'static str,
    pub stat_hac_day: &'static str,
    /// The power label for a figure the panel had to estimate from the
    /// configured `gpu_watts`. Every translation of it must keep the word
    /// "estimate": it is the only thing separating a guess from the reading
    /// below, and an operator's electricity cost is built on the difference.
    pub stat_power: &'static str,
    /// The power label for a figure the card's own sensor produced. Never used
    /// for a mixed total; see `stats_poll::watts_are_measured`.
    pub stat_power_measured: &'static str,
    /// Detail row naming the measured GPU board draw on its own, so a rig whose
    /// TOTAL is part estimate still shows the operator the part that is real.
    pub stat_gpu_board_power: &'static str,
    pub stat_cost_day: &'static str,
    pub stat_efficiency: &'static str,
    pub stat_block_height: &'static str,
    pub stat_net_day: &'static str,
    pub stat_gpu_profile: &'static str,
    pub stat_diamond_best: &'static str,
    /// Why the "best diamond" string looks weaker than it used to: the CPU
    /// miner now runs the sha3-only half of the difficulty check before the
    /// x16rs rounds, so the sampled best is drawn only from the nonces that
    /// passed it. Display only; the diamonds found and submitted are the same.
    pub stat_diamond_best_hint: &'static str,
    pub stat_cpu_threads: &'static str,
    pub dash_details_title: &'static str,
    pub dash_detail_cpu: &'static str,
    pub dash_detail_gpu: &'static str,
    pub dash_detail_connect: &'static str,
    pub dash_detail_wallet: &'static str,
    pub dash_detail_opencl: &'static str,
    pub dash_detail_gpu_hashrate: &'static str,
    pub dash_detail_effective_wg: &'static str,
    pub dash_wg_breakdown_full: &'static str,
    pub dash_wg_breakdown_simple: &'static str,
    pub dash_detail_tuning: &'static str,
    pub dash_detail_power_cost: &'static str,
    pub dash_detail_max_temp: &'static str,
    pub dash_detail_last_update: &'static str,
    pub dash_detail_stats_status: &'static str,
    pub dash_detail_diamond: &'static str,
    pub dash_no_data: &'static str,
    pub label_max_temp: &'static str,
    pub label_pause_unprofitable: &'static str,
    pub benchmark_running: &'static str,
    pub benchmark_done: &'static str,
    pub btn_start: &'static str,
    pub btn_stop_icon: &'static str,
    pub help_title: &'static str,
    pub help_step1: &'static str,
    pub help_step2: &'static str,
    pub help_step3: &'static str,
    pub help_work_dir_prefix: &'static str,
    pub help_miner_prefix: &'static str,
    pub help_opencl_tip: &'static str,
    pub help_hac_title: &'static str,
    pub help_hacd_title: &'static str,
    pub help_hacd_step1: &'static str,
    pub help_hacd_step2: &'static str,
    pub help_hacd_step3: &'static str,
    pub help_hacd_step4: &'static str,
    pub help_hacd_step5: &'static str,
    pub help_hardware_note: &'static str,
    pub help_options_title: &'static str,
    pub no_gpu: &'static str,
    pub label_language: &'static str,
    pub label_currency: &'static str,
    // Pool payouts. Every one of these describes money, or the absence of a
    // fact about money, so they must stay precise in every language: "unknown",
    // "nothing owed" and "not a payout pool" are three different statements and
    // none of them is "0 HAC".
    pub pool_pay_title: &'static str,
    pub pool_pay_total_paid: &'static str,
    pub pool_pay_owed: &'static str,
    pub pool_pay_in_flight: &'static str,
    pub pool_pay_last: &'static str,
    pub pool_pay_last_line: &'static str,
    pub pool_pay_last_tx: &'static str,
    pub pool_pay_never: &'static str,
    pub pool_pay_shares: &'static str,
    pub pool_pay_nothing_paid: &'static str,
    pub pool_pay_nothing_owed: &'static str,
    pub pool_pay_not_reported: &'static str,
    pub pool_pay_unknown: &'static str,
    pub pool_pay_waiting: &'static str,
    pub pool_pay_unreachable: &'static str,
    pub pool_pay_estimate_note: &'static str,
    pub pool_pay_amount_note: &'static str,
    pub pool_pay_solo: &'static str,
    pub pool_pay_node: &'static str,
    pub pool_pay_relay: &'static str,
    pub pool_pay_no_earnings: &'static str,
    pub pool_pay_unidentified: &'static str,
    pub pool_pay_no_address: &'static str,
    pub pool_pay_bad_address: &'static str,
    pub pool_pay_checked: &'static str,
    pub pool_terms_title: &'static str,
    pub pool_terms_scheme: &'static str,
    pub pool_terms_window: &'static str,
    pub pool_terms_share_factor: &'static str,
    pub pool_terms_fee: &'static str,
    pub pool_terms_minimum: &'static str,
    pub pool_terms_maturity: &'static str,
    pub pool_terms_interval: &'static str,
    pub pool_terms_unavailable: &'static str,
    pub pool_terms_source: &'static str,
    /// Note under the pool picker for HBIT, the pool this project builds. It
    /// says one checkable thing and no more: HBIT answers /terms and /earnings,
    /// so the panel can show its real terms and this miner's paid total, and it
    /// cannot do that for anybody else's pool. It promises no scheme, no fee,
    /// no minimum and no address, because none of those is the panel's to
    /// promise.
    pub pool_dir_hbit_note: &'static str,
    /// Setup screen: the four numbered steps, the two connection choices and
    /// the reasons a choice can be unavailable. `connect_solo_*` deliberately
    /// says "my own full node" and "no node, to a pool" rather than naming the
    /// protocol: it is the first decision a new miner makes.
    pub setup_page_title: &'static str,
    pub setup_page_sub: &'static str,
    pub step_mining_type_title: &'static str,
    pub step_mining_type_hint: &'static str,
    pub step_hardware_title: &'static str,
    pub step_hardware_hint: &'static str,
    pub step_profit_title: &'static str,
    pub step_profit_hint: &'static str,
    pub step_connection_title: &'static str,
    pub step_connection_hint: &'static str,
    pub step_bid_title: &'static str,
    pub mining_hac_sub: &'static str,
    pub mining_hacd_sub: &'static str,
    pub connect_solo_title: &'static str,
    pub connect_solo_sub: &'static str,
    pub connect_pool_title: &'static str,
    pub connect_pool_sub: &'static str,
    pub connect_solo_unavailable: &'static str,
    pub connect_solo_unavailable_hint: &'static str,
    pub connect_hacd_local_title: &'static str,
    pub connect_hacd_local_sub: &'static str,
    pub connect_hacd_remote_title: &'static str,
    pub connect_hacd_remote_sub: &'static str,
    pub autotune_title: &'static str,
    pub autotune_hint: &'static str,
    pub btn_run_autotune: &'static str,
    /// Said at the Auto Tune button when CUDA is the selected backend. The
    /// tuner measures OpenCL launch shapes only, so on CUDA the button does
    /// nothing and used to say so in OpenCL's words, never naming CUDA.
    pub autotune_cuda_unsupported: &'static str,
    pub label_thermal_wg_cap: &'static str,
    pub profit_fixed_note: &'static str,
    pub label_reachability: &'static str,
    pub btn_test_connection: &'static str,
    pub label_pool_directory: &'static str,
}

fn apply_format_template(template: &str, args: &[String]) -> String {
    let mut out = template.to_string();
    for arg in args {
        if let Some(idx) = out.find("{}") {
            out.replace_range(idx..idx + 2, arg);
        }
    }
    out
}

impl Strings {
    /// "effective / configured", and where a cap really bit, which one bit.
    ///
    /// `oom` and `thermal` are the clamps in force, not the raw fields from the
    /// snapshot: `oom_allowed_work_groups` is a count that equals the configured
    /// count on a healthy rig, so deciding here on `> 0` would name an OOM cap
    /// on every GPU that never had one. The caller decides what was clamped
    /// (`stats_poll::oom_clamp` / `thermal_clamp`) and this only says it.
    pub fn wg_breakdown_display(
        &self,
        effective: u32,
        configured: u32,
        oom: Option<u32>,
        thermal: Option<u32>,
    ) -> String {
        if oom.is_some() || thermal.is_some() {
            apply_format_template(
                self.dash_wg_breakdown_full,
                &[
                    effective.to_string(),
                    configured.to_string(),
                    match oom {
                        Some(oom) => oom.to_string(),
                        None => self.dash_no_data.to_string(),
                    },
                    match thermal {
                        Some(thermal) => thermal.to_string(),
                        None => self.dash_no_data.to_string(),
                    },
                ],
            )
        } else {
            apply_format_template(
                self.dash_wg_breakdown_simple,
                &[effective.to_string(), configured.to_string()],
            )
        }
    }

    /// "<amount>, paid <age> ago". The whole sentence is per language so each
    /// locale can put the time where its grammar wants it.
    pub fn pool_pay_last_display(&self, amount: &str, age: &str) -> String {
        apply_format_template(
            self.pool_pay_last_line,
            &[amount.to_string(), age.to_string()],
        )
    }

    pub fn pool_pay_checked_display(&self, age: &str) -> String {
        apply_format_template(self.pool_pay_checked, &[age.to_string()])
    }
}

pub fn strings(lang: Lang) -> Strings {
    match lang {
        Lang::En => Strings {
            window_title: "HAC Miner Panel",
            header_subtitle: "By Mosky",
            tab_settings: "Settings",
            tab_dashboard: "Dashboard",
            tab_help: "Help",
            nav_section_mining: "MINING",
            nav_section_control: "CONTROL",
            nav_master_panel: "Master Panel",
            status_worker: "Worker",
            status_node: "Node",
            status_pool: "Pool",
            status_recovery: "Auto-recovery",
            status_ready: "Ready",
            ready_status: "Ready: pick CPU/GPU and press Start.",
            saved_prefix: "Saved:",
            save_error_prefix: "Save error:",
            poworker_not_found: "poworker.exe not found: build first.\nSearched:",
            mining_active: "Mining active.",
            start_failed_prefix: "Failed to start:",
            mining_stopped: "Mining stopped.",
            block_found: "Block found!",
            miner_exited: "Miner exited (check that fullnode is running).",
            sync_title: "Node is downloading the chain",
            sync_note: "Mining starts on its own when this finishes. Blocks found at an old height are rejected.",
            sync_behind: "blocks behind",
            fullnode_starting: "Starting fullnode (hacash.exe): wait up to 45s...",
            node_warmup: "Node caught up: waiting for it to serve mining work...",
            fullnode_not_ready: "Fullnode not ready: start hacash.exe first, then press Start again:",
            fullnode_exe_not_found: "hacash.exe not found: build or copy next to miner-panel.exe:",
            worker_error_prefix: "Miner warning:",
            settings_intro: "Pick your CPU and GPU: the app configures everything automatically.",
            label_cpu: "Processor (CPU):",
            label_gpu: "Graphics card (GPU):",
            label_backend: "Backend:",
            label_mode: "Mode:",
            mode_eco: "Eco (less power)",
            mode_profit: "Profit balance (recommended)",
            mode_max: "Maximum hashrate",
            mode_no_power_sensor: "This GPU does not report its power draw on this machine, so the three modes cannot be told apart: Eco and Profit balance choose exactly what Maximum hashrate chooses.",
            label_power_cost: "Power cost (/kWh):",
            label_hac_price: "HAC price USD (optional):",
            mining_hac: "HAC blocks (poworker)",
            mining_hacd: "HACD diamonds + bids (diaworker)",
            label_bid_password: "Bid account password:",
            label_bid_min: "Min bid (HAC):",
            label_bid_max: "Max bid (HAC):",
            label_bid_step: "Bid step (HAC):",
            bid_hint: "Format: mei e.g. 1 = 1 HAC. Fullnode must run with [diamondminer].",
            hacd_wallet_hint: "Use your public HACD reward address starting with 1. Never enter a private key.",
            diaworker_not_found: "diaworker.exe not found: build first.\nSearched:",
            bid_password_required: "Enter bid account password for HACD mining.",
            bid_password_insecure: "The password 123456 is public: anyone can take those funds. Choose a different bid account password.",
            connect_solo: "Solo (fullnode)",
            connect_pool: "Pool (RPC)",
            connect_pool_hint: "Host:port with miner RPC API (not CUDA-only pools like hacashdot).",
            label_fullnode: "Fullnode (RPC):",
            label_wallet: "Reward wallet (HAC address):",
            wallet_hint: "Use your public HAC reward address starting with 1. Never enter a private key.",
            wallet_required: "Enter a valid HAC wallet address for rewards.",
            wallet_invalid_prefix: "Invalid wallet address:",
            wallet_restart_hint: "Restart fullnode (hacash.exe) after changing the wallet.",
            label_opencl: "OpenCL platform / device:",
            platform: "platform",
            device_hint: "device (usually 0)",
            btn_save: "Save settings",
            btn_start_mining: "Start mining",
            btn_stop: "Stop",
            mining_status: "MINING",
            stopped_status: "STOPPED",
            paused_unprofitable: "Paused: not profitable",
            stat_hashrate: "Hashrate",
            stat_hac_day: "HAC / day",
            stat_power: "Power (estimate)",
            stat_power_measured: "Power (measured)",
            stat_gpu_board_power: "GPU board",
            stat_cost_day: "Cost / day",
            stat_efficiency: "Efficiency",
            stat_block_height: "Block height",
            stat_net_day: "Net / day",
            stat_gpu_profile: "GPU profile",
            stat_diamond_best: "Best diamond",
            stat_diamond_best_hint: "Display only: sampled after the difficulty prefilter",
            stat_cpu_threads: "CPU threads",
            dash_details_title: "Configuration & connection",
            dash_detail_cpu: "CPU preset",
            dash_detail_gpu: "GPU preset",
            dash_detail_connect: "RPC / pool",
            dash_detail_wallet: "Reward wallet",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "GPU hashrate",
            dash_detail_effective_wg: "Effective work groups",
            dash_wg_breakdown_full: "eff {} / cfg {} · OOM {} · thermal {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "GPU tuning",
            dash_detail_power_cost: "Power cost",
            dash_detail_max_temp: "Max GPU temp",
            dash_detail_last_update: "Stats updated",
            dash_detail_stats_status: "Miner report",
            dash_detail_diamond: "Diamond #",
            dash_no_data: "-",
            label_max_temp: "Max GPU temp:",
            label_pause_unprofitable: "Pause if unprofitable",
            benchmark_running: "Measuring X16RS on the GPU · 16 rounds…",
            benchmark_done: "Benchmark done: best profile applied.",
            btn_start: "▶ Start",
            btn_stop_icon: "■ Stop",
            help_title: "3 steps for beginners:",
            help_step1: "1. Run the fullnode (hacash.exe) with miner RPC enabled.",
            help_step2: "2. Open this app → Settings → pick CPU + GPU → Start.",
            help_step3: "3. Check the Dashboard for hashrate, HAC/day and power cost.",
            help_work_dir_prefix: "Working folder:",
            help_miner_prefix: "Miner:",
            help_opencl_tip: "GPU not detected? Run list_opencl.exe: NVIDIA/AMD platform_id may be 0 or 1.",
            help_hac_title: "HAC: block mining",
            help_hacd_title: "HACD: diamonds + automatic bids",
            help_hacd_step1: "1. Run hacash.exe with diamond_form = true; bid wallet needs HAC balance.",
            help_hacd_step2: "2. Use your public HACD reward address starting with 1. Never enter a private key.",
            help_hacd_step3: "3. Settings → HACD → wallet, bid password, min/max/step (format 1 = 1 HAC).",
            help_hacd_step4: "4. Save & Start: diaworker mines; fullnode auto-bids via [diamondminer].",
            help_hacd_step5: "5. Restart fullnode (hacash.exe) after wallet or bid changes.",
            help_hardware_note: "HAC GPU mining uses OpenCL (AMD/Intel) or CUDA (NVIDIA). HACD is CPU/full-node only.",
            help_options_title: "Options reference (panel + .ini + executables)",
            no_gpu: "No GPU",
            label_language: "Language:",
            label_currency: "Currency:",
            pool_pay_title: "YOUR POOL PAYOUTS",
            pool_pay_total_paid: "Total paid to you",
            pool_pay_owed: "Owed to you (estimate)",
            pool_pay_in_flight: "Payment on its way",
            pool_pay_last: "Last payout",
            pool_pay_last_line: "{}, paid {} ago",
            pool_pay_last_tx: "Payout transaction",
            pool_pay_never: "No payout yet",
            pool_pay_shares: "Your shares in the pool's window",
            pool_pay_nothing_paid: "Nothing paid yet",
            pool_pay_nothing_owed: "Nothing owed right now",
            pool_pay_not_reported: "This pool does not report it",
            pool_pay_unknown: "Unknown",
            pool_pay_waiting: "Asking the pool...",
            pool_pay_unreachable: "The pool cannot be reached, so your earnings are unknown. Unknown is not zero: nothing has been lost, the panel simply has no answer yet.",
            pool_pay_estimate_note: "What you are owed is an estimate. It moves with every share and every block, and it is only final once the pool has paid it.",
            pool_pay_amount_note: "Amounts use Hacash notation: 1:248 is 1 HAC and 12:247 is 1.2 HAC.",
            pool_pay_solo: "You are mining solo on your own full node. There is no pool ledger: every block you find pays your reward wallet in full.",
            pool_pay_node: "This address is a plain full node, not a payout pool. It keeps no record per miner, so the block rewards go to that node's own reward wallet, not to you.",
            pool_pay_relay: "This address is a relay (hac-pool). It passes work through and keeps no wallet and no share record, so it never pays miners. The rewards go to the full node behind it.",
            pool_pay_no_earnings: "This pool answers, but it does not publish what each miner has earned. The panel will not guess an amount.",
            pool_pay_unidentified: "This address answers, but it publishes no terms and no earnings, so the panel cannot tell you what it pays. Ask the operator before you point real hashrate at it.",
            pool_pay_no_address: "No payout address is being sent to this pool, so it has nothing to credit. Set your reward wallet in Settings and use the pool connection.",
            pool_pay_bad_address: "The reward wallet is not a Hacash address the pool can pay. Correct it in Settings.",
            pool_pay_checked: "Checked {} ago",
            pool_terms_title: "POOL TERMS",
            pool_terms_scheme: "How it splits the reward",
            pool_terms_window: "Shares counted",
            pool_terms_share_factor: "Share difficulty",
            pool_terms_fee: "Pool fee",
            pool_terms_minimum: "Smallest payout",
            pool_terms_maturity: "Blocks before a reward can be paid",
            pool_terms_interval: "Payouts run every",
            pool_terms_unavailable: "This pool does not publish its terms. Ask the operator what it pays and what it keeps.",
            pool_terms_source: "Read from the pool itself, not from this panel.",
            pool_dir_hbit_note: "The pool this project builds and supports. It publishes its terms and each miner's earnings, so the panel reads the real scheme, fee, smallest payout and your own paid total live from the pool; for the other pools here it cannot. No address ships with the panel and none is verified: ask the operator for the host:port, or run the pool yourself.",
            setup_page_title: "Set Up Mining",
            setup_page_sub: "Hardware, connection, profitability and safety",
            step_mining_type_title: "Mining Type",
            step_mining_type_hint: "Mine HAC with a GPU or CPU. HACD uses CPU only.",
            step_hardware_title: "Hardware and Backend",
            step_hardware_hint: "Detected hardware and safe tuning for it.",
            step_profit_title: "Profit and Thermal Safety",
            step_profit_hint: "Profit controls never override temperature protection.",
            step_connection_title: "Connection and Rewards",
            step_connection_hint: "Where the work comes from, and where the coins go.",
            step_bid_title: "Diamond Bid Policy",
            mining_hac_sub: "OpenCL / CUDA GPU",
            mining_hacd_sub: "CPU and full node",
            connect_solo_title: "With my own full node",
            connect_solo_sub: "The panel runs a full node on this PC. Rewards go straight to your address.",
            connect_pool_title: "No node, to a pool",
            connect_pool_sub: "Send the work to a pool or to someone else's node.",
            connect_solo_unavailable: "Not available in this package",
            connect_solo_unavailable_hint: "This package ships no full node program. Copy hacash.exe next to the panel to mine with your own node, or pick a pool and point it at a node you already run.",
            connect_hacd_local_title: "Full node on this PC",
            connect_hacd_local_sub: "The panel starts the node and the diamond miner together.",
            connect_hacd_remote_title: "Full node on another PC",
            connect_hacd_remote_sub: "Point this miner at a node on your network.",
            autotune_title: "Automatic GPU Tuning",
            autotune_hint: "Measures 16 X16RS rounds per nonce and checks GPU results on the CPU.",
            btn_run_autotune: "Run Auto Tune",
            autotune_cuda_unsupported: "Auto Tune does not support the CUDA backend yet. It measures OpenCL launch shapes only. Switch Backend to OpenCL to tune, or set work groups and unit size by hand.",
            label_thermal_wg_cap: "Thermal work group cap",
            profit_fixed_note: "OOM fallback, dynamic CPU assist and the always on schedule are built in and always active, so they are not settings.",
            label_reachability: "Reachability",
            btn_test_connection: "Test connection",
            label_pool_directory: "Pool directory",
        },
        Lang::El => Strings {
            window_title: "HAC Miner Panel",
            header_subtitle: "By Mosky",
            tab_settings: "Ρυθμίσεις",
            tab_dashboard: "Dashboard",
            tab_help: "Βοήθεια",
            nav_section_mining: "ΕΞΟΡΥΞΗ",
            nav_section_control: "ΕΛΕΓΧΟΣ",
            nav_master_panel: "Κεντρικός πίνακας",
            status_worker: "Εργάτης",
            status_node: "Κόμβος",
            status_pool: "Pool",
            status_recovery: "Αυτόματη ανάκτηση",
            status_ready: "Έτοιμο",
            ready_status: "Έτοιμο: διάλεξε CPU/GPU και πάτα Έναρξη.",
            saved_prefix: "Αποθηκεύτηκε:",
            save_error_prefix: "Σφάλμα αποθήκευσης:",
            poworker_not_found: "Δεν βρέθηκε poworker.exe: κάνε build πρώτα.\nΑναζήτηση:",
            mining_active: "Mining ενεργό.",
            start_failed_prefix: "Αποτυχία εκκίνησης:",
            mining_stopped: "Mining σταμάτησε.",
            block_found: "Βρέθηκε block!",
            miner_exited: "Ο miner τερμάτισε (έλεγξε ότι τρέχει το fullnode).",
            sync_title: "Ο κόμβος κατεβάζει την αλυσίδα",
            sync_note: "Η εξόρυξη ξεκινά μόνη της μόλις τελειώσει. Ό,τι βρεθεί σε παλιό ύψος απορρίπτεται.",
            sync_behind: "blocks πίσω",
            fullnode_starting: "Εκκίνηση fullnode (hacash.exe): περίμενε έως 45 δευτ....",
            node_warmup: "Ο κόμβος είναι ενημερωμένος: αναμονή για εργασία εξόρυξης...",
            fullnode_not_ready: "Το fullnode δεν είναι έτοιμο: τρέξε πρώτα hacash.exe και πάτα Ξανά Έναρξη:",
            fullnode_exe_not_found: "Δεν βρέθηκε hacash.exe: build ή αντιγραφή δίπλα στο miner-panel.exe:",
            worker_error_prefix: "Προειδοποίηση miner:",
            settings_intro: "Διάλεξε τον επεξεργαστή και την κάρτα σου: το πρόγραμμα φτιάχνει τα πάντα αυτόματα.",
            label_cpu: "Επεξεργαστής (CPU):",
            label_gpu: "Κάρτα γραφικών (GPU):",
            label_backend: "Backend:",
            label_mode: "Λειτουργία:",
            mode_eco: "Οικονομικό (λιγότερο ρεύμα)",
            mode_profit: "Ισορροπία κέρδους (προτείνεται)",
            mode_max: "Μέγιστο hashrate",
            mode_no_power_sensor: "Αυτή η GPU δεν αναφέρει την κατανάλωσή της σε αυτό το μηχάνημα, οπότε οι τρεις λειτουργίες δεν ξεχωρίζουν: το Οικονομικό και η Ισορροπία κέρδους επιλέγουν ακριβώς ό,τι και το Μέγιστο hashrate.",
            label_power_cost: "Κόστος ρεύματος (/kWh):",
            label_hac_price: "Τιμή HAC USD (προαιρετικό):",
            mining_hac: "HAC blocks (poworker)",
            mining_hacd: "HACD diamonds + bids (diaworker)",
            label_bid_password: "Κωδικός bid account:",
            label_bid_min: "Ελάχ. bid (HAC):",
            label_bid_max: "Μέγ. bid (HAC):",
            label_bid_step: "Βήμα bid (HAC):",
            bid_hint: "Μορφή: mei π.χ. 1 = 1 HAC. Το fullnode χρειάζεται [diamondminer].",
            hacd_wallet_hint: "Χρησιμοποίησε τη δημόσια διεύθυνση ανταμοιβών HACD που αρχίζει με 1. Μην εισάγεις ποτέ ιδιωτικό κλειδί.",
            diaworker_not_found: "Δεν βρέθηκε diaworker.exe: κάνε build πρώτα.\nΑναζήτηση:",
            bid_password_required: "Βάλε κωδικό bid account για HACD mining.",
            bid_password_insecure: "Ο κωδικός 123456 είναι δημόσιος: οποιοσδήποτε μπορεί να πάρει αυτά τα χρήματα. Βάλε άλλον κωδικό bid account.",
            connect_solo: "Solo (fullnode)",
            connect_pool: "Pool (RPC)",
            connect_pool_hint: "Host:port με miner RPC API (όχι CUDA pools όπως hacashdot).",
            label_fullnode: "Fullnode (RPC):",
            label_wallet: "Wallet ανταμοιβών (διεύθυνση HAC):",
            wallet_hint: "Χρησιμοποίησε τη δημόσια διεύθυνση ανταμοιβών HAC που αρχίζει με 1. Μην εισάγεις ποτέ ιδιωτικό κλειδί.",
            wallet_required: "Βάλε έγκυρη διεύθυνση HAC για τις ανταμοιβές.",
            wallet_invalid_prefix: "Μη έγκυρη διεύθυνση wallet:",
            wallet_restart_hint: "Κάνε restart το fullnode (hacash.exe) μετά από αλλαγή wallet.",
            label_opencl: "OpenCL platform / device:",
            platform: "platform",
            device_hint: "device (συνήθως 0)",
            btn_save: "Αποθήκευση ρυθμίσεων",
            btn_start_mining: "Έναρξη mining",
            btn_stop: "Διακοπή",
            mining_status: "MINING",
            stopped_status: "ΣΤΑΜΑΤΗΜΕΝΟ",
            paused_unprofitable: "Παύση: δεν αξίζει οικονομικά",
            stat_hashrate: "Hashrate",
            stat_hac_day: "HAC / μέρα",
            stat_power: "Ρεύμα (εκτίμηση)",
            stat_power_measured: "Ρεύμα (μετρημένο)",
            stat_gpu_board_power: "Κάρτα GPU",
            stat_cost_day: "Κόστος / μέρα",
            stat_efficiency: "Απόδοση",
            stat_block_height: "Ύψος block",
            stat_net_day: "Καθαρό / μέρα",
            stat_gpu_profile: "Προφίλ GPU",
            stat_diamond_best: "Καλύτερο diamond",
            stat_diamond_best_hint: "Μόνο ένδειξη: δείγμα μετά το προφίλτρο δυσκολίας",
            stat_cpu_threads: "CPU threads",
            dash_details_title: "Ρυθμίσεις & σύνδεση",
            dash_detail_cpu: "CPU preset",
            dash_detail_gpu: "GPU preset",
            dash_detail_connect: "RPC / pool",
            dash_detail_wallet: "Wallet ανταμοιβών",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "GPU hashrate",
            dash_detail_effective_wg: "Effective work groups",
            dash_wg_breakdown_full: "eff {} / cfg {} · OOM {} · thermal {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "GPU tuning",
            dash_detail_power_cost: "Κόστος ρεύματος",
            dash_detail_max_temp: "Μέγ. θερμ. GPU",
            dash_detail_last_update: "Ενημέρωση stats",
            dash_detail_stats_status: "Αναφορά miner",
            dash_detail_diamond: "Diamond #",
            dash_no_data: "-",
            label_max_temp: "Μέγ. θερμ. GPU:",
            label_pause_unprofitable: "Παύση αν δεν αξίζει",
            benchmark_running: "Μέτρηση GPU με X16RS · 16 γύροι…",
            benchmark_done: "Benchmark έτοιμο: εφαρμόστηκε το καλύτερο profile.",
            btn_start: "▶ Έναρξη",
            btn_stop_icon: "■ Διακοπή",
            help_title: "3 βήματα για αρχάριους:",
            help_step1: "1. Τρέξε πρώτα το fullnode (hacash.exe) με ενεργό miner RPC.",
            help_step2: "2. Άνοιξε αυτό το πρόγραμμα → Ρυθμίσεις → διάλεξε CPU + GPU → Έναρξη.",
            help_step3: "3. Δες το Dashboard για hashrate, HAC/μέρα και κόστος ρεύματος.",
            help_work_dir_prefix: "Φάκελος εργασίας:",
            help_miner_prefix: "Miner:",
            help_opencl_tip: "Δεν φαίνεται GPU; Τρέξε list_opencl.exe: NVIDIA/AMD platform_id μπορεί 0 ή 1.",
            help_hac_title: "HAC: block mining",
            help_hacd_title: "HACD: diamonds + αυτόματα bids",
            help_hacd_step1: "1. Τρέξε hacash.exe με diamond_form = true· το bid wallet χρειάζεται HAC.",
            help_hacd_step2: "2. Χρησιμοποίησε τη δημόσια διεύθυνση ανταμοιβών HACD που αρχίζει με 1. Μην εισάγεις ποτέ ιδιωτικό κλειδί.",
            help_hacd_step3: "3. Ρυθμίσεις → HACD → wallet, κωδικός bid, min/max/step (1 = 1 HAC).",
            help_hacd_step4: "4. Αποθήκευση & Έναρξη: diaworker κάνει mine· fullnode κάνει bid στο [diamondminer].",
            help_hacd_step5: "5. Κάνε restart το fullnode μετά από αλλαγή wallet ή bid.",
            help_hardware_note: "Το HAC GPU mining χρησιμοποιεί OpenCL (AMD/Intel) ή CUDA (NVIDIA). Το HACD είναι αποκλειστικά CPU/full-node.",
            help_options_title: "Αναφορά επιλογών (panel + .ini + executables)",
            no_gpu: "Χωρίς GPU",
            label_language: "Γλώσσα:",
            label_currency: "Νόμισμα:",
            pool_pay_title: "ΟΙ ΠΛΗΡΩΜΕΣ ΣΟΥ ΑΠΟ ΤΟ POOL",
            pool_pay_total_paid: "Σύνολο που σου πληρώθηκε",
            pool_pay_owed: "Σου οφείλονται (εκτίμηση)",
            pool_pay_in_flight: "Πληρωμή σε εξέλιξη",
            pool_pay_last: "Τελευταία πληρωμή",
            pool_pay_last_line: "{}, πληρώθηκε πριν από {}",
            pool_pay_last_tx: "Συναλλαγή πληρωμής",
            pool_pay_never: "Καμία πληρωμή ακόμα",
            pool_pay_shares: "Τα shares σου στο παράθυρο του pool",
            pool_pay_nothing_paid: "Δεν έχει πληρωθεί τίποτα ακόμα",
            pool_pay_nothing_owed: "Δεν οφείλεται τίποτα αυτή τη στιγμή",
            pool_pay_not_reported: "Το pool δεν το δημοσιεύει",
            pool_pay_unknown: "Άγνωστο",
            pool_pay_waiting: "Ερώτηση στο pool...",
            pool_pay_unreachable: "Το pool δεν είναι προσβάσιμο, οπότε τα κέρδη σου είναι άγνωστα. Άγνωστο δεν σημαίνει μηδέν: δεν χάθηκε τίποτα, απλώς το panel δεν έχει ακόμα απάντηση.",
            pool_pay_estimate_note: "Αυτό που σου οφείλεται είναι εκτίμηση. Αλλάζει με κάθε share και κάθε block, και οριστικοποιείται μόνο όταν το pool το πληρώσει.",
            pool_pay_amount_note: "Τα ποσά είναι σε σημειογραφία Hacash: 1:248 είναι 1 HAC και 12:247 είναι 1.2 HAC.",
            pool_pay_solo: "Κάνεις solo mining στο δικό σου full node. Δεν υπάρχει λογιστική pool: κάθε block που βρίσκεις πληρώνει ολόκληρο το πορτοφόλι ανταμοιβής σου.",
            pool_pay_node: "Αυτή η διεύθυνση είναι απλό full node, όχι pool πληρωμών. Δεν κρατά αρχείο ανά miner, οπότε οι ανταμοιβές πάνε στο πορτοφόλι εκείνου του node, όχι σε σένα.",
            pool_pay_relay: "Αυτή η διεύθυνση είναι relay (hac-pool). Προωθεί μόνο τη δουλειά και δεν κρατά πορτοφόλι ούτε shares, οπότε δεν πληρώνει ποτέ miners. Οι ανταμοιβές πάνε στο full node από πίσω.",
            pool_pay_no_earnings: "Αυτό το pool απαντά, αλλά δεν δημοσιεύει τι έχει κερδίσει ο κάθε miner. Το panel δεν θα μαντέψει ποσό.",
            pool_pay_unidentified: "Αυτή η διεύθυνση απαντά, αλλά δεν δημοσιεύει ούτε όρους ούτε κέρδη, οπότε το panel δεν μπορεί να σου πει τι πληρώνει. Ρώτα τον διαχειριστή πριν στείλεις πραγματικό hashrate.",
            pool_pay_no_address: "Δεν στέλνεται διεύθυνση πληρωμής σε αυτό το pool, οπότε δεν έχει πού να σε πιστώσει. Βάλε το πορτοφόλι ανταμοιβής στις Ρυθμίσεις και χρησιμοποίησε σύνδεση pool.",
            pool_pay_bad_address: "Το πορτοφόλι ανταμοιβής δεν είναι διεύθυνση Hacash που μπορεί να πληρώσει το pool. Διόρθωσέ το στις Ρυθμίσεις.",
            pool_pay_checked: "Ελέγχθηκε πριν από {}",
            pool_terms_title: "ΟΡΟΙ ΤΟΥ POOL",
            pool_terms_scheme: "Πώς μοιράζει την ανταμοιβή",
            pool_terms_window: "Shares που μετρούν",
            pool_terms_share_factor: "Δυσκολία share",
            pool_terms_fee: "Προμήθεια pool",
            pool_terms_minimum: "Μικρότερη πληρωμή",
            pool_terms_maturity: "Blocks πριν πληρωθεί μια ανταμοιβή",
            pool_terms_interval: "Οι πληρωμές τρέχουν κάθε",
            pool_terms_unavailable: "Αυτό το pool δεν δημοσιεύει τους όρους του. Ρώτα τον διαχειριστή τι πληρώνει και τι κρατά.",
            pool_terms_source: "Διαβάστηκε από το ίδιο το pool, όχι από αυτό το panel.",
            pool_dir_hbit_note: "Το pool που φτιάχνει και υποστηρίζει αυτό το πρόγραμμα. Δημοσιεύει τους όρους του και τα κέρδη κάθε miner, οπότε το panel διαβάζει ζωντανά από το pool τον πραγματικό τρόπο μοιρασιάς, την προμήθεια, τη μικρότερη πληρωμή και όσα σου έχουν πληρωθεί· για τα άλλα pools εδώ δεν μπορεί. Δεν έρχεται διεύθυνση μαζί με το panel και καμία δεν είναι επαληθευμένη: ζήτα το host:port από τον διαχειριστή ή τρέξε το pool μόνος σου.",
            setup_page_title: "Ρύθμιση εξόρυξης",
            setup_page_sub: "Υλικό, σύνδεση, κέρδος και ασφάλεια",
            step_mining_type_title: "Τύπος εξόρυξης",
            step_mining_type_hint: "Διάλεξε GPU ή CPU για εξόρυξη HAC. Το HACD χρησιμοποιεί μόνο CPU.",
            step_hardware_title: "Υλικό και backend",
            step_hardware_hint: "Το υλικό που βρέθηκε και ασφαλής ρύθμιση γι' αυτό.",
            step_profit_title: "Κέρδος και θερμική ασφάλεια",
            step_profit_hint: "Οι ρυθμίσεις κέρδους δεν παρακάμπτουν ποτέ την προστασία θερμοκρασίας.",
            step_connection_title: "Σύνδεση και ανταμοιβές",
            step_connection_hint: "Από πού έρχεται η δουλειά και πού πάνε τα νομίσματα.",
            step_bid_title: "Πολιτική προσφορών διαμαντιών",
            mining_hac_sub: "OpenCL / CUDA GPU",
            mining_hacd_sub: "CPU και full node",
            connect_solo_title: "Με δικό μου full node",
            connect_solo_sub: "Το panel τρέχει full node σε αυτό το PC. Οι ανταμοιβές πάνε κατευθείαν στη διεύθυνσή σου.",
            connect_pool_title: "Χωρίς node, σε pool",
            connect_pool_sub: "Στέλνει τη δουλειά σε pool ή στο node κάποιου άλλου.",
            connect_solo_unavailable: "Μη διαθέσιμο σε αυτό το πακέτο",
            connect_solo_unavailable_hint: "Αυτό το πακέτο δεν περιέχει πρόγραμμα full node. Αντίγραψε το hacash.exe δίπλα στο panel για εξόρυξη με δικό σου node, ή διάλεξε pool και δώσε τη διεύθυνση ενός node που ήδη τρέχεις.",
            connect_hacd_local_title: "Full node σε αυτό το PC",
            connect_hacd_local_sub: "Το panel ξεκινά μαζί το node και τον miner διαμαντιών.",
            connect_hacd_remote_title: "Full node σε άλλο PC",
            connect_hacd_remote_sub: "Στρέψε αυτόν τον miner σε node του δικτύου σου.",
            autotune_title: "Αυτόματο tuning GPU",
            autotune_hint: "Μετρά 16 γύρους X16RS ανά nonce και ελέγχει τα αποτελέσματα της GPU στην CPU.",
            btn_run_autotune: "Εκτέλεση Auto Tune",
            autotune_cuda_unsupported: "Το Auto Tune δεν υποστηρίζει ακόμη το backend CUDA. Μετράει μόνο σχήματα εκτέλεσης OpenCL. Αλλάξτε το Backend σε OpenCL για tuning, ή ορίστε work groups και unit size με το χέρι.",
            label_thermal_wg_cap: "Θερμικό όριο work groups",
            profit_fixed_note: "Το OOM fallback, το δυναμικό CPU assist και η συνεχής λειτουργία είναι ενσωματωμένα και πάντα ενεργά, άρα δεν είναι ρυθμίσεις.",
            label_reachability: "Προσβασιμότητα",
            btn_test_connection: "Δοκιμή σύνδεσης",
            label_pool_directory: "Κατάλογος pool",
        },
        Lang::Tr => Strings {
            window_title: "HAC Miner Panel",
            header_subtitle: "By Mosky",
            tab_settings: "Ayarlar",
            tab_dashboard: "Panel",
            tab_help: "Yardım",
            nav_section_mining: "MADENCİLİK",
            nav_section_control: "KONTROL",
            nav_master_panel: "Ana panel",
            status_worker: "İşçi",
            status_node: "Düğüm",
            status_pool: "Havuz",
            status_recovery: "Otomatik kurtarma",
            status_ready: "Hazır",
            ready_status: "Hazır: CPU/GPU seçin ve Başlat'a basın.",
            saved_prefix: "Kaydedildi:",
            save_error_prefix: "Kayıt hatası:",
            poworker_not_found: "poworker.exe bulunamadı: önce derleyin.\nAranan:",
            mining_active: "Madencilik aktif.",
            start_failed_prefix: "Başlatma başarısız:",
            mining_stopped: "Madencilik durdu.",
            block_found: "Blok bulundu!",
            miner_exited: "Miner kapandı (fullnode çalışıyor mu kontrol edin).",
            sync_title: "Dugum zinciri indiriyor",
            sync_note: "Bittiginde madencilik kendiliginden baslar. Eski yukseklikte bulunan bloklar reddedilir.",
            sync_behind: "blok geride",
            fullnode_starting: "Fullnode başlatılıyor (hacash.exe): 45 sn bekleyin...",
            node_warmup: "Dugum guncel: madencilik isi vermesi bekleniyor...",
            fullnode_not_ready: "Fullnode hazır değil: önce hacash.exe çalıştırın, sonra Başlat:",
            fullnode_exe_not_found: "hacash.exe bulunamadı: miner-panel.exe yanına kopyalayın:",
            worker_error_prefix: "Miner uyarısı:",
            settings_intro: "CPU ve GPU'nuzu seçin: uygulama her şeyi otomatik yapılandırır.",
            label_cpu: "İşlemci (CPU):",
            label_gpu: "Ekran kartı (GPU):",
            label_backend: "Backend:",
            label_mode: "Mod:",
            mode_eco: "Ekonomik (daha az güç)",
            mode_profit: "Kâr dengesi (önerilen)",
            mode_max: "Maksimum hashrate",
            mode_no_power_sensor: "Bu GPU bu makinede güç tüketimini bildirmiyor, bu yüzden üç mod birbirinden ayrılamaz: Ekonomik ve Kâr dengesi tam olarak Maksimum hashrate'in seçtiğini seçer.",
            label_power_cost: "Elektrik maliyeti (/kWh):",
            label_hac_price: "HAC fiyatı USD (isteğe bağlı):",
            mining_hac: "HAC blokları (poworker)",
            mining_hacd: "HACD elmas + teklifler (diaworker)",
            label_bid_password: "Teklif hesap şifresi:",
            label_bid_min: "Min. teklif (HAC):",
            label_bid_max: "Maks. teklif (HAC):",
            label_bid_step: "Teklif adımı (HAC):",
            bid_hint: "Format: mei örn. 1 = 1 HAC. Fullnode [diamondminer] gerekir.",
            hacd_wallet_hint: "1 ile başlayan herkese açık HACD ödül adresini girin. Asla özel anahtar girmeyin.",
            diaworker_not_found: "diaworker.exe bulunamadı: önce derleyin.\nAranan:",
            bid_password_required: "HACD için teklif hesap şifresi girin.",
            bid_password_insecure: "123456 şifresi herkes tarafından bilinir: oradaki parayı herkes alabilir. Farklı bir teklif hesap şifresi girin.",
            connect_solo: "Solo (fullnode)",
            connect_pool: "Pool (RPC)",
            connect_pool_hint: "Miner RPC API host:port (hacashdot CUDA pool değil).",
            label_fullnode: "Fullnode (RPC):",
            label_wallet: "Ödül cüzdanı (HAC adresi):",
            wallet_hint: "1 ile başlayan herkese açık HAC ödül adresini girin. Asla özel anahtar girmeyin.",
            wallet_required: "Ödüller için geçerli bir HAC cüzdan adresi girin.",
            wallet_invalid_prefix: "Geçersiz cüzdan adresi:",
            wallet_restart_hint: "Cüzdanı değiştirdikten sonra fullnode'u (hacash.exe) yeniden başlatın.",
            label_opencl: "OpenCL platform / device:",
            platform: "platform",
            device_hint: "device (genelde 0)",
            btn_save: "Ayarları kaydet",
            btn_start_mining: "Madenciliği başlat",
            btn_stop: "Durdur",
            mining_status: "MADENCİLİK",
            stopped_status: "DURDU",
            paused_unprofitable: "Duraklatıldı: kârlı değil",
            stat_hashrate: "Hashrate",
            stat_hac_day: "HAC / gün",
            stat_power: "Güç (tahmini)",
            stat_power_measured: "Güç (ölçülen)",
            stat_gpu_board_power: "GPU kartı",
            stat_cost_day: "Maliyet / gün",
            stat_efficiency: "Verimlilik",
            stat_block_height: "Blok yüksekliği",
            stat_net_day: "Net / gün",
            stat_gpu_profile: "GPU profili",
            stat_diamond_best: "En iyi elmas",
            stat_diamond_best_hint: "Yalnızca gösterim: zorluk ön filtresinden sonraki örnek",
            stat_cpu_threads: "CPU iş parçacığı",
            dash_details_title: "Yapılandırma ve bağlantı",
            dash_detail_cpu: "CPU ön ayarı",
            dash_detail_gpu: "GPU ön ayarı",
            dash_detail_connect: "RPC / havuz",
            dash_detail_wallet: "Ödül cüzdanı",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "GPU hashrate",
            dash_detail_effective_wg: "Etkin work groups",
            dash_wg_breakdown_full: "eff {} / cfg {} · OOM {} · thermal {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "GPU ayarı",
            dash_detail_power_cost: "Elektrik maliyeti",
            dash_detail_max_temp: "Maks. GPU sıcaklığı",
            dash_detail_last_update: "İstatistik güncellemesi",
            dash_detail_stats_status: "Miner raporu",
            dash_detail_diamond: "Elmas #",
            dash_no_data: "-",
            label_max_temp: "Maks. GPU sıcaklığı:",
            label_pause_unprofitable: "Kârsızsa duraklat",
            benchmark_running: "GPU üzerinde X16RS ölçümü · 16 tur…",
            benchmark_done: "Benchmark tamam: en iyi profil uygulandı.",
            btn_start: "▶ Başlat",
            btn_stop_icon: "■ Durdur",
            help_title: "Yeni başlayanlar için 3 adım:",
            help_step1: "1. Önce fullnode'u (hacash.exe) miner RPC ile çalıştırın.",
            help_step2: "2. Bu uygulamayı açın → Ayarlar → CPU + GPU seçin → Başlat.",
            help_step3: "3. Panelde hashrate, HAC/gün ve elektrik maliyetini görün.",
            help_work_dir_prefix: "Çalışma klasörü:",
            help_miner_prefix: "Miner:",
            help_opencl_tip: "GPU yok mu? list_opencl.exe çalıştırın: NVIDIA/AMD platform_id 0 veya 1 olabilir.",
            help_hac_title: "HAC: blok madenciliği",
            help_hacd_title: "HACD: elmaslar + otomatik teklifler",
            help_hacd_step1: "1. diamond_form = true ile hacash.exe çalıştırın; teklif cüzdanında HAC gerekir.",
            help_hacd_step2: "2. 1 ile başlayan herkese açık HACD ödül adresini girin. Asla özel anahtar girmeyin.",
            help_hacd_step3: "3. Ayarlar → HACD → cüzdan, teklif şifresi, min/max/step (1 = 1 HAC).",
            help_hacd_step4: "4. Kaydet & Başlat: diaworker madencilik; fullnode [diamondminer] ile teklif verir.",
            help_hacd_step5: "5. Cüzdan veya teklif değişikliğinden sonra fullnode'u yeniden başlatın.",
            help_hardware_note: "HAC GPU madenciliği OpenCL (AMD/Intel) veya CUDA (NVIDIA) kullanır. HACD yalnızca CPU/full-node kullanır.",
            help_options_title: "Seçenekler referansı (panel + .ini + exe)",
            no_gpu: "GPU yok",
            label_language: "Dil:",
            label_currency: "Para birimi:",
            pool_pay_title: "HAVUZ ÖDEMELERİN",
            pool_pay_total_paid: "Sana ödenen toplam",
            pool_pay_owed: "Sana borçlu (tahmini)",
            pool_pay_in_flight: "Yolda olan ödeme",
            pool_pay_last: "Son ödeme",
            pool_pay_last_line: "{}, {} önce ödendi",
            pool_pay_last_tx: "Ödeme işlemi",
            pool_pay_never: "Henüz ödeme yok",
            pool_pay_shares: "Havuzun penceresindeki payların",
            pool_pay_nothing_paid: "Henüz hiçbir şey ödenmedi",
            pool_pay_nothing_owed: "Şu anda borç yok",
            pool_pay_not_reported: "Bu havuz bunu bildirmiyor",
            pool_pay_unknown: "Bilinmiyor",
            pool_pay_waiting: "Havuza soruluyor...",
            pool_pay_unreachable: "Havuza ulaşılamıyor, bu yüzden kazancın bilinmiyor. Bilinmiyor sıfır demek değildir: hiçbir şey kaybolmadı, panelin henüz bir yanıtı yok.",
            pool_pay_estimate_note: "Sana borçlu olunan tutar bir tahmindir. Her pay ve her blokla değişir ve ancak havuz ödediğinde kesinleşir.",
            pool_pay_amount_note: "Tutarlar Hacash gösterimindedir: 1:248 = 1 HAC ve 12:247 = 1.2 HAC.",
            pool_pay_solo: "Kendi tam düğümünde solo kazıyorsun. Havuz defteri yok: bulduğun her blok ödül cüzdanına tamamen ödenir.",
            pool_pay_node: "Bu adres ödeme havuzu değil, düz bir tam düğüm. Madenci başına kayıt tutmaz, bu yüzden blok ödülleri sana değil o düğümün kendi ödül cüzdanına gider.",
            pool_pay_relay: "Bu adres bir aktarıcı (hac-pool). İşi iletir, cüzdan ve pay kaydı tutmaz, bu yüzden madencilere asla ödeme yapmaz. Ödüller arkasındaki tam düğüme gider.",
            pool_pay_no_earnings: "Bu havuz yanıt veriyor ama her madencinin ne kazandığını yayınlamıyor. Panel tutar tahmin etmez.",
            pool_pay_unidentified: "Bu adres yanıt veriyor ama ne koşullarını ne de kazançları yayınlıyor, bu yüzden panel ne ödediğini söyleyemez. Gerçek hashrate yöneltmeden önce işletmeciye sor.",
            pool_pay_no_address: "Bu havuza ödeme adresi gönderilmiyor, bu yüzden alacak yazacağı bir yer yok. Ödül cüzdanını Ayarlar bölümünde gir ve havuz bağlantısını kullan.",
            pool_pay_bad_address: "Ödül cüzdanı, havuzun ödeyebileceği bir Hacash adresi değil. Ayarlar bölümünde düzelt.",
            pool_pay_checked: "{} önce kontrol edildi",
            pool_terms_title: "HAVUZ KOŞULLARI",
            pool_terms_scheme: "Ödülü nasıl paylaştırır",
            pool_terms_window: "Sayılan paylar",
            pool_terms_share_factor: "Pay zorluğu",
            pool_terms_fee: "Havuz komisyonu",
            pool_terms_minimum: "En küçük ödeme",
            pool_terms_maturity: "Ödül ödenmeden önceki blok sayısı",
            pool_terms_interval: "Ödemeler her",
            pool_terms_unavailable: "Bu havuz koşullarını yayınlamıyor. İşletmeciye ne ödediğini ve ne kestiğini sor.",
            pool_terms_source: "Bu panelden değil, havuzun kendisinden okundu.",
            pool_dir_hbit_note: "Bu projenin geliştirdiği ve desteklediği havuz. Koşullarını ve her madencinin kazancını yayınlar, bu yüzden panel gerçek dağıtım yöntemini, komisyonu, en küçük ödemeyi ve sana ödenen toplamı doğrudan havuzdan okur; buradaki diğer havuzlar için bunu yapamaz. Panelle birlikte bir adres gelmez ve hiçbiri doğrulanmış değildir: host:port bilgisini işletmeciden iste ya da havuzu kendin çalıştır.",
            setup_page_title: "Madenciliği kur",
            setup_page_sub: "Donanım, bağlantı, kârlılık ve güvenlik",
            step_mining_type_title: "Madencilik türü",
            step_mining_type_hint: "HAC için GPU veya CPU seçin. HACD yalnızca CPU ile çalışır.",
            step_hardware_title: "Donanım ve backend",
            step_hardware_hint: "Algılanan donanım ve ona uygun güvenli ayar.",
            step_profit_title: "Kâr ve sıcaklık güvenliği",
            step_profit_hint: "Kâr ayarları sıcaklık korumasını asla geçersiz kılmaz.",
            step_connection_title: "Bağlantı ve ödüller",
            step_connection_hint: "İşin nereden geldiği ve paranın nereye gittiği.",
            step_bid_title: "Elmas teklif politikası",
            mining_hac_sub: "OpenCL / CUDA GPU",
            mining_hacd_sub: "CPU ve full node",
            connect_solo_title: "Kendi full node'umla",
            connect_solo_sub: "Panel bu bilgisayarda bir full node çalıştırır. Ödüller doğrudan adresinize gider.",
            connect_pool_title: "Node yok, havuza",
            connect_pool_sub: "İşi bir havuza ya da başkasının node'una gönderir.",
            connect_solo_unavailable: "Bu pakette yok",
            connect_solo_unavailable_hint: "Bu pakette full node programı yok. Kendi node'unuzla kazmak için hacash.exe dosyasını panelin yanına kopyalayın ya da havuzu seçip zaten çalıştırdığınız bir node adresini yazın.",
            connect_hacd_local_title: "Bu bilgisayardaki full node",
            connect_hacd_local_sub: "Panel node ile elmas madencisini birlikte başlatır.",
            connect_hacd_remote_title: "Başka bilgisayardaki full node",
            connect_hacd_remote_sub: "Bu madenciyi ağınızdaki bir node'a yönlendirin.",
            autotune_title: "Otomatik GPU ayarı",
            autotune_hint: "Nonce başına 16 X16RS turu ölçer ve GPU sonuçlarını CPU ile doğrular.",
            btn_run_autotune: "Auto Tune çalıştır",
            autotune_cuda_unsupported: "Auto Tune henüz CUDA backend'ini desteklemiyor. Yalnızca OpenCL çalıştırma şekillerini ölçer. Ayarlamak için Backend'i OpenCL yapın veya work groups ve unit size değerlerini elle girin.",
            label_thermal_wg_cap: "Termal work group sınırı",
            profit_fixed_note: "OOM yedeği, dinamik CPU desteği ve sürekli çalışma programı yerleşiktir ve hep açıktır, yani ayar değildir.",
            label_reachability: "Erişilebilirlik",
            btn_test_connection: "Bağlantıyı test et",
            label_pool_directory: "Havuz listesi",
        },
        Lang::Zh => Strings {
            window_title: "HAC 挖矿面板",
            header_subtitle: "By Mosky",
            tab_settings: "设置",
            tab_dashboard: "仪表盘",
            tab_help: "帮助",
            nav_section_mining: "挖矿",
            nav_section_control: "控制",
            nav_master_panel: "主控面板",
            status_worker: "矿工",
            status_node: "节点",
            status_pool: "矿池",
            status_recovery: "自动恢复",
            status_ready: "就绪",
            ready_status: "就绪: 选择 CPU/GPU 后点击开始。",
            saved_prefix: "已保存:",
            save_error_prefix: "保存错误:",
            poworker_not_found: "未找到 poworker.exe: 请先编译。\n搜索路径:",
            mining_active: "挖矿进行中。",
            start_failed_prefix: "启动失败:",
            mining_stopped: "挖矿已停止。",
            block_found: "发现区块！",
            miner_exited: "矿工已退出（请检查全节点是否在运行）。",
            sync_title: "节点正在下载区块链",
            sync_note: "完成后将自动开始挖矿。在旧高度找到的区块会被拒绝。",
            sync_behind: "个区块落后",
            fullnode_starting: "正在启动全节点 (hacash.exe): 请等待最多 45 秒...",
            node_warmup: "节点已同步: 正在等待它提供挖矿任务...",
            fullnode_not_ready: "全节点未就绪: 请先运行 hacash.exe，再按开始:",
            fullnode_exe_not_found: "未找到 hacash.exe: 请放在 miner-panel.exe 旁边:",
            worker_error_prefix: "矿工警告:",
            settings_intro: "选择您的 CPU 和 GPU: 程序将自动完成所有配置。",
            label_cpu: "处理器 (CPU):",
            label_gpu: "显卡 (GPU):",
            label_backend: "后端:",
            label_mode: "模式:",
            mode_eco: "节能（低功耗）",
            mode_profit: "利润平衡（推荐）",
            mode_max: "最大算力",
            mode_no_power_sensor: "本机无法读取该 GPU 的功耗，因此三种模式无法区分：节能和利润平衡的选择与最大算力完全相同。",
            label_power_cost: "电费 (/kWh):",
            label_hac_price: "HAC 价格 USD (可选):",
            mining_hac: "HAC 区块 (poworker)",
            mining_hacd: "HACD 钻石 + 竞价 (diaworker)",
            label_bid_password: "竞价账户密码:",
            label_bid_min: "最低竞价 (HAC):",
            label_bid_max: "最高竞价 (HAC):",
            label_bid_step: "竞价步长 (HAC):",
            bid_hint: "格式: mei 如 1 = 1 HAC。全节点需启用 [diamondminer]。",
            hacd_wallet_hint: "请输入以 1 开头的 HACD 奖励接收地址。切勿输入私钥。",
            diaworker_not_found: "未找到 diaworker.exe: 请先编译。\n搜索路径:",
            bid_password_required: "请输入 HACD 竞价账户密码。",
            bid_password_insecure: "密码 123456 是公开的，任何人都能取走其中的资金。请换一个竞价账户密码。",
            connect_solo: "Solo (全节点)",
            connect_pool: "矿池 (RPC)",
            connect_pool_hint: "支持 miner RPC 的 host:port（非 hacashdot CUDA 矿池）。",
            label_fullnode: "全节点 (RPC):",
            label_wallet: "奖励钱包 (HAC 地址):",
            wallet_hint: "请输入以 1 开头的 HAC 奖励接收地址。切勿输入私钥。",
            wallet_required: "请输入有效的 HAC 钱包地址以接收奖励。",
            wallet_invalid_prefix: "无效的钱包地址:",
            wallet_restart_hint: "更改钱包后请重启全节点 (hacash.exe)。",
            label_opencl: "OpenCL 平台 / 设备:",
            platform: "平台",
            device_hint: "设备（通常为 0）",
            btn_save: "保存设置",
            btn_start_mining: "开始挖矿",
            btn_stop: "停止",
            mining_status: "挖矿中",
            stopped_status: "已停止",
            paused_unprofitable: "已暂停: 无利可图",
            stat_hashrate: "算力",
            stat_hac_day: "HAC / 天",
            stat_power: "功耗（估算）",
            stat_power_measured: "功耗（实测）",
            stat_gpu_board_power: "显卡整卡",
            stat_cost_day: "费用 / 天",
            stat_efficiency: "效率",
            stat_block_height: "区块高度",
            stat_net_day: "净收益 / 天",
            stat_gpu_profile: "GPU 配置",
            stat_diamond_best: "最佳钻石",
            stat_diamond_best_hint: "仅供显示：难度预筛选之后的样本",
            stat_cpu_threads: "CPU 线程",
            dash_details_title: "配置与连接",
            dash_detail_cpu: "CPU 预设",
            dash_detail_gpu: "GPU 预设",
            dash_detail_connect: "RPC / 矿池",
            dash_detail_wallet: "奖励钱包",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "GPU 算力",
            dash_detail_effective_wg: "有效工作组",
            dash_wg_breakdown_full: "实际 {} / 配置 {} · OOM {} · 温控 {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "GPU 调优",
            dash_detail_power_cost: "电费",
            dash_detail_max_temp: "GPU 最高温度",
            dash_detail_last_update: "统计更新",
            dash_detail_stats_status: "矿工报告",
            dash_detail_diamond: "钻石 #",
            dash_no_data: "-",
            label_max_temp: "GPU 最高温度:",
            label_pause_unprofitable: "无利润时暂停",
            benchmark_running: "正在测量 GPU 上的 16 轮 X16RS…",
            benchmark_done: "调优完成: 已应用最佳配置。",
            btn_start: "▶ 开始",
            btn_stop_icon: "■ 停止",
            help_title: "新手三步:",
            help_step1: "1. 先运行全节点 (hacash.exe) 并启用矿工 RPC。",
            help_step2: "2. 打开本程序 → 设置 → 选择 CPU + GPU → 开始。",
            help_step3: "3. 在仪表盘查看算力、HAC/天和电费。",
            help_work_dir_prefix: "工作目录:",
            help_miner_prefix: "矿工:",
            help_opencl_tip: "未检测到 GPU？运行 list_opencl.exe: NVIDIA/AMD 的 platform_id 可能是 0 或 1。",
            help_hac_title: "HAC: 区块挖矿",
            help_hacd_title: "HACD: 钻石 + 自动竞价",
            help_hacd_step1: "1. 运行 hacash.exe 并设置 diamond_form = true；竞价钱包需有 HAC。",
            help_hacd_step2: "2. 请输入以 1 开头的 HACD 奖励接收地址。切勿输入私钥。",
            help_hacd_step3: "3. 设置 → HACD → 钱包、竞价密码、min/max/step（1 = 1 HAC）。",
            help_hacd_step4: "4. 保存并启动: diaworker 挖矿；全节点通过 [diamondminer] 自动竞价。",
            help_hacd_step5: "5. 更改钱包或竞价后请重启全节点。",
            help_hardware_note: "HAC GPU 挖矿使用 OpenCL（AMD/Intel）或 CUDA（NVIDIA）。HACD 仅支持 CPU/全节点挖矿。",
            help_options_title: "选项参考（面板 + .ini + 可执行文件）",
            no_gpu: "无 GPU",
            label_language: "语言:",
            label_currency: "货币:",
            pool_pay_title: "你的矿池收款",
            pool_pay_total_paid: "已支付给你的总额",
            pool_pay_owed: "应付给你（估算）",
            pool_pay_in_flight: "正在支付中",
            pool_pay_last: "上次支付",
            pool_pay_last_line: "{}，{}前支付",
            pool_pay_last_tx: "支付交易",
            pool_pay_never: "还没有支付过",
            pool_pay_shares: "你在矿池窗口内的份额",
            pool_pay_nothing_paid: "还没有支付任何金额",
            pool_pay_nothing_owed: "目前没有欠款",
            pool_pay_not_reported: "该矿池不公布此项",
            pool_pay_unknown: "未知",
            pool_pay_waiting: "正在询问矿池...",
            pool_pay_unreachable: "无法连接矿池，因此你的收益未知。未知不等于零：没有任何损失，只是面板暂时没有得到答复。",
            pool_pay_estimate_note: "应付给你的金额是估算值。它随每个份额和每个区块变化，只有矿池实际支付后才是最终数字。",
            pool_pay_amount_note: "金额使用 Hacash 记法：1:248 表示 1 HAC，12:247 表示 1.2 HAC。",
            pool_pay_solo: "你正在自己的全节点上单独挖矿。没有矿池账本：你找到的每个区块都全额支付到你的奖励钱包。",
            pool_pay_node: "这个地址是普通全节点，不是支付矿池。它不为每个矿工记账，所以区块奖励归该节点自己的奖励钱包，而不是你。",
            pool_pay_relay: "这个地址是中继（hac-pool）。它只转发工作，不保存钱包也不记录份额，因此永远不会支付矿工。奖励归它背后的全节点。",
            pool_pay_no_earnings: "这个矿池有响应，但不公布每个矿工的收益。面板不会猜测金额。",
            pool_pay_unidentified: "这个地址有响应，但既不公布条款也不公布收益，所以面板无法告诉你它支付什么。在投入真实算力前请先询问运营者。",
            pool_pay_no_address: "没有向这个矿池发送支付地址，所以它无处记账。请在设置中填写奖励钱包并使用矿池连接。",
            pool_pay_bad_address: "奖励钱包不是矿池可以支付的 Hacash 地址。请在设置中更正。",
            pool_pay_checked: "{}前检查",
            pool_terms_title: "矿池条款",
            pool_terms_scheme: "奖励如何分配",
            pool_terms_window: "计入的份额",
            pool_terms_share_factor: "份额难度",
            pool_terms_fee: "矿池手续费",
            pool_terms_minimum: "最小支付额",
            pool_terms_maturity: "奖励可支付前需要的区块数",
            pool_terms_interval: "支付运行间隔",
            pool_terms_unavailable: "这个矿池不公布条款。请询问运营者它支付什么、留下什么。",
            pool_terms_source: "读取自矿池本身，而不是本面板。",
            pool_dir_hbit_note: "本项目自己开发并维护的矿池。它公开自己的条件和每位矿工的收益，因此面板可以直接从矿池实时读取真实的分配方式、手续费、最小支付额以及已付给你的总额；对这里的其他矿池则做不到。面板不附带任何地址，也没有任何地址经过验证: 请向运营者索取 host:port，或者自己运行这个矿池。",
            setup_page_title: "设置挖矿",
            setup_page_sub: "硬件、连接、收益与安全",
            step_mining_type_title: "挖矿类型",
            step_mining_type_hint: "HAC 可使用 GPU 或 CPU 挖矿。HACD 仅支持 CPU。",
            step_hardware_title: "硬件与后端",
            step_hardware_hint: "检测到的硬件及其安全调优。",
            step_profit_title: "收益与温度安全",
            step_profit_hint: "收益设置绝不会覆盖温度保护。",
            step_connection_title: "连接与奖励",
            step_connection_hint: "工作从哪里来，币又发到哪里。",
            step_bid_title: "钻石竞价策略",
            mining_hac_sub: "OpenCL / CUDA 显卡",
            mining_hacd_sub: "CPU 加全节点",
            connect_solo_title: "使用我自己的全节点",
            connect_solo_sub: "面板在本机运行全节点，奖励直接进入你的地址。",
            connect_pool_title: "没有节点，连接矿池",
            connect_pool_sub: "把工作发送到矿池或别人的节点。",
            connect_solo_unavailable: "此安装包不支持",
            connect_solo_unavailable_hint: "此安装包不含全节点程序。若要用自己的节点挖矿，请把 hacash.exe 放在面板旁边；或选择矿池，并填写你已经运行的节点地址。",
            connect_hacd_local_title: "本机全节点",
            connect_hacd_local_sub: "面板会同时启动全节点和钻石矿工。",
            connect_hacd_remote_title: "其他电脑上的全节点",
            connect_hacd_remote_sub: "让此矿工连接局域网中的节点。",
            autotune_title: "自动 GPU 调优",
            autotune_hint: "每个 nonce 实测 16 轮 X16RS，由 CPU 验证 GPU 结果。",
            btn_run_autotune: "运行 Auto Tune",
            autotune_cuda_unsupported: "Auto Tune 尚不支持 CUDA 后端，它只测量 OpenCL 的启动形状。请将后端切换为 OpenCL 后再调优，或手动设置 work groups 和 unit size。",
            label_thermal_wg_cap: "温度 work group 上限",
            profit_fixed_note: "OOM 回退、动态 CPU 辅助和全天候运行是内置且始终启用的，不是可调选项。",
            label_reachability: "可达性",
            btn_test_connection: "测试连接",
            label_pool_directory: "矿池目录",
        },
        Lang::Ja => Strings {
            window_title: "HAC マイナーパネル",
            header_subtitle: "By Mosky",
            tab_settings: "設定",
            tab_dashboard: "ダッシュボード",
            tab_help: "ヘルプ",
            nav_section_mining: "マイニング",
            nav_section_control: "コントロール",
            nav_master_panel: "マスターパネル",
            status_worker: "ワーカー",
            status_node: "ノード",
            status_pool: "プール",
            status_recovery: "自動復旧",
            status_ready: "準備完了",
            ready_status: "準備完了: CPU/GPU を選んで開始を押してください。",
            saved_prefix: "保存しました:",
            save_error_prefix: "保存エラー:",
            poworker_not_found: "poworker.exe が見つかりません: 先にビルドしてください。\n検索:",
            mining_active: "マイニング中。",
            start_failed_prefix: "起動に失敗:",
            mining_stopped: "マイニング停止。",
            block_found: "ブロック発見！",
            miner_exited: "マイナーが終了しました（フルノードが動いているか確認してください）。",
            sync_title: "ノードがチェーンをダウンロード中",
            sync_note: "完了すると自動的に採掘を開始します。古い高さで見つけたブロックは拒否されます。",
            sync_behind: "ブロック遅れ",
            fullnode_starting: "フルノード起動中 (hacash.exe): 最大45秒お待ちください...",
            node_warmup: "ノードは同期済み: 採掘作業の提供を待っています...",
            fullnode_not_ready: "フルノード未準備: 先に hacash.exe を実行してから開始:",
            fullnode_exe_not_found: "hacash.exe が見つかりません: miner-panel.exe の横に配置:",
            worker_error_prefix: "マイナー警告:",
            settings_intro: "CPU と GPU を選ぶだけ: 自動ですべて設定します。",
            label_cpu: "プロセッサ (CPU):",
            label_gpu: "グラフィックカード (GPU):",
            label_backend: "バックエンド:",
            label_mode: "モード:",
            mode_eco: "エコ（低消費電力）",
            mode_profit: "利益バランス（推奨）",
            mode_max: "最大ハッシュレート",
            mode_no_power_sensor: "このマシンではこの GPU の消費電力を読み取れないため、3 つのモードは区別できません。エコと利益バランスは最大ハッシュレートとまったく同じ設定を選びます。",
            label_power_cost: "電気代 (/kWh):",
            label_hac_price: "HAC 価格 USD (任意):",
            mining_hac: "HAC ブロック (poworker)",
            mining_hacd: "HACD ダイヤ + 入札 (diaworker)",
            label_bid_password: "入札アカウントパスワード:",
            label_bid_min: "最小入札 (HAC):",
            label_bid_max: "最大入札 (HAC):",
            label_bid_step: "入札ステップ (HAC):",
            bid_hint: "形式: mei 例 1 = 1 HAC。フルノードに [diamondminer] が必要。",
            hacd_wallet_hint: "1 で始まる HACD 報酬用の公開アドレスを入力してください。秘密鍵は絶対に入力しないでください。",
            diaworker_not_found: "diaworker.exe が見つかりません: 先にビルド。\n検索:",
            bid_password_required: "HACD 用の入札パスワードを入力してください。",
            bid_password_insecure: "パスワード 123456 は公開されており、誰でもその資金を持ち出せます。別の入札パスワードを設定してください。",
            connect_solo: "Solo (フルノード)",
            connect_pool: "プール (RPC)",
            connect_pool_hint: "miner RPC API の host:port（hacashdot CUDA プール不可）。",
            label_fullnode: "フルノード (RPC):",
            label_wallet: "報酬ウォレット (HAC アドレス):",
            wallet_hint: "1 で始まる HAC 報酬用の公開アドレスを入力してください。秘密鍵は絶対に入力しないでください。",
            wallet_required: "報酬受取用の有効な HAC ウォレットアドレスを入力してください。",
            wallet_invalid_prefix: "無効なウォレットアドレス:",
            wallet_restart_hint: "ウォレット変更後はフルノード (hacash.exe) を再起動してください。",
            label_opencl: "OpenCL プラットフォーム / デバイス:",
            platform: "プラットフォーム",
            device_hint: "デバイス（通常 0）",
            btn_save: "設定を保存",
            btn_start_mining: "マイニング開始",
            btn_stop: "停止",
            mining_status: "マイニング中",
            stopped_status: "停止中",
            paused_unprofitable: "一時停止: 採算が合いません",
            stat_hashrate: "ハッシュレート",
            stat_hac_day: "HAC / 日",
            stat_power: "消費電力（推定）",
            stat_power_measured: "消費電力（実測）",
            stat_gpu_board_power: "GPUボード",
            stat_cost_day: "コスト / 日",
            stat_efficiency: "効率",
            stat_block_height: "ブロック高",
            stat_net_day: "純利益 / 日",
            stat_gpu_profile: "GPU プロファイル",
            stat_diamond_best: "最高ダイヤ",
            stat_diamond_best_hint: "表示のみ: 難易度の事前フィルター後のサンプル",
            stat_cpu_threads: "CPU スレッド",
            dash_details_title: "設定と接続",
            dash_detail_cpu: "CPU プリセット",
            dash_detail_gpu: "GPU プリセット",
            dash_detail_connect: "RPC / プール",
            dash_detail_wallet: "報酬ウォレット",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "GPU ハッシュレート",
            dash_detail_effective_wg: "実効ワークグループ",
            dash_wg_breakdown_full: "実効 {} / 設定 {} · OOM {} · 温度 {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "GPU チューニング",
            dash_detail_power_cost: "電力コスト",
            dash_detail_max_temp: "GPU 最高温度",
            dash_detail_last_update: "統計更新",
            dash_detail_stats_status: "マイナー報告",
            dash_detail_diamond: "ダイヤ #",
            dash_no_data: "-",
            label_max_temp: "GPU 最高温度:",
            label_pause_unprofitable: "非採算時は一時停止",
            benchmark_running: "GPU で X16RS を 16 ラウンド計測中…",
            benchmark_done: "調整完了: 最適プロファイルを適用。",
            btn_start: "▶ 開始",
            btn_stop_icon: "■ 停止",
            help_title: "初心者向け 3 ステップ:",
            help_step1: "1. まずフルノード (hacash.exe) をマイナー RPC 有効で起動。",
            help_step2: "2. このアプリを開く → 設定 → CPU + GPU を選択 → 開始。",
            help_step3: "3. ダッシュボードでハッシュレート、HAC/日、電気代を確認。",
            help_work_dir_prefix: "作業フォルダ:",
            help_miner_prefix: "マイナー:",
            help_opencl_tip: "GPU 未検出？list_opencl.exe を実行: NVIDIA/AMD の platform_id は 0 または 1。",
            help_hac_title: "HAC: ブロックマイニング",
            help_hacd_title: "HACD: ダイヤ + 自動入札",
            help_hacd_step1: "1. diamond_form = true で hacash.exe を実行。入札ウォレットに HAC が必要。",
            help_hacd_step2: "2. 1 で始まる HACD 報酬用の公開アドレスを入力してください。秘密鍵は絶対に入力しないでください。",
            help_hacd_step3: "3. 設定 → HACD → ウォレット、入札パスワード、min/max/step（1 = 1 HAC）。",
            help_hacd_step4: "4. 保存して開始: diaworker がマイニング、fullnode が [diamondminer] で入札。",
            help_hacd_step5: "5. ウォレットまたは入札変更後は fullnode を再起動。",
            help_hardware_note: "HAC の GPU マイニングは OpenCL（AMD/Intel）または CUDA（NVIDIA）を使用します。HACD は CPU/フルノード専用です。",
            help_options_title: "オプション一覧（パネル + .ini + 実行ファイル）",
            no_gpu: "GPU なし",
            label_language: "言語:",
            label_currency: "通貨:",
            pool_pay_title: "プールからの支払い",
            pool_pay_total_paid: "あなたへの支払い合計",
            pool_pay_owed: "未払い額（見積もり）",
            pool_pay_in_flight: "送金処理中",
            pool_pay_last: "前回の支払い",
            pool_pay_last_line: "{}、{}前に支払い",
            pool_pay_last_tx: "支払いトランザクション",
            pool_pay_never: "まだ支払いはありません",
            pool_pay_shares: "プールの集計範囲内のあなたのシェア",
            pool_pay_nothing_paid: "まだ何も支払われていません",
            pool_pay_nothing_owed: "現在の未払いはありません",
            pool_pay_not_reported: "このプールは公開していません",
            pool_pay_unknown: "不明",
            pool_pay_waiting: "プールに問い合わせ中...",
            pool_pay_unreachable: "プールに接続できないため、収益は不明です。不明はゼロではありません。失われたものはなく、パネルがまだ回答を得ていないだけです。",
            pool_pay_estimate_note: "未払い額は見積もりです。シェアやブロックごとに変動し、プールが実際に支払った時点で確定します。",
            pool_pay_amount_note: "金額は Hacash 表記です。1:248 は 1 HAC、12:247 は 1.2 HAC です。",
            pool_pay_solo: "自分のフルノードでソロマイニング中です。プールの台帳はありません。見つけたブロックは全額あなたの報酬ウォレットに支払われます。",
            pool_pay_node: "このアドレスは支払いプールではなく、通常のフルノードです。マイナーごとの記録を持たないため、ブロック報酬はあなたではなくそのノードの報酬ウォレットに入ります。",
            pool_pay_relay: "このアドレスは中継（hac-pool）です。作業を中継するだけでウォレットもシェア記録も持たず、マイナーに支払うことはありません。報酬は背後のフルノードに入ります。",
            pool_pay_no_earnings: "このプールは応答しますが、マイナーごとの収益を公開していません。パネルは金額を推測しません。",
            pool_pay_unidentified: "このアドレスは応答しますが、条件も収益も公開していないため、何を支払うのかパネルには分かりません。実際のハッシュレートを向ける前に運営者に確認してください。",
            pool_pay_no_address: "このプールに支払いアドレスが送られていないため、記帳する先がありません。設定で報酬ウォレットを入力し、プール接続を使ってください。",
            pool_pay_bad_address: "報酬ウォレットはプールが支払える Hacash アドレスではありません。設定で修正してください。",
            pool_pay_checked: "{}前に確認",
            pool_terms_title: "プールの条件",
            pool_terms_scheme: "報酬の分配方法",
            pool_terms_window: "集計されるシェア",
            pool_terms_share_factor: "シェアの難易度",
            pool_terms_fee: "プール手数料",
            pool_terms_minimum: "最小支払い額",
            pool_terms_maturity: "報酬が支払えるまでのブロック数",
            pool_terms_interval: "支払いの実行間隔",
            pool_terms_unavailable: "このプールは条件を公開していません。何を支払い何を差し引くのか運営者に確認してください。",
            pool_terms_source: "このパネルではなく、プール自身から読み取っています。",
            pool_dir_hbit_note: "このプロジェクトが開発し、運用を支えているプールです。条件とマイナーごとの収益を公開しているため、パネルは実際の分配方式、手数料、最小支払い額、そしてあなたへの支払い合計をプールから直接読み取れます。ここにある他のプールではそれができません。アドレスはパネルに同梱されておらず、検証済みのものもありません。運営者に host:port を聞くか、自分でプールを動かしてください。",
            setup_page_title: "マイニング設定",
            setup_page_sub: "ハードウェア、接続、収益、安全",
            step_mining_type_title: "マイニング種別",
            step_mining_type_hint: "HAC は GPU または CPU、HACD は CPU のみで採掘できます。",
            step_hardware_title: "ハードウェアとバックエンド",
            step_hardware_hint: "検出したハードウェアと、それに合う安全な設定。",
            step_profit_title: "収益と温度保護",
            step_profit_hint: "収益設定が温度保護を上書きすることはありません。",
            step_connection_title: "接続と報酬",
            step_connection_hint: "仕事の出どころと、コインの宛先。",
            step_bid_title: "ダイヤ入札ポリシー",
            mining_hac_sub: "OpenCL / CUDA GPU",
            mining_hacd_sub: "CPU とフルノード",
            connect_solo_title: "自分のフルノードで",
            connect_solo_sub: "パネルがこの PC でフルノードを動かし、報酬は直接あなたのアドレスへ。",
            connect_pool_title: "ノードなし、プールへ",
            connect_pool_sub: "仕事をプールか他人のノードへ送ります。",
            connect_solo_unavailable: "このパッケージでは使えません",
            connect_solo_unavailable_hint: "このパッケージにフルノードのプログラムは入っていません。自分のノードで採掘するには hacash.exe をパネルの隣に置くか、プールを選んですでに動かしているノードのアドレスを入れてください。",
            connect_hacd_local_title: "この PC のフルノード",
            connect_hacd_local_sub: "パネルがノードとダイヤ採掘を一緒に起動します。",
            connect_hacd_remote_title: "別の PC のフルノード",
            connect_hacd_remote_sub: "このマイナーをネットワーク上のノードに向けます。",
            autotune_title: "GPU 自動チューニング",
            autotune_hint: "各 nonce で X16RS を 16 ラウンド計測し、CPU で GPU の結果を検証します。",
            btn_run_autotune: "Auto Tune を実行",
            autotune_cuda_unsupported: "Auto Tune はまだ CUDA バックエンドに対応していません。測定できるのは OpenCL の起動形状だけです。調整するにはバックエンドを OpenCL に切り替えるか、work groups と unit size を手動で設定してください。",
            label_thermal_wg_cap: "温度による work group 上限",
            profit_fixed_note: "OOM フォールバック、動的 CPU アシスト、常時稼働は組み込みで常に有効なので、設定項目ではありません。",
            label_reachability: "到達性",
            btn_test_connection: "接続テスト",
            label_pool_directory: "プール一覧",
        },
        Lang::Es => Strings {
            window_title: "Panel HAC Miner",
            header_subtitle: "By Mosky",
            tab_settings: "Ajustes",
            tab_dashboard: "Panel",
            tab_help: "Ayuda",
            nav_section_mining: "MINERÍA",
            nav_section_control: "CONTROL",
            nav_master_panel: "Panel maestro",
            status_worker: "Trabajador",
            status_node: "Nodo",
            status_pool: "Pool",
            status_recovery: "Recuperación automática",
            status_ready: "Listo",
            ready_status: "Listo: elige CPU/GPU y pulsa Iniciar.",
            saved_prefix: "Guardado:",
            save_error_prefix: "Error al guardar:",
            poworker_not_found: "No se encontró poworker.exe: compila primero.\nBuscado:",
            mining_active: "Minería activa.",
            start_failed_prefix: "Error al iniciar:",
            mining_stopped: "Minería detenida.",
            block_found: "¡Bloque encontrado!",
            miner_exited: "El minero terminó (comprueba que el fullnode esté en ejecución).",
            sync_title: "El nodo esta descargando la cadena",
            sync_note: "La mineria empieza sola cuando termine. Los bloques hallados en una altura antigua se rechazan.",
            sync_behind: "bloques por detras",
            fullnode_starting: "Iniciando fullnode (hacash.exe): espere hasta 45 s...",
            node_warmup: "Nodo al dia: esperando a que sirva trabajo de mineria...",
            fullnode_not_ready: "Fullnode no listo: ejecute hacash.exe primero, luego Iniciar:",
            fullnode_exe_not_found: "hacash.exe no encontrado: colóquelo junto a miner-panel.exe:",
            worker_error_prefix: "Aviso del minero:",
            settings_intro: "Elige tu CPU y GPU: la app configura todo automáticamente.",
            label_cpu: "Procesador (CPU):",
            label_gpu: "Tarjeta gráfica (GPU):",
            label_backend: "Backend:",
            label_mode: "Modo:",
            mode_eco: "Eco (menos consumo)",
            mode_profit: "Equilibrio de beneficio (recomendado)",
            mode_max: "Hashrate máximo",
            mode_no_power_sensor: "Esta GPU no informa su consumo en este equipo, así que los tres modos no se distinguen: Eco y Equilibrio de beneficio eligen exactamente lo mismo que Hashrate máximo.",
            label_power_cost: "Coste electricidad (/kWh):",
            label_hac_price: "Precio HAC USD (opcional):",
            mining_hac: "Bloques HAC (poworker)",
            mining_hacd: "Diamantes HACD + pujas (diaworker)",
            label_bid_password: "Contraseña cuenta de puja:",
            label_bid_min: "Puja mín. (HAC):",
            label_bid_max: "Puja máx. (HAC):",
            label_bid_step: "Paso de puja (HAC):",
            bid_hint: "Formato: mei ej. 1 = 1 HAC. Fullnode con [diamondminer].",
            hacd_wallet_hint: "Usa tu dirección pública de recompensas HACD que empieza por 1. Nunca introduzcas una clave privada.",
            diaworker_not_found: "No se encontró diaworker.exe: compila primero.\nBuscado:",
            bid_password_required: "Introduce la contraseña de puja para HACD.",
            bid_password_insecure: "La contraseña 123456 es pública: cualquiera puede llevarse esos fondos. Elige otra contraseña de puja.",
            connect_solo: "Solo (fullnode)",
            connect_pool: "Pool (RPC)",
            connect_pool_hint: "host:port con API miner RPC (no pools CUDA como hacashdot).",
            label_fullnode: "Fullnode (RPC):",
            label_wallet: "Monedero de recompensas (dirección HAC):",
            wallet_hint: "Usa tu dirección pública de recompensas HAC que empieza por 1. Nunca introduzcas una clave privada.",
            wallet_required: "Introduce una dirección HAC válida para las recompensas.",
            wallet_invalid_prefix: "Dirección de monedero no válida:",
            wallet_restart_hint: "Reinicia el fullnode (hacash.exe) tras cambiar el monedero.",
            label_opencl: "OpenCL platform / device:",
            platform: "platform",
            device_hint: "device (normalmente 0)",
            btn_save: "Guardar ajustes",
            btn_start_mining: "Iniciar minería",
            btn_stop: "Detener",
            mining_status: "MINANDO",
            stopped_status: "DETENIDO",
            paused_unprofitable: "Pausado: no rentable",
            stat_hashrate: "Hashrate",
            stat_hac_day: "HAC / día",
            stat_power: "Consumo (estimado)",
            stat_power_measured: "Consumo (medido)",
            stat_gpu_board_power: "Placa GPU",
            stat_cost_day: "Coste / día",
            stat_efficiency: "Eficiencia",
            stat_block_height: "Altura de bloque",
            stat_net_day: "Neto / día",
            stat_gpu_profile: "Perfil GPU",
            stat_diamond_best: "Mejor diamante",
            stat_diamond_best_hint: "Solo visual: muestra posterior al prefiltro de dificultad",
            stat_cpu_threads: "Hilos CPU",
            dash_details_title: "Configuración y conexión",
            dash_detail_cpu: "Preset CPU",
            dash_detail_gpu: "Preset GPU",
            dash_detail_connect: "RPC / pool",
            dash_detail_wallet: "Wallet de recompensas",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "Hashrate GPU",
            dash_detail_effective_wg: "Grupos de trabajo efectivos",
            dash_wg_breakdown_full: "eff {} / cfg {} · OOM {} · térmico {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "Ajuste GPU",
            dash_detail_power_cost: "Coste eléctrico",
            dash_detail_max_temp: "Temp. máx. GPU",
            dash_detail_last_update: "Stats actualizados",
            dash_detail_stats_status: "Informe del miner",
            dash_detail_diamond: "Diamante #",
            dash_no_data: "-",
            label_max_temp: "Temp. máx. GPU:",
            label_pause_unprofitable: "Pausar si no es rentable",
            benchmark_running: "Midiendo X16RS en la GPU · 16 rondas…",
            benchmark_done: "Listo: mejor perfil aplicado.",
            btn_start: "▶ Iniciar",
            btn_stop_icon: "■ Detener",
            help_title: "3 pasos para principiantes:",
            help_step1: "1. Ejecuta el fullnode (hacash.exe) con RPC de miner activo.",
            help_step2: "2. Abre esta app → Ajustes → elige CPU + GPU → Iniciar.",
            help_step3: "3. Mira el Panel para hashrate, HAC/día y coste eléctrico.",
            help_work_dir_prefix: "Carpeta de trabajo:",
            help_miner_prefix: "Minero:",
            help_opencl_tip: "¿Sin GPU? Ejecuta list_opencl.exe: platform_id NVIDIA/AMD puede ser 0 o 1.",
            help_hac_title: "HAC: minería de bloques",
            help_hacd_title: "HACD: diamantes + pujas automáticas",
            help_hacd_step1: "1. Ejecuta hacash.exe con diamond_form = true; la wallet de puja necesita HAC.",
            help_hacd_step2: "2. Usa tu dirección pública de recompensas HACD que empieza por 1. Nunca introduzcas una clave privada.",
            help_hacd_step3: "3. Ajustes → HACD → wallet, contraseña puja, min/max/step (1 = 1 HAC).",
            help_hacd_step4: "4. Guardar e Iniciar: diaworker mina; fullnode puja vía [diamondminer].",
            help_hacd_step5: "5. Reinicia el fullnode tras cambiar wallet o pujas.",
            help_hardware_note: "La minería GPU de HAC usa OpenCL (AMD/Intel) o CUDA (NVIDIA). HACD es solo CPU/full-node.",
            help_options_title: "Referencia de opciones (panel + .ini + ejecutables)",
            no_gpu: "Sin GPU",
            label_language: "Idioma:",
            label_currency: "Moneda:",
            pool_pay_title: "TUS PAGOS DEL POOL",
            pool_pay_total_paid: "Total pagado a ti",
            pool_pay_owed: "Se te debe (estimación)",
            pool_pay_in_flight: "Pago en camino",
            pool_pay_last: "Último pago",
            pool_pay_last_line: "{}, pagado hace {}",
            pool_pay_last_tx: "Transacción del pago",
            pool_pay_never: "Todavía no hay ningún pago",
            pool_pay_shares: "Tus shares en la ventana del pool",
            pool_pay_nothing_paid: "Todavía no se ha pagado nada",
            pool_pay_nothing_owed: "Ahora mismo no se debe nada",
            pool_pay_not_reported: "Este pool no lo publica",
            pool_pay_unknown: "Desconocido",
            pool_pay_waiting: "Preguntando al pool...",
            pool_pay_unreachable: "No se puede contactar con el pool, así que tus ganancias son desconocidas. Desconocido no es cero: no se ha perdido nada, el panel simplemente todavía no tiene respuesta.",
            pool_pay_estimate_note: "Lo que se te debe es una estimación. Cambia con cada share y cada bloque, y solo es definitivo cuando el pool lo paga.",
            pool_pay_amount_note: "Los importes usan la notación Hacash: 1:248 es 1 HAC y 12:247 es 1.2 HAC.",
            pool_pay_solo: "Estás minando en solitario en tu propio nodo completo. No hay libro de cuentas de pool: cada bloque que encuentres paga íntegro a tu cartera de recompensas.",
            pool_pay_node: "Esta dirección es un nodo completo normal, no un pool de pagos. No lleva registro por minero, así que las recompensas van a la cartera de ese nodo, no a la tuya.",
            pool_pay_relay: "Esta dirección es un relé (hac-pool). Solo reenvía trabajo y no guarda cartera ni registro de shares, así que nunca paga a los mineros. Las recompensas van al nodo completo que tiene detrás.",
            pool_pay_no_earnings: "Este pool responde, pero no publica lo que ha ganado cada minero. El panel no va a adivinar un importe.",
            pool_pay_unidentified: "Esta dirección responde, pero no publica ni condiciones ni ganancias, así que el panel no puede decirte qué paga. Pregunta al operador antes de dirigir hashrate real.",
            pool_pay_no_address: "No se envía ninguna dirección de pago a este pool, así que no tiene dónde abonarte. Pon tu cartera de recompensas en Ajustes y usa la conexión de pool.",
            pool_pay_bad_address: "La cartera de recompensas no es una dirección Hacash que el pool pueda pagar. Corrígela en Ajustes.",
            pool_pay_checked: "Comprobado hace {}",
            pool_terms_title: "CONDICIONES DEL POOL",
            pool_terms_scheme: "Cómo reparte la recompensa",
            pool_terms_window: "Shares que cuentan",
            pool_terms_share_factor: "Dificultad del share",
            pool_terms_fee: "Comisión del pool",
            pool_terms_minimum: "Pago más pequeño",
            pool_terms_maturity: "Bloques antes de poder pagar una recompensa",
            pool_terms_interval: "Los pagos se ejecutan cada",
            pool_terms_unavailable: "Este pool no publica sus condiciones. Pregunta al operador qué paga y qué se queda.",
            pool_terms_source: "Leído del propio pool, no de este panel.",
            pool_dir_hbit_note: "El pool que este proyecto construye y mantiene. Publica sus condiciones y las ganancias de cada minero, así que el panel lee en directo del pool el reparto real, la comisión, el pago más pequeño y el total que se te ha pagado; con los demás pools de esta lista no puede. El panel no trae ninguna dirección y ninguna está verificada: pide el host:port al operador o levanta tú el pool.",
            setup_page_title: "Configurar la minería",
            setup_page_sub: "Hardware, conexión, rentabilidad y seguridad",
            step_mining_type_title: "Tipo de minería",
            step_mining_type_hint: "Mina HAC con GPU o CPU. HACD solo usa CPU.",
            step_hardware_title: "Hardware y backend",
            step_hardware_hint: "Hardware detectado y ajuste seguro para él.",
            step_profit_title: "Rentabilidad y seguridad térmica",
            step_profit_hint: "Los ajustes de rentabilidad nunca anulan la protección de temperatura.",
            step_connection_title: "Conexión y recompensas",
            step_connection_hint: "De dónde viene el trabajo y a dónde van las monedas.",
            step_bid_title: "Política de pujas de diamantes",
            mining_hac_sub: "GPU OpenCL / CUDA",
            mining_hacd_sub: "CPU y nodo completo",
            connect_solo_title: "Con mi propio nodo completo",
            connect_solo_sub: "El panel ejecuta un nodo completo en este PC. Las recompensas van directas a tu dirección.",
            connect_pool_title: "Sin nodo, a un pool",
            connect_pool_sub: "Envía el trabajo a un pool o al nodo de otra persona.",
            connect_solo_unavailable: "No disponible en este paquete",
            connect_solo_unavailable_hint: "Este paquete no incluye el programa del nodo completo. Copia hacash.exe junto al panel para minar con tu propio nodo, o elige un pool e indica la dirección de un nodo que ya tengas en marcha.",
            connect_hacd_local_title: "Nodo completo en este PC",
            connect_hacd_local_sub: "El panel arranca juntos el nodo y el minero de diamantes.",
            connect_hacd_remote_title: "Nodo completo en otro PC",
            connect_hacd_remote_sub: "Apunta este minero a un nodo de tu red.",
            autotune_title: "Ajuste automático de GPU",
            autotune_hint: "Mide 16 rondas de X16RS por nonce y verifica los resultados de la GPU con la CPU.",
            btn_run_autotune: "Ejecutar Auto Tune",
            autotune_cuda_unsupported: "Auto Tune todavía no admite el backend CUDA. Solo mide formas de lanzamiento OpenCL. Cambia el Backend a OpenCL para ajustar, o define work groups y unit size a mano.",
            label_thermal_wg_cap: "Límite térmico de work groups",
            profit_fixed_note: "El respaldo por OOM, la ayuda dinámica de CPU y el horario continuo están integrados y siempre activos, así que no son ajustes.",
            label_reachability: "Accesibilidad",
            btn_test_connection: "Probar conexión",
            label_pool_directory: "Directorio de pools",
        },
        Lang::Fr => Strings {
            window_title: "Panneau HAC Miner",
            header_subtitle: "By Mosky",
            tab_settings: "Réglages",
            tab_dashboard: "Tableau de bord",
            tab_help: "Aide",
            nav_section_mining: "MINAGE",
            nav_section_control: "CONTRÔLE",
            nav_master_panel: "Panneau principal",
            status_worker: "Worker",
            status_node: "Nœud",
            status_pool: "Pool",
            status_recovery: "Reprise automatique",
            status_ready: "Prêt",
            ready_status: "Prêt: choisissez CPU/GPU et appuyez sur Démarrer.",
            saved_prefix: "Enregistré :",
            save_error_prefix: "Erreur d'enregistrement :",
            poworker_not_found: "poworker.exe introuvable: compilez d'abord.\nRecherché :",
            mining_active: "Minage actif.",
            start_failed_prefix: "Échec du démarrage :",
            mining_stopped: "Minage arrêté.",
            block_found: "Bloc trouvé !",
            miner_exited: "Le mineur s'est arrêté (vérifiez que le fullnode tourne).",
            sync_title: "Le noeud telecharge la chaine",
            sync_note: "Le minage demarre seul une fois termine. Les blocs trouves a une ancienne hauteur sont rejetes.",
            sync_behind: "blocs de retard",
            fullnode_starting: "Démarrage du fullnode (hacash.exe): attendez jusqu'à 45 s...",
            node_warmup: "Noeud a jour: en attente du travail de minage...",
            fullnode_not_ready: "Fullnode pas prêt: lancez hacash.exe d'abord, puis Démarrer:",
            fullnode_exe_not_found: "hacash.exe introuvable: placez-le à côté de miner-panel.exe:",
            worker_error_prefix: "Avertissement mineur:",
            settings_intro: "Choisissez votre CPU et GPU: l'app configure tout automatiquement.",
            label_cpu: "Processeur (CPU) :",
            label_gpu: "Carte graphique (GPU) :",
            label_backend: "Backend :",
            label_mode: "Mode :",
            mode_eco: "Éco (moins de consommation)",
            mode_profit: "Équilibre profit (recommandé)",
            mode_max: "Hashrate maximum",
            mode_no_power_sensor: "Ce GPU n'indique pas sa consommation sur cette machine, donc les trois modes ne se distinguent pas : Éco et Équilibre profit choisissent exactement ce que choisit Hashrate maximum.",
            label_power_cost: "Coût électricité (/kWh) :",
            label_hac_price: "Prix HAC USD (optionnel) :",
            mining_hac: "Blocs HAC (poworker)",
            mining_hacd: "Diamants HACD + enchères (diaworker)",
            label_bid_password: "Mot de passe compte enchère :",
            label_bid_min: "Enchère min. (HAC) :",
            label_bid_max: "Enchère max. (HAC) :",
            label_bid_step: "Pas d'enchère (HAC) :",
            bid_hint: "Format : mei ex. 1 = 1 HAC. Fullnode avec [diamondminer].",
            hacd_wallet_hint: "Utilisez votre adresse publique de récompenses HACD commençant par 1. Ne saisissez jamais de clé privée.",
            diaworker_not_found: "diaworker.exe introuvable: compilez d'abord.\nRecherché :",
            bid_password_required: "Entrez le mot de passe d'enchère pour HACD.",
            bid_password_insecure: "Le mot de passe 123456 est public : n'importe qui peut prendre ces fonds. Choisissez un autre mot de passe d'enchère.",
            connect_solo: "Solo (fullnode)",
            connect_pool: "Pool (RPC)",
            connect_pool_hint: "host:port avec API miner RPC (pas les pools CUDA hacashdot).",
            label_fullnode: "Fullnode (RPC) :",
            label_wallet: "Portefeuille de récompenses (adresse HAC) :",
            wallet_hint: "Utilisez votre adresse publique de récompenses HAC commençant par 1. Ne saisissez jamais de clé privée.",
            wallet_required: "Entrez une adresse HAC valide pour les récompenses.",
            wallet_invalid_prefix: "Adresse de portefeuille invalide :",
            wallet_restart_hint: "Redémarrez le fullnode (hacash.exe) après avoir changé le portefeuille.",
            label_opencl: "OpenCL platform / device :",
            platform: "platform",
            device_hint: "device (souvent 0)",
            btn_save: "Enregistrer les réglages",
            btn_start_mining: "Démarrer le minage",
            btn_stop: "Arrêter",
            mining_status: "MINAGE",
            stopped_status: "ARRÊTÉ",
            paused_unprofitable: "Pause: non rentable",
            stat_hashrate: "Hashrate",
            stat_hac_day: "HAC / jour",
            stat_power: "Puissance (estimation)",
            stat_power_measured: "Puissance (mesurée)",
            stat_gpu_board_power: "Carte GPU",
            stat_cost_day: "Coût / jour",
            stat_efficiency: "Efficacité",
            stat_block_height: "Hauteur de bloc",
            stat_net_day: "Net / jour",
            stat_gpu_profile: "Profil GPU",
            stat_diamond_best: "Meilleur diamant",
            stat_diamond_best_hint: "Affichage seul : échantillon après le préfiltre de difficulté",
            stat_cpu_threads: "Threads CPU",
            dash_details_title: "Configuration et connexion",
            dash_detail_cpu: "Preset CPU",
            dash_detail_gpu: "Preset GPU",
            dash_detail_connect: "RPC / pool",
            dash_detail_wallet: "Wallet de récompense",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "Hashrate GPU",
            dash_detail_effective_wg: "Groupes de travail effectifs",
            dash_wg_breakdown_full: "eff {} / cfg {} · OOM {} · thermique {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "Réglage GPU",
            dash_detail_power_cost: "Coût électricité",
            dash_detail_max_temp: "Temp. max GPU",
            dash_detail_last_update: "Stats mises à jour",
            dash_detail_stats_status: "Rapport miner",
            dash_detail_diamond: "Diamant #",
            dash_no_data: "-",
            label_max_temp: "Temp. max GPU :",
            label_pause_unprofitable: "Pause si non rentable",
            benchmark_running: "Mesure de X16RS sur le GPU · 16 tours…",
            benchmark_done: "Terminé: meilleur profil appliqué.",
            btn_start: "▶ Démarrer",
            btn_stop_icon: "■ Arrêter",
            help_title: "3 étapes pour débutants :",
            help_step1: "1. Lancez le fullnode (hacash.exe) avec le RPC mineur activé.",
            help_step2: "2. Ouvrez cette app → Réglages → choisissez CPU + GPU → Démarrer.",
            help_step3: "3. Consultez le tableau de bord pour hashrate, HAC/jour et coût électrique.",
            help_work_dir_prefix: "Dossier de travail :",
            help_miner_prefix: "Mineur :",
            help_opencl_tip: "Pas de GPU ? Lancez list_opencl.exe: platform_id NVIDIA/AMD peut être 0 ou 1.",
            help_hac_title: "HAC: minage de blocs",
            help_hacd_title: "HACD: diamants + enchères auto",
            help_hacd_step1: "1. Lancez hacash.exe avec diamond_form = true ; le portefeuille d'enchère doit avoir des HAC.",
            help_hacd_step2: "2. Utilisez votre adresse publique de récompenses HACD commençant par 1. Ne saisissez jamais de clé privée.",
            help_hacd_step3: "3. Réglages → HACD → wallet, mot de passe enchère, min/max/step (1 = 1 HAC).",
            help_hacd_step4: "4. Enregistrer & Démarrer: diaworker mine ; fullnode enchérit via [diamondminer].",
            help_hacd_step5: "5. Redémarrez le fullnode après changement de wallet ou enchères.",
            help_hardware_note: "Le minage GPU HAC utilise OpenCL (AMD/Intel) ou CUDA (NVIDIA). HACD est uniquement CPU/full-node.",
            help_options_title: "Référence des options (panel + .ini + exécutables)",
            no_gpu: "Sans GPU",
            label_language: "Langue :",
            label_currency: "Devise :",
            pool_pay_title: "VOS PAIEMENTS DU POOL",
            pool_pay_total_paid: "Total qui vous a été payé",
            pool_pay_owed: "Ce qui vous est dû (estimation)",
            pool_pay_in_flight: "Paiement en cours d'envoi",
            pool_pay_last: "Dernier paiement",
            pool_pay_last_line: "{}, payé il y a {}",
            pool_pay_last_tx: "Transaction du paiement",
            pool_pay_never: "Aucun paiement pour l'instant",
            pool_pay_shares: "Vos shares dans la fenêtre du pool",
            pool_pay_nothing_paid: "Rien n'a encore été payé",
            pool_pay_nothing_owed: "Rien n'est dû pour le moment",
            pool_pay_not_reported: "Ce pool ne le publie pas",
            pool_pay_unknown: "Inconnu",
            pool_pay_waiting: "Interrogation du pool...",
            pool_pay_unreachable: "Le pool est injoignable, vos gains sont donc inconnus. Inconnu ne veut pas dire zéro : rien n'est perdu, le panneau n'a simplement pas encore de réponse.",
            pool_pay_estimate_note: "Ce qui vous est dû est une estimation. Cela bouge à chaque share et à chaque bloc, et ce n'est définitif qu'une fois payé par le pool.",
            pool_pay_amount_note: "Les montants sont en notation Hacash : 1:248 vaut 1 HAC et 12:247 vaut 1.2 HAC.",
            pool_pay_solo: "Vous minez en solo sur votre propre nœud complet. Il n'y a pas de registre de pool : chaque bloc trouvé paie intégralement votre portefeuille de récompense.",
            pool_pay_node: "Cette adresse est un simple nœud complet, pas un pool de paiement. Il ne tient aucun registre par mineur, donc les récompenses vont au portefeuille de ce nœud, pas au vôtre.",
            pool_pay_relay: "Cette adresse est un relais (hac-pool). Il ne fait que transmettre le travail, sans portefeuille ni registre de shares, donc il ne paie jamais les mineurs. Les récompenses vont au nœud complet situé derrière.",
            pool_pay_no_earnings: "Ce pool répond, mais il ne publie pas ce que chaque mineur a gagné. Le panneau ne devinera aucun montant.",
            pool_pay_unidentified: "Cette adresse répond, mais ne publie ni conditions ni gains : le panneau ne peut pas vous dire ce qu'elle paie. Demandez à l'opérateur avant d'y diriger de la puissance réelle.",
            pool_pay_no_address: "Aucune adresse de paiement n'est envoyée à ce pool, il n'a donc rien à créditer. Renseignez votre portefeuille de récompense dans les Réglages et utilisez la connexion pool.",
            pool_pay_bad_address: "Le portefeuille de récompense n'est pas une adresse Hacash que le pool peut payer. Corrigez-le dans les Réglages.",
            pool_pay_checked: "Vérifié il y a {}",
            pool_terms_title: "CONDITIONS DU POOL",
            pool_terms_scheme: "Comment la récompense est partagée",
            pool_terms_window: "Shares comptés",
            pool_terms_share_factor: "Difficulté du share",
            pool_terms_fee: "Commission du pool",
            pool_terms_minimum: "Plus petit paiement",
            pool_terms_maturity: "Blocs avant qu'une récompense soit payable",
            pool_terms_interval: "Les paiements se lancent toutes les",
            pool_terms_unavailable: "Ce pool ne publie pas ses conditions. Demandez à l'opérateur ce qu'il paie et ce qu'il garde.",
            pool_terms_source: "Lu directement depuis le pool, pas depuis ce panneau.",
            pool_dir_hbit_note: "Le pool que ce projet développe et maintient. Il publie ses conditions et les gains de chaque mineur, donc le panneau lit en direct depuis le pool le partage réel, la commission, le plus petit paiement et le total qui vous a été payé ; pour les autres pools de cette liste, il ne le peut pas. Aucune adresse n'est fournie avec le panneau et aucune n'est vérifiée : demandez le host:port à l'opérateur, ou faites tourner le pool vous-même.",
            setup_page_title: "Configurer le minage",
            setup_page_sub: "Matériel, connexion, rentabilité et sécurité",
            step_mining_type_title: "Type de minage",
            step_mining_type_hint: "Minez du HAC sur GPU ou CPU. Le HACD utilise uniquement le CPU.",
            step_hardware_title: "Matériel et backend",
            step_hardware_hint: "Matériel détecté et réglage sûr pour celui-ci.",
            step_profit_title: "Rentabilité et sécurité thermique",
            step_profit_hint: "Les réglages de rentabilité ne contournent jamais la protection thermique.",
            step_connection_title: "Connexion et récompenses",
            step_connection_hint: "D'où vient le travail, et où vont les pièces.",
            step_bid_title: "Politique d'enchères de diamants",
            mining_hac_sub: "GPU OpenCL / CUDA",
            mining_hacd_sub: "CPU et nœud complet",
            connect_solo_title: "Avec mon propre nœud complet",
            connect_solo_sub: "Le panneau fait tourner un nœud complet sur ce PC. Les récompenses vont directement à votre adresse.",
            connect_pool_title: "Sans nœud, vers un pool",
            connect_pool_sub: "Envoie le travail à un pool ou au nœud de quelqu'un d'autre.",
            connect_solo_unavailable: "Indisponible dans ce paquet",
            connect_solo_unavailable_hint: "Ce paquet ne contient pas le programme du nœud complet. Copiez hacash.exe à côté du panneau pour miner avec votre propre nœud, ou choisissez un pool et indiquez l'adresse d'un nœud que vous faites déjà tourner.",
            connect_hacd_local_title: "Nœud complet sur ce PC",
            connect_hacd_local_sub: "Le panneau lance ensemble le nœud et le mineur de diamants.",
            connect_hacd_remote_title: "Nœud complet sur un autre PC",
            connect_hacd_remote_sub: "Pointez ce mineur vers un nœud de votre réseau.",
            autotune_title: "Réglage automatique du GPU",
            autotune_hint: "Mesure 16 tours de X16RS par nonce et vérifie les résultats du GPU sur le CPU.",
            btn_run_autotune: "Lancer Auto Tune",
            autotune_cuda_unsupported: "Auto Tune ne prend pas encore en charge le backend CUDA. Il ne mesure que les formes de lancement OpenCL. Passez le Backend à OpenCL pour régler, ou définissez work groups et unit size à la main.",
            label_thermal_wg_cap: "Plafond thermique des work groups",
            profit_fixed_note: "Le repli OOM, l'assistance CPU dynamique et le fonctionnement continu sont intégrés et toujours actifs : ce ne sont pas des réglages.",
            label_reachability: "Accessibilité",
            btn_test_connection: "Tester la connexion",
            label_pool_directory: "Annuaire des pools",
        },
        Lang::Th => Strings {
            window_title: "HAC Miner Panel",
            header_subtitle: "By Mosky",
            tab_settings: "ตั้งค่า",
            tab_dashboard: "แดชบอร์ด",
            tab_help: "ช่วยเหลือ",
            nav_section_mining: "การขุด",
            nav_section_control: "การควบคุม",
            nav_master_panel: "แผงควบคุมหลัก",
            status_worker: "ตัวขุด",
            status_node: "โหนด",
            status_pool: "พูล",
            status_recovery: "กู้คืนอัตโนมัติ",
            status_ready: "พร้อม",
            ready_status: "พร้อม: เลือก CPU/GPU แล้วกดเริ่ม",
            saved_prefix: "บันทึกแล้ว:",
            save_error_prefix: "ข้อผิดพลาดการบันทึก:",
            poworker_not_found: "ไม่พบ poworker.exe: กรุณา build ก่อน\nค้นหา:",
            mining_active: "กำลังขุด",
            start_failed_prefix: "เริ่มไม่สำเร็จ:",
            mining_stopped: "หยุดขุดแล้ว",
            block_found: "พบบล็อก!",
            miner_exited: "ไมเนอร์ปิดแล้ว (ตรวจสอบว่า fullnode ทำงานอยู่)",
            sync_title: "โหนดกำลังดาวน์โหลดเชน",
            sync_note: "การขุดจะเริ่มเองเมื่อเสร็จ บล็อกที่พบที่ความสูงเก่าจะถูกปฏิเสธ",
            sync_behind: "บล็อกล้าหลัง",
            fullnode_starting: "กำลังเริ่ม fullnode (hacash.exe): รอสูงสุด 45 วินาที...",
            node_warmup: "โหนดซิงค์แล้ว: กำลังรอให้ส่งงานขุด...",
            fullnode_not_ready: "fullnode ยังไม่พร้อม: รัน hacash.exe ก่อน แล้วกดเริ่ม:",
            fullnode_exe_not_found: "ไม่พบ hacash.exe: วางไว้ข้าง miner-panel.exe:",
            worker_error_prefix: "คำเตือนไมเนอร์:",
            settings_intro: "เลือก CPU และ GPU ของคุณ: โปรแกรมตั้งค่าทุกอย่างให้อัตโนมัติ",
            label_cpu: "ซีพียู (CPU):",
            label_gpu: "การ์ดจอ (GPU):",
            label_backend: "แบ็กเอนด์:",
            label_mode: "โหมด:",
            mode_eco: "ประหยัด (ใช้ไฟน้อย)",
            mode_profit: "สมดุลกำไร (แนะนำ)",
            mode_max: "แฮชเรทสูงสุด",
            mode_no_power_sensor: "GPU นี้ไม่รายงานกำลังไฟที่ใช้บนเครื่องนี้ ทั้งสามโหมดจึงแยกจากกันไม่ได้ โหมดประหยัดและสมดุลกำไรจะเลือกค่าเดียวกับแฮชเรทสูงสุดทุกประการ",
            label_power_cost: "ค่าไฟ (/kWh):",
            label_hac_price: "ราคา HAC USD (ไม่บังคับ):",
            mining_hac: "บล็อก HAC (poworker)",
            mining_hacd: "HACD เพชร + ประมูล (diaworker)",
            label_bid_password: "รหัสบัญชีประมูล:",
            label_bid_min: "ประมูลขั้นต่ำ (HAC):",
            label_bid_max: "ประมูลสูงสุด (HAC):",
            label_bid_step: "ขั้นประมูล (HAC):",
            bid_hint: "รูปแบบ: mei เช่น 1 = 1 HAC ต้องมี [diamondminer] ใน fullnode",
            hacd_wallet_hint: "ใช้ที่อยู่สาธารณะสำหรับรับรางวัล HACD ที่ขึ้นต้นด้วย 1 ห้ามป้อนคีย์ส่วนตัว",
            diaworker_not_found: "ไม่พบ diaworker.exe: กรุณา build ก่อน\nค้นหา:",
            bid_password_required: "กรอกรหัสบัญชีประมูลสำหรับ HACD",
            bid_password_insecure: "รหัส 123456 เป็นรหัสสาธารณะ ใครก็นำเงินในบัญชีนั้นไปได้ กรุณาใช้รหัสบัญชีประมูลอื่น",
            connect_solo: "Solo (fullnode)",
            connect_pool: "Pool (RPC)",
            connect_pool_hint: "host:port ที่มี miner RPC API (ไม่ใช่ CUDA pool เช่น hacashdot)",
            label_fullnode: "Fullnode (RPC):",
            label_wallet: "กระเป๋าเงินรางวัล (ที่อยู่ HAC):",
            wallet_hint: "ใช้ที่อยู่สาธารณะสำหรับรับรางวัล HAC ที่ขึ้นต้นด้วย 1 ห้ามป้อนคีย์ส่วนตัว",
            wallet_required: "กรอกที่อยู่กระเป๋า HAC ที่ถูกต้องเพื่อรับรางวัล",
            wallet_invalid_prefix: "ที่อยู่กระเป๋าไม่ถูกต้อง:",
            wallet_restart_hint: "เปลี่ยนกระเป๋าแล้วให้รีสตาร์ท fullnode (hacash.exe)",
            label_opencl: "OpenCL platform / device:",
            platform: "platform",
            device_hint: "device (มักเป็น 0)",
            btn_save: "บันทึกการตั้งค่า",
            btn_start_mining: "เริ่มขุด",
            btn_stop: "หยุด",
            mining_status: "กำลังขุด",
            stopped_status: "หยุดแล้ว",
            paused_unprofitable: "หยุดชั่วคราว: ไม่คุ้มค่า",
            stat_hashrate: "แฮชเรท",
            stat_hac_day: "HAC / วัน",
            stat_power: "กำลังไฟ (ประมาณ)",
            stat_power_measured: "กำลังไฟ (วัดจริง)",
            stat_gpu_board_power: "บอร์ด GPU",
            stat_cost_day: "ค่าใช้จ่าย / วัน",
            stat_efficiency: "ประสิทธิภาพ",
            stat_block_height: "ความสูงบล็อก",
            stat_net_day: "สุทธิ / วัน",
            stat_gpu_profile: "โปรไฟล์ GPU",
            stat_diamond_best: "ไดมอนด์ที่ดีที่สุด",
            stat_diamond_best_hint: "แสดงผลเท่านั้น: ตัวอย่างหลังตัวกรองความยากเบื้องต้น",
            stat_cpu_threads: "เธรด CPU",
            dash_details_title: "การตั้งค่าและการเชื่อมต่อ",
            dash_detail_cpu: "พรีเซ็ต CPU",
            dash_detail_gpu: "พรีเซ็ต GPU",
            dash_detail_connect: "RPC / พูล",
            dash_detail_wallet: "กระเป๋ารางวัล",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "อัตราแฮช GPU",
            dash_detail_effective_wg: "กลุ่มงานที่ใช้จริง",
            dash_wg_breakdown_full: "ใช้จริง {} / ตั้งค่า {} · OOM {} · ความร้อน {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "ปรับแต่ง GPU",
            dash_detail_power_cost: "ค่าไฟ",
            dash_detail_max_temp: "อุณหภูมิ GPU สูงสุด",
            dash_detail_last_update: "อัปเดตสถิติ",
            dash_detail_stats_status: "รายงาน miner",
            dash_detail_diamond: "ไดมอนด์ #",
            dash_no_data: "-",
            label_max_temp: "อุณหภูมิ GPU สูงสุด:",
            label_pause_unprofitable: "หยุดถ้าไม่คุ้ม",
            benchmark_running: "กำลังวัด X16RS บน GPU · 16 รอบ…",
            benchmark_done: "เสร็จแล้ว: ใช้โปรไฟล์ที่ดีที่สุด",
            btn_start: "▶ เริ่ม",
            btn_stop_icon: "■ หยุด",
            help_title: "3 ขั้นตอนสำหรับมือใหม่:",
            help_step1: "1. รัน fullnode (hacash.exe) พร้อมเปิด miner RPC",
            help_step2: "2. เปิดโปรแกรมนี้ → ตั้งค่า → เลือก CPU + GPU → เริ่ม",
            help_step3: "3. ดูแดชบอร์ดสำหรับแฮชเรท HAC/วัน และค่าไฟ",
            help_work_dir_prefix: "โฟลเดอร์ทำงาน:",
            help_miner_prefix: "ไมเนอร์:",
            help_opencl_tip: "ไม่เจอ GPU? รัน list_opencl.exe: platform_id NVIDIA/AMD อาจเป็น 0 หรือ 1",
            help_hac_title: "HAC: ขุดบล็อก",
            help_hacd_title: "HACD: เพชร + ประมูลอัตโนมัติ",
            help_hacd_step1: "1. รัน hacash.exe พร้อม diamond_form = true กระเป๋าประมูลต้องมี HAC",
            help_hacd_step2: "2. ใช้ที่อยู่สาธารณะสำหรับรับรางวัล HACD ที่ขึ้นต้นด้วย 1 ห้ามป้อนคีย์ส่วนตัว",
            help_hacd_step3: "3. ตั้งค่า → HACD → กระเป๋า รหัสประมูล min/max/step (1 = 1 HAC)",
            help_hacd_step4: "4. บันทึกและเริ่ม: diaworker ขุด fullnode ประมูลผ่าน [diamondminer]",
            help_hacd_step5: "5. รีสตาร์ท fullnode หลังเปลี่ยนกระเป๋าหรือการประมูล",
            help_hardware_note: "การขุด HAC ด้วย GPU ใช้ OpenCL (AMD/Intel) หรือ CUDA (NVIDIA) ส่วน HACD ใช้ CPU/full-node เท่านั้น",
            help_options_title: "คู่มือตัวเลือก (แผง + .ini + โปรแกรม)",
            no_gpu: "ไม่มี GPU",
            label_language: "ภาษา:",
            label_currency: "สกุลเงิน:",
            pool_pay_title: "การจ่ายเงินจากพูลของคุณ",
            pool_pay_total_paid: "ยอดที่จ่ายให้คุณทั้งหมด",
            pool_pay_owed: "ค้างจ่ายให้คุณ (ประมาณการ)",
            pool_pay_in_flight: "กำลังจ่ายอยู่",
            pool_pay_last: "การจ่ายครั้งล่าสุด",
            pool_pay_last_line: "{} จ่ายเมื่อ {} ที่แล้ว",
            pool_pay_last_tx: "ธุรกรรมการจ่ายเงิน",
            pool_pay_never: "ยังไม่มีการจ่ายเงิน",
            pool_pay_shares: "แชร์ของคุณในช่วงที่พูลนับ",
            pool_pay_nothing_paid: "ยังไม่ได้จ่ายอะไรเลย",
            pool_pay_nothing_owed: "ตอนนี้ไม่มียอดค้างจ่าย",
            pool_pay_not_reported: "พูลนี้ไม่เปิดเผยข้อมูลนี้",
            pool_pay_unknown: "ไม่ทราบ",
            pool_pay_waiting: "กำลังถามพูล...",
            pool_pay_unreachable: "ติดต่อพูลไม่ได้ จึงไม่ทราบรายได้ของคุณ ไม่ทราบไม่ได้แปลว่าศูนย์ ไม่มีอะไรหายไป เพียงแต่แผงควบคุมยังไม่ได้รับคำตอบ",
            pool_pay_estimate_note: "ยอดที่ค้างจ่ายให้คุณเป็นเพียงการประมาณการ มันเปลี่ยนไปทุกแชร์และทุกบล็อก และจะแน่นอนก็ต่อเมื่อพูลจ่ายแล้วเท่านั้น",
            pool_pay_amount_note: "จำนวนเงินใช้รูปแบบ Hacash: 1:248 คือ 1 HAC และ 12:247 คือ 1.2 HAC",
            pool_pay_solo: "คุณกำลังขุดเดี่ยวบนฟูลโหนดของคุณเอง ไม่มีบัญชีของพูล ทุกบล็อกที่คุณหาได้จะจ่ายเข้ากระเป๋ารางวัลของคุณเต็มจำนวน",
            pool_pay_node: "ที่อยู่นี้เป็นฟูลโหนดธรรมดา ไม่ใช่พูลที่จ่ายเงิน มันไม่เก็บบันทึกรายนักขุด รางวัลบล็อกจึงเข้ากระเป๋ารางวัลของโหนดนั้น ไม่ใช่ของคุณ",
            pool_pay_relay: "ที่อยู่นี้เป็นตัวส่งต่อ (hac-pool) มันเพียงส่งงานผ่าน ไม่มีกระเป๋าเงินและไม่บันทึกแชร์ จึงไม่เคยจ่ายให้นักขุด รางวัลจะเข้าฟูลโหนดที่อยู่เบื้องหลัง",
            pool_pay_no_earnings: "พูลนี้ตอบกลับ แต่ไม่เปิดเผยรายได้ของนักขุดแต่ละคน แผงควบคุมจะไม่เดาจำนวนเงิน",
            pool_pay_unidentified: "ที่อยู่นี้ตอบกลับ แต่ไม่เปิดเผยทั้งเงื่อนไขและรายได้ แผงควบคุมจึงบอกไม่ได้ว่าจ่ายอะไร ควรถามผู้ดูแลก่อนส่งกำลังขุดจริงมาที่นี่",
            pool_pay_no_address: "ไม่มีการส่งที่อยู่รับเงินไปยังพูลนี้ พูลจึงไม่มีที่จะบันทึกให้คุณ ตั้งค่ากระเป๋ารางวัลในหน้าตั้งค่าและใช้การเชื่อมต่อแบบพูล",
            pool_pay_bad_address: "กระเป๋ารางวัลไม่ใช่ที่อยู่ Hacash ที่พูลจ่ายได้ กรุณาแก้ไขในหน้าตั้งค่า",
            pool_pay_checked: "ตรวจสอบเมื่อ {} ที่แล้ว",
            pool_terms_title: "เงื่อนไขของพูล",
            pool_terms_scheme: "แบ่งรางวัลอย่างไร",
            pool_terms_window: "แชร์ที่นับ",
            pool_terms_share_factor: "ความยากของแชร์",
            pool_terms_fee: "ค่าธรรมเนียมพูล",
            pool_terms_minimum: "ยอดจ่ายขั้นต่ำ",
            pool_terms_maturity: "จำนวนบล็อกก่อนจ่ายรางวัลได้",
            pool_terms_interval: "รอบการจ่ายทุก",
            pool_terms_unavailable: "พูลนี้ไม่เปิดเผยเงื่อนไข ควรถามผู้ดูแลว่าจ่ายอะไรและหักอะไร",
            pool_terms_source: "อ่านจากพูลโดยตรง ไม่ใช่จากแผงควบคุมนี้",
            pool_dir_hbit_note: "พูลที่โครงการนี้พัฒนาและดูแลเอง มันเปิดเผยเงื่อนไขและรายได้ของนักขุดแต่ละคน แผงควบคุมจึงอ่านวิธีแบ่งรางวัลจริง ค่าธรรมเนียม ยอดจ่ายขั้นต่ำ และยอดที่จ่ายให้คุณแล้ว จากพูลโดยตรง ส่วนพูลอื่นในรายการนี้ทำแบบนั้นไม่ได้ แผงควบคุมไม่ได้แถมที่อยู่มาให้ และยังไม่มีที่อยู่ใดผ่านการตรวจสอบ ขอ host:port จากผู้ดูแล หรือรันพูลนี้ด้วยตัวคุณเอง",
            setup_page_title: "ตั้งค่าการขุด",
            setup_page_sub: "ฮาร์ดแวร์ การเชื่อมต่อ กำไร และความปลอดภัย",
            step_mining_type_title: "ประเภทการขุด",
            step_mining_type_hint: "ขุด HAC ด้วย GPU หรือ CPU ส่วน HACD ใช้ CPU เท่านั้น",
            step_hardware_title: "ฮาร์ดแวร์และแบ็กเอนด์",
            step_hardware_hint: "ฮาร์ดแวร์ที่ตรวจพบและการปรับค่าที่ปลอดภัย",
            step_profit_title: "กำไรและความปลอดภัยด้านความร้อน",
            step_profit_hint: "การตั้งค่ากำไรจะไม่ลบล้างการป้องกันอุณหภูมิ",
            step_connection_title: "การเชื่อมต่อและรางวัล",
            step_connection_hint: "งานมาจากไหน และเหรียญไปที่ใด",
            step_bid_title: "นโยบายประมูลเพชร",
            mining_hac_sub: "GPU แบบ OpenCL / CUDA",
            mining_hacd_sub: "CPU และ full node",
            connect_solo_title: "ใช้ full node ของฉันเอง",
            connect_solo_sub: "แผงควบคุมจะรัน full node บนเครื่องนี้ รางวัลเข้าที่อยู่ของคุณโดยตรง",
            connect_pool_title: "ไม่มี node ส่งเข้าพูล",
            connect_pool_sub: "ส่งงานไปยังพูลหรือ node ของคนอื่น",
            connect_solo_unavailable: "ไม่มีในแพ็กเกจนี้",
            connect_solo_unavailable_hint: "แพ็กเกจนี้ไม่มีโปรแกรม full node หากต้องการขุดด้วย node ของคุณเอง ให้คัดลอก hacash.exe ไว้ข้างแผงควบคุม หรือเลือกพูลแล้วใส่ที่อยู่ node ที่คุณรันอยู่แล้ว",
            connect_hacd_local_title: "full node บนเครื่องนี้",
            connect_hacd_local_sub: "แผงควบคุมจะเริ่ม node และตัวขุดเพชรพร้อมกัน",
            connect_hacd_remote_title: "full node บนเครื่องอื่น",
            connect_hacd_remote_sub: "ชี้ตัวขุดนี้ไปที่ node ในเครือข่ายของคุณ",
            autotune_title: "ปรับจูน GPU อัตโนมัติ",
            autotune_hint: "วัด X16RS 16 รอบต่อ nonce และใช้ CPU ตรวจสอบผลของ GPU",
            btn_run_autotune: "เริ่ม Auto Tune",
            autotune_cuda_unsupported: "Auto Tune ยังไม่รองรับแบ็กเอนด์ CUDA และวัดได้เฉพาะรูปแบบการรัน OpenCL เท่านั้น เปลี่ยน Backend เป็น OpenCL เพื่อปรับจูน หรือกำหนด work groups และ unit size ด้วยตนเอง",
            label_thermal_wg_cap: "เพดาน work group ตามความร้อน",
            profit_fixed_note: "OOM fallback, CPU assist แบบไดนามิก และการทำงานตลอดเวลา ถูกฝังไว้และเปิดอยู่เสมอ จึงไม่ใช่ตัวเลือกที่ตั้งค่าได้",
            label_reachability: "การเข้าถึง",
            btn_test_connection: "ทดสอบการเชื่อมต่อ",
            label_pool_directory: "รายชื่อพูล",
        },
        Lang::Ru => Strings {
            window_title: "Панель HAC Miner",
            header_subtitle: "By Mosky",
            tab_settings: "Настройки",
            tab_dashboard: "Панель",
            tab_help: "Справка",
            nav_section_mining: "МАЙНИНГ",
            nav_section_control: "УПРАВЛЕНИЕ",
            nav_master_panel: "Главная панель",
            status_worker: "Воркер",
            status_node: "Узел",
            status_pool: "Пул",
            status_recovery: "Автовосстановление",
            status_ready: "Готово",
            ready_status: "Готово: выберите CPU/GPU и нажмите Старт.",
            saved_prefix: "Сохранено:",
            save_error_prefix: "Ошибка сохранения:",
            poworker_not_found: "poworker.exe не найден: сначала соберите проект.\nПоиск:",
            mining_active: "Майнинг активен.",
            start_failed_prefix: "Не удалось запустить:",
            mining_stopped: "Майнинг остановлен.",
            block_found: "Блок найден!",
            miner_exited: "Майнер завершился (проверьте, что fullnode запущен).",
            sync_title: "Узел загружает цепочку",
            sync_note: "Майнинг начнётся сам, когда это закончится. Блоки, найденные на старой высоте, отклоняются.",
            sync_behind: "блоков позади",
            fullnode_starting: "Запуск fullnode (hacash.exe): подождите до 45 с...",
            node_warmup: "Узел синхронизирован: ждём выдачи задания для майнинга...",
            fullnode_not_ready: "Fullnode не готов: сначала запустите hacash.exe, затем Старт:",
            fullnode_exe_not_found: "hacash.exe не найден: положите рядом с miner-panel.exe:",
            worker_error_prefix: "Предупреждение майнера:",
            settings_intro: "Выберите CPU и GPU: программа настроит всё автоматически.",
            label_cpu: "Процессор (CPU):",
            label_gpu: "Видеокарта (GPU):",
            label_backend: "Бэкенд:",
            label_mode: "Режим:",
            mode_eco: "Эко (меньше энергии)",
            mode_profit: "Баланс прибыли (рекомендуется)",
            mode_max: "Максимальный hashrate",
            mode_no_power_sensor: "Эта видеокарта не сообщает своё энергопотребление на этой машине, поэтому три режима неразличимы: Эко и Баланс прибыли выбирают ровно то же, что и Максимальный hashrate.",
            label_power_cost: "Стоимость электричества (/kWh):",
            label_hac_price: "Цена HAC USD (необязательно):",
            mining_hac: "Блоки HAC (poworker)",
            mining_hacd: "HACD алмазы + ставки (diaworker)",
            label_bid_password: "Пароль bid-аккаунта:",
            label_bid_min: "Мин. ставка (HAC):",
            label_bid_max: "Макс. ставка (HAC):",
            label_bid_step: "Шаг ставки (HAC):",
            bid_hint: "Формат: mei напр. 1 = 1 HAC. Нужен [diamondminer] в fullnode.",
            hacd_wallet_hint: "Введите публичный адрес для получения HACD, начинающийся с 1. Никогда не вводите приватный ключ.",
            diaworker_not_found: "diaworker.exe не найден: сначала соберите.\nПоиск:",
            bid_password_required: "Введите пароль bid-аккаунта для HACD.",
            bid_password_insecure: "Пароль 123456 общеизвестен: любой может забрать эти средства. Выберите другой пароль bid-аккаунта.",
            connect_solo: "Solo (fullnode)",
            connect_pool: "Пул (RPC)",
            connect_pool_hint: "host:port с miner RPC API (не CUDA-пулы вроде hacashdot).",
            label_fullnode: "Fullnode (RPC):",
            label_wallet: "Кошелёк для наград (адрес HAC):",
            wallet_hint: "Введите публичный адрес для получения HAC, начинающийся с 1. Никогда не вводите приватный ключ.",
            wallet_required: "Введите действительный адрес HAC для получения наград.",
            wallet_invalid_prefix: "Неверный адрес кошелька:",
            wallet_restart_hint: "После смены кошелька перезапустите fullnode (hacash.exe).",
            label_opencl: "OpenCL platform / device:",
            platform: "platform",
            device_hint: "device (обычно 0)",
            btn_save: "Сохранить настройки",
            btn_start_mining: "Начать майнинг",
            btn_stop: "Остановить",
            mining_status: "МАЙНИНГ",
            stopped_status: "ОСТАНОВЛЕН",
            paused_unprofitable: "Пауза: невыгодно",
            stat_hashrate: "Хешрейт",
            stat_hac_day: "HAC / день",
            stat_power: "Мощность (оценка)",
            stat_power_measured: "Мощность (измерено)",
            stat_gpu_board_power: "Плата GPU",
            stat_cost_day: "Расход / день",
            stat_efficiency: "Эффективность",
            stat_block_height: "Высота блока",
            stat_net_day: "Чистая / день",
            stat_gpu_profile: "Профиль GPU",
            stat_diamond_best: "Лучший алмаз",
            stat_diamond_best_hint: "Только для показа: выборка после предфильтра сложности",
            stat_cpu_threads: "Потоки CPU",
            dash_details_title: "Настройки и подключение",
            dash_detail_cpu: "Пресет CPU",
            dash_detail_gpu: "Пресет GPU",
            dash_detail_connect: "RPC / пул",
            dash_detail_wallet: "Кошелёк наград",
            dash_detail_opencl: "OpenCL",
            dash_detail_gpu_hashrate: "Хешрейт GPU",
            dash_detail_effective_wg: "Эффективные work groups",
            dash_wg_breakdown_full: "eff {} / cfg {} · OOM {} · thermal {}",
            dash_wg_breakdown_simple: "{} / {}",
            dash_detail_tuning: "Настройка GPU",
            dash_detail_power_cost: "Стоимость электричества",
            dash_detail_max_temp: "Макс. темп. GPU",
            dash_detail_last_update: "Обновление статистики",
            dash_detail_stats_status: "Отчёт майнера",
            dash_detail_diamond: "Алмаз #",
            dash_no_data: "-",
            label_max_temp: "Макс. темп. GPU:",
            label_pause_unprofitable: "Пауза если невыгодно",
            benchmark_running: "Измерение X16RS на видеокарте · 16 раундов…",
            benchmark_done: "Готово: применён лучший профиль.",
            btn_start: "▶ Старт",
            btn_stop_icon: "■ Стоп",
            help_title: "3 шага для новичков:",
            help_step1: "1. Запустите fullnode (hacash.exe) с включённым miner RPC.",
            help_step2: "2. Откройте это приложение → Настройки → выберите CPU + GPU → Старт.",
            help_step3: "3. Смотрите панель: hashrate, HAC/день и стоимость электричества.",
            help_work_dir_prefix: "Рабочая папка:",
            help_miner_prefix: "Майнер:",
            help_opencl_tip: "Нет GPU? Запустите list_opencl.exe: platform_id NVIDIA/AMD может быть 0 или 1.",
            help_hac_title: "HAC: майнинг блоков",
            help_hacd_title: "HACD: алмазы + авто-ставки",
            help_hacd_step1: "1. Запустите hacash.exe с diamond_form = true; на кошельке для ставок нужен HAC.",
            help_hacd_step2: "2. Введите публичный адрес для получения HACD, начинающийся с 1. Никогда не вводите приватный ключ.",
            help_hacd_step3: "3. Настройки → HACD → кошелёк, пароль ставок, min/max/step (1 = 1 HAC).",
            help_hacd_step4: "4. Сохранить и Старт: diaworker майнит; fullnode ставит через [diamondminer].",
            help_hacd_step5: "5. Перезапустите fullnode после смены кошелька или ставок.",
            help_hardware_note: "GPU-майнинг HAC использует OpenCL (AMD/Intel) или CUDA (NVIDIA). HACD работает только на CPU/full-node.",
            help_options_title: "Справочник опций (панель + .ini + exe)",
            no_gpu: "Без GPU",
            label_language: "Язык:",
            label_currency: "Валюта:",
            pool_pay_title: "ВАШИ ВЫПЛАТЫ ИЗ ПУЛА",
            pool_pay_total_paid: "Всего выплачено вам",
            pool_pay_owed: "Вам причитается (оценка)",
            pool_pay_in_flight: "Выплата в пути",
            pool_pay_last: "Последняя выплата",
            pool_pay_last_line: "{}, выплачено {} назад",
            pool_pay_last_tx: "Транзакция выплаты",
            pool_pay_never: "Выплат пока не было",
            pool_pay_shares: "Ваши шары в окне пула",
            pool_pay_nothing_paid: "Пока ничего не выплачено",
            pool_pay_nothing_owed: "Сейчас ничего не причитается",
            pool_pay_not_reported: "Этот пул это не публикует",
            pool_pay_unknown: "Неизвестно",
            pool_pay_waiting: "Запрос к пулу...",
            pool_pay_unreachable: "Пул недоступен, поэтому ваш заработок неизвестен. Неизвестно это не ноль: ничего не потеряно, у панели просто пока нет ответа.",
            pool_pay_estimate_note: "Причитающаяся вам сумма это оценка. Она меняется с каждым шаром и каждым блоком и становится окончательной только после выплаты пулом.",
            pool_pay_amount_note: "Суммы записаны в нотации Hacash: 1:248 это 1 HAC, а 12:247 это 1.2 HAC.",
            pool_pay_solo: "Вы майните соло на своём полном узле. Учёта пула нет: каждый найденный блок полностью оплачивает ваш кошелёк наград.",
            pool_pay_node: "Этот адрес это обычный полный узел, а не пул выплат. Он не ведёт учёт по майнерам, поэтому награды идут в кошелёк этого узла, а не вам.",
            pool_pay_relay: "Этот адрес это ретранслятор (hac-pool). Он только передаёт работу, не хранит кошелёк и не считает шары, поэтому никогда не платит майнерам. Награды идут полному узлу за ним.",
            pool_pay_no_earnings: "Этот пул отвечает, но не публикует заработок каждого майнера. Панель не станет угадывать сумму.",
            pool_pay_unidentified: "Этот адрес отвечает, но не публикует ни условий, ни заработка, поэтому панель не может сказать, что он платит. Спросите оператора, прежде чем направлять сюда реальный хешрейт.",
            pool_pay_no_address: "На этот пул не отправляется адрес для выплат, поэтому ему некуда вам начислять. Укажите кошелёк наград в настройках и используйте подключение к пулу.",
            pool_pay_bad_address: "Кошелёк наград это не адрес Hacash, на который пул может заплатить. Исправьте его в настройках.",
            pool_pay_checked: "Проверено {} назад",
            pool_terms_title: "УСЛОВИЯ ПУЛА",
            pool_terms_scheme: "Как делится награда",
            pool_terms_window: "Учитываемые шары",
            pool_terms_share_factor: "Сложность шара",
            pool_terms_fee: "Комиссия пула",
            pool_terms_minimum: "Минимальная выплата",
            pool_terms_maturity: "Блоков до того, как награду можно выплатить",
            pool_terms_interval: "Выплаты запускаются каждые",
            pool_terms_unavailable: "Этот пул не публикует свои условия. Спросите оператора, что он платит и что удерживает.",
            pool_terms_source: "Прочитано из самого пула, а не из этой панели.",
            pool_dir_hbit_note: "Пул, который создаёт и поддерживает этот проект. Он публикует свои условия и заработок каждого майнера, поэтому панель читает прямо из пула реальную схему раздела, комиссию, минимальную выплату и выплаченную вам сумму; для остальных пулов в этом списке она так не может. Адрес с панелью не поставляется, и ни один адрес не проверен: спросите host:port у оператора или запустите пул сами.",
            setup_page_title: "Настройка майнинга",
            setup_page_sub: "Оборудование, подключение, доходность и безопасность",
            step_mining_type_title: "Тип майнинга",
            step_mining_type_hint: "Для HAC выберите GPU или CPU. Для HACD используется только CPU.",
            step_hardware_title: "Оборудование и backend",
            step_hardware_hint: "Найденное оборудование и безопасная настройка под него.",
            step_profit_title: "Доходность и тепловая защита",
            step_profit_hint: "Настройки доходности никогда не отменяют защиту по температуре.",
            step_connection_title: "Подключение и вознаграждения",
            step_connection_hint: "Откуда приходит работа и куда уходят монеты.",
            step_bid_title: "Политика ставок за алмазы",
            mining_hac_sub: "GPU OpenCL / CUDA",
            mining_hacd_sub: "CPU и полный узел",
            connect_solo_title: "Со своим полным узлом",
            connect_solo_sub: "Панель запускает полный узел на этом ПК. Награды идут прямо на ваш адрес.",
            connect_pool_title: "Без узла, в пул",
            connect_pool_sub: "Отправляет работу в пул или на чужой узел.",
            connect_solo_unavailable: "Недоступно в этой сборке",
            connect_solo_unavailable_hint: "В этой сборке нет программы полного узла. Скопируйте hacash.exe рядом с панелью, чтобы майнить на своём узле, либо выберите пул и укажите адрес узла, который у вас уже работает.",
            connect_hacd_local_title: "Полный узел на этом ПК",
            connect_hacd_local_sub: "Панель запускает узел и алмазный майнер вместе.",
            connect_hacd_remote_title: "Полный узел на другом ПК",
            connect_hacd_remote_sub: "Направьте этот майнер на узел в вашей сети.",
            autotune_title: "Автонастройка GPU",
            autotune_hint: "Измеряет 16 раундов X16RS на nonce и проверяет результаты видеокарты на CPU.",
            btn_run_autotune: "Запустить Auto Tune",
            autotune_cuda_unsupported: "Auto Tune пока не поддерживает бэкенд CUDA: он измеряет только формы запуска OpenCL. Переключите Backend на OpenCL для настройки или задайте work groups и unit size вручную.",
            label_thermal_wg_cap: "Тепловой предел work groups",
            profit_fixed_note: "Откат при нехватке памяти, динамическая помощь CPU и круглосуточный режим встроены и всегда включены, это не настройки.",
            label_reachability: "Доступность",
            btn_test_connection: "Проверить связь",
            label_pool_directory: "Каталог пулов",
        },
    }
}

pub fn load_lang(work_dir: &std::path::Path) -> Lang {
    let path = work_dir.join("miner-panel.lang");
    std::fs::read_to_string(path)
        .ok()
        .map(|s| Lang::from_code(&s))
        .unwrap_or(Lang::El)
}

pub fn save_lang(work_dir: &std::path::Path, lang: Lang) {
    let path = work_dir.join("miner-panel.lang");
    let _ = std::fs::write(path, lang.code());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_explains_the_refused_bid_password() {
        // The node panics on bid_password = 123456. A user who cannot read the
        // reason in their own language would only see the node die at startup.
        for lang in Lang::ALL {
            let s = strings(lang);
            let msg = s.bid_password_insecure;
            assert!(
                !msg.trim().is_empty(),
                "{} has no insecure bid password message",
                lang.code()
            );
            assert!(
                msg.contains("123456"),
                "{} must name the refused password: {msg}",
                lang.code()
            );
            assert_ne!(
                msg,
                s.bid_password_required,
                "{} must not reuse the blank password message",
                lang.code()
            );
        }
    }

    #[test]
    fn every_language_can_tell_a_measured_draw_from_an_estimated_one() {
        // The two labels sit on the same row in the same place; if a language
        // ever shipped them identical, an operator in that language could not
        // tell the card's own 256 W from a 350 W line someone typed into an ini,
        // and the whole point of reading the sensor would be lost for them.
        for lang in Lang::ALL {
            let s = strings(lang);
            for label in [s.stat_power, s.stat_power_measured, s.stat_gpu_board_power] {
                assert!(
                    !label.trim().is_empty(),
                    "{} is missing a power label",
                    lang.code()
                );
            }
            assert_ne!(
                s.stat_power,
                s.stat_power_measured,
                "{} cannot distinguish an estimate from a measurement",
                lang.code()
            );
        }
    }

    /// Every string the payout screen can show, in the order the screen uses
    /// them. Kept as one list so a new language cannot ship with a blank where
    /// a money label belongs.
    fn pool_money_strings(s: &Strings) -> [&'static str; 35] {
        [
            s.pool_pay_title,
            s.pool_pay_total_paid,
            s.pool_pay_owed,
            s.pool_pay_in_flight,
            s.pool_pay_last,
            s.pool_pay_last_line,
            s.pool_pay_last_tx,
            s.pool_pay_never,
            s.pool_pay_shares,
            s.pool_pay_nothing_paid,
            s.pool_pay_nothing_owed,
            s.pool_pay_not_reported,
            s.pool_pay_unknown,
            s.pool_pay_waiting,
            s.pool_pay_unreachable,
            s.pool_pay_estimate_note,
            s.pool_pay_amount_note,
            s.pool_pay_solo,
            s.pool_pay_node,
            s.pool_pay_relay,
            s.pool_pay_no_earnings,
            s.pool_pay_unidentified,
            s.pool_pay_no_address,
            s.pool_pay_bad_address,
            s.pool_pay_checked,
            s.pool_terms_title,
            s.pool_terms_scheme,
            s.pool_terms_window,
            s.pool_terms_share_factor,
            s.pool_terms_fee,
            s.pool_terms_minimum,
            s.pool_terms_maturity,
            s.pool_terms_interval,
            s.pool_terms_unavailable,
            s.pool_terms_source,
        ]
    }

    #[test]
    fn every_language_can_talk_about_money() {
        for lang in Lang::ALL {
            let s = strings(lang);
            for text in pool_money_strings(&s) {
                assert!(
                    !text.trim().is_empty(),
                    "{} left a payout string blank",
                    lang.code()
                );
                assert!(
                    !text.contains('\u{2014}'),
                    "{} uses an em dash in a payout string: {text}",
                    lang.code()
                );
            }
        }
    }

    #[test]
    fn every_language_keeps_the_three_money_states_apart() {
        // "nothing owed", "not reported" and "unknown" are three different
        // facts. A language that collapses any two of them tells a miner that
        // an unreachable pool owes it nothing.
        for lang in Lang::ALL {
            let s = strings(lang);
            let distinct = [
                s.pool_pay_nothing_owed,
                s.pool_pay_nothing_paid,
                s.pool_pay_not_reported,
                s.pool_pay_unknown,
                s.pool_pay_never,
            ];
            for i in 0..distinct.len() {
                for j in (i + 1)..distinct.len() {
                    assert_ne!(
                        distinct[i],
                        distinct[j],
                        "{} reuses one wording for two different payout states",
                        lang.code()
                    );
                }
            }
        }
    }

    #[test]
    fn payout_sentences_keep_their_placeholders_in_every_language() {
        for lang in Lang::ALL {
            let s = strings(lang);
            assert_eq!(
                s.pool_pay_last_line.matches("{}").count(),
                2,
                "{} must place both the amount and the age",
                lang.code()
            );
            assert_eq!(
                s.pool_pay_checked.matches("{}").count(),
                1,
                "{} must place the age",
                lang.code()
            );
            let line = s.pool_pay_last_display("1:248", "5m");
            assert!(line.contains("1:248") && line.contains("5m"));
            assert!(s.pool_pay_checked_display("5m").contains("5m"));
        }
    }

    #[test]
    fn every_language_states_the_amount_notation_it_shows() {
        // The panel prints chain amounts ("1:248"), so each language has to say
        // what that means or the biggest number on the screen is unreadable.
        for lang in Lang::ALL {
            let s = strings(lang);
            assert!(
                s.pool_pay_amount_note.contains("1:248") && s.pool_pay_amount_note.contains("HAC"),
                "{} must explain the amount notation",
                lang.code()
            );
        }
    }

    /// Every string the left sidebar draws. The sidebar is the only way to
    /// reach three of the four screens, so a language that ships a blank here
    /// ships an unnavigable panel.
    fn sidebar_strings(s: &Strings) -> [&'static str; 11] {
        [
            s.nav_section_mining,
            s.nav_section_control,
            s.nav_master_panel,
            s.tab_settings,
            s.tab_dashboard,
            s.tab_help,
            s.status_worker,
            s.status_node,
            s.status_pool,
            s.status_recovery,
            s.status_ready,
        ]
    }

    #[test]
    fn every_language_labels_the_sidebar() {
        for lang in Lang::ALL {
            let s = strings(lang);
            for text in sidebar_strings(&s) {
                assert!(
                    !text.trim().is_empty(),
                    "{} left a sidebar string blank",
                    lang.code()
                );
                assert!(
                    !text.contains('\u{2014}'),
                    "{} uses an em dash in a sidebar string: {text}",
                    lang.code()
                );
            }
        }
    }

    /// Every string the Setup screen draws for itself. A blank here is a step
    /// card with no title, or a choice with no explanation, in that language.
    fn setup_strings(s: &Strings) -> [&'static str; 33] {
        [
            s.setup_page_title,
            s.setup_page_sub,
            s.step_mining_type_title,
            s.step_mining_type_hint,
            s.step_hardware_title,
            s.step_hardware_hint,
            s.step_profit_title,
            s.step_profit_hint,
            s.step_connection_title,
            s.step_connection_hint,
            s.step_bid_title,
            s.mining_hac_sub,
            s.mining_hacd_sub,
            s.connect_solo_title,
            s.connect_solo_sub,
            s.connect_pool_title,
            s.connect_pool_sub,
            s.connect_solo_unavailable,
            s.connect_solo_unavailable_hint,
            s.connect_hacd_local_title,
            s.connect_hacd_local_sub,
            s.connect_hacd_remote_title,
            s.connect_hacd_remote_sub,
            s.autotune_title,
            s.autotune_hint,
            s.btn_run_autotune,
            s.autotune_cuda_unsupported,
            s.mode_no_power_sensor,
            s.label_thermal_wg_cap,
            s.profit_fixed_note,
            s.label_reachability,
            s.btn_test_connection,
            s.label_pool_directory,
        ]
    }

    #[test]
    fn every_language_labels_the_setup_screen() {
        for lang in Lang::ALL {
            let s = strings(lang);
            for text in setup_strings(&s) {
                assert!(
                    !text.trim().is_empty(),
                    "{} left a setup string blank",
                    lang.code()
                );
                assert!(
                    !text.contains('\u{2014}'),
                    "{} uses an em dash in a setup string: {text}",
                    lang.code()
                );
            }
        }
    }

    /// Every language explains why the "best diamond" reading got weaker.
    ///
    /// The CPU miner now prefilters on the sha3-only half of the difficulty
    /// check, so the sampled best is drawn from roughly a tenth of the nonces
    /// and shows fewer leading zeros than the same machine showed yesterday. A
    /// language shipping this blank would show its speakers a regression with no
    /// explanation next to it, on the one card they watch to decide whether the
    /// miner is working. The count is asserted, not assumed.
    #[test]
    fn every_language_explains_the_prefiltered_best_diamond() {
        assert_eq!(Lang::ALL.len(), 9, "the panel ships nine languages");
        let mut seen = std::collections::BTreeSet::new();
        for lang in Lang::ALL {
            let s = strings(lang);
            let hint = s.stat_diamond_best_hint;
            assert!(
                !hint.trim().is_empty(),
                "{} never explains the prefiltered best diamond",
                lang.code()
            );
            assert!(
                !hint.contains('\u{2014}'),
                "{} uses an em dash: {hint}",
                lang.code()
            );
            // The card footer truncates at one line, so a newline would hide
            // half the explanation rather than show it.
            assert!(
                !hint.contains('\n'),
                "{} needs more than the one line the card footer has",
                lang.code()
            );
            assert_ne!(
                hint,
                s.stat_diamond_best,
                "{} repeats the label instead of explaining it",
                lang.code()
            );
            seen.insert(hint);
        }
        assert_eq!(
            seen.len(),
            Lang::ALL.len(),
            "two languages ship the same sentence, so one of them was never translated"
        );
    }

    /// The two sentences that stop a silent no-op exist in all nine languages,
    /// say the thing that matters, and are not each other.
    ///
    /// Both replace a mode or a button that did nothing and said nothing about
    /// it, so a language that shipped a blank here would put the defect back for
    /// its speakers while the test suite stayed green.
    #[test]
    fn every_language_says_when_a_choice_cannot_do_anything() {
        assert_eq!(Lang::ALL.len(), 9, "the panel ships nine languages");
        let mut power_seen = std::collections::BTreeSet::new();
        let mut cuda_seen = std::collections::BTreeSet::new();
        for lang in Lang::ALL {
            let s = strings(lang);
            for text in [s.mode_no_power_sensor, s.autotune_cuda_unsupported] {
                assert!(
                    !text.trim().is_empty(),
                    "{} left a no-op explanation blank",
                    lang.code()
                );
                assert!(
                    !text.contains('\u{2014}'),
                    "{} uses an em dash: {text}",
                    lang.code()
                );
            }
            // The CUDA sentence has to name CUDA. That is the whole complaint:
            // the old message talked about OpenCL and never said the word.
            assert!(
                s.autotune_cuda_unsupported.contains("CUDA"),
                "{} must name the backend that is unsupported: {}",
                lang.code(),
                s.autotune_cuda_unsupported
            );
            assert!(
                s.autotune_cuda_unsupported.contains("OpenCL"),
                "{} must name the backend that does work: {}",
                lang.code(),
                s.autotune_cuda_unsupported
            );
            assert_ne!(
                s.mode_no_power_sensor,
                s.autotune_cuda_unsupported,
                "{} gives two different problems the same words",
                lang.code()
            );
            // Untranslated copies are the other way this goes quietly wrong.
            if lang != Lang::En {
                let en = strings(Lang::En);
                assert_ne!(
                    s.mode_no_power_sensor,
                    en.mode_no_power_sensor,
                    "{} did not translate the power-sensor note",
                    lang.code()
                );
                assert_ne!(
                    s.autotune_cuda_unsupported,
                    en.autotune_cuda_unsupported,
                    "{} did not translate the CUDA note",
                    lang.code()
                );
            }
            power_seen.insert(s.mode_no_power_sensor);
            cuda_seen.insert(s.autotune_cuda_unsupported);
        }
        assert_eq!(power_seen.len(), Lang::ALL.len());
        assert_eq!(cuda_seen.len(), Lang::ALL.len());
    }

    #[test]
    fn every_language_keeps_the_two_connection_choices_apart() {
        // Running your own node and sending the work to a pool are opposite
        // decisions about who gets paid. A language that words them alike, or
        // that leaves the "not in this package" reason equal to the normal
        // explanation, hands the user a coin flip.
        for lang in Lang::ALL {
            let s = strings(lang);
            let distinct = [
                s.connect_solo_title,
                s.connect_pool_title,
                s.connect_hacd_local_title,
                s.connect_hacd_remote_title,
            ];
            for i in 0..distinct.len() {
                for j in (i + 1)..distinct.len() {
                    assert_ne!(
                        distinct[i],
                        distinct[j],
                        "{} gives two connection choices the same label",
                        lang.code()
                    );
                }
            }
            assert_ne!(
                s.connect_solo_sub,
                s.connect_solo_unavailable,
                "{} must say something different when the choice is unavailable",
                lang.code()
            );
            assert!(
                s.connect_solo_unavailable_hint.contains("hacash"),
                "{} must name the missing program",
                lang.code()
            );
        }
    }

    #[test]
    fn every_language_keeps_the_four_screens_apart() {
        // Two nav items with the same label is a panel where one screen cannot
        // be reached, and the user has no way to tell which.
        for lang in Lang::ALL {
            let s = strings(lang);
            let items = [
                s.tab_dashboard,
                s.tab_settings,
                s.nav_master_panel,
                s.tab_help,
            ];
            for i in 0..items.len() {
                for j in (i + 1)..items.len() {
                    assert_ne!(
                        items[i],
                        items[j],
                        "{} gives two screens the same nav label",
                        lang.code()
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Dashboard labels.
//
// A second table rather than more fields on `Strings` on purpose: `Strings` is
// nine literal blocks that every screen edits, and appending forty fields to it
// means touching all nine in nine places at once. This table is one block per
// language, added and reviewed as a unit, and it never collides with work on
// the other screens.
// ---------------------------------------------------------------------------

/// Every word the Dashboard screen puts on the page that is not already in
/// `Strings`.
#[derive(Clone, Copy)]
pub struct DashLabels {
    pub overview_title: &'static str,
    pub live_telemetry: &'static str,
    pub perf_title: &'static str,
    pub perf_sub: &'static str,
    /// Shown wherever a figure needs history the panel has not gathered yet.
    /// It is never a zero, because zero would be a claim.
    pub collecting: &'static str,
    pub stat_average: &'static str,
    pub stat_peak: &'static str,
    pub stat_gpu_errors: &'static str,
    pub gpu_integrity_warning: &'static str,
    pub stat_uptime: &'static str,
    pub hw_title: &'static str,
    pub hw_sub: &'static str,
    pub hw_unit_size: &'static str,
    /// Caption under the ring when it is showing the work-group load. That is
    /// what the ring falls back to on a machine whose GPU publishes no
    /// temperature, so the caption always names what is actually being shown.
    pub gauge_load: &'static str,
    pub gauge_threads: &'static str,
    /// Caption under the ring when the worker really did read a sensor.
    pub gauge_temp: &'static str,
    /// Said in words on the Hardware card when the ring stops being a
    /// thermometer, because a changed caption alone leaves an operator reading
    /// a work-group percentage as though it were a temperature.
    pub temp_no_sensor: &'static str,
    pub guard_thermal: &'static str,
    pub guard_restart: &'static str,
    pub guard_oom: &'static str,
    pub guard_profit: &'static str,
    pub limit_off: &'static str,
    pub events_title: &'static str,
    pub events_empty: &'static str,
    pub control_title: &'static str,
    pub control_sub: &'static str,
    pub control_locked: &'static str,
    pub btn_stop_safely: &'static str,
    pub btn_auto_tune: &'static str,
    pub btn_worker_log: &'static str,
    pub btn_hide_log: &'static str,
    pub btn_cancel: &'static str,
    pub btn_busy: &'static str,
    pub btn_restore: &'static str,
    pub pool_title: &'static str,
    pub pool_sub: &'static str,
    pub pool_none: &'static str,
    pub network_share: &'static str,
    /// The honest filler for a slot the mockup fills with a number this build
    /// has no source for.
    pub not_measured: &'static str,
    /// Names the one half of "net per day" that is still measured when no HAC
    /// price is configured: the power bill.
    pub net_cost_only: &'static str,
    /// Why the net figure is a dash, and what makes it a number again. An
    /// operator who sees a blank where money used to be needs the remedy, not
    /// just the blank.
    pub net_price_unset: &'static str,
    pub node_not_probed: &'static str,
    pub telemetry_never: &'static str,
    /// "vs {} average", the window name goes in the placeholder.
    pub vs_average: &'static str,
    /// "worker telemetry {} old".
    pub telemetry_age: &'static str,
    /// "{} / {} retries".
    pub retries: &'static str,
    pub ev_success: &'static str,
    pub ev_failure: &'static str,
    pub ev_gpu: &'static str,
    pub ev_paused: &'static str,
    pub ev_resumed: &'static str,
    pub ev_notice: &'static str,
}

impl DashLabels {
    pub fn vs_average_display(&self, window: &str) -> String {
        apply_format_template(self.vs_average, &[window.to_string()])
    }

    pub fn telemetry_age_display(&self, age: &str) -> String {
        apply_format_template(self.telemetry_age, &[age.to_string()])
    }

    pub fn retries_display(&self, spent: u8, budget: u8) -> String {
        apply_format_template(self.retries, &[spent.to_string(), budget.to_string()])
    }
}

pub fn dash_labels(lang: Lang) -> DashLabels {
    match lang {
        Lang::En => DashLabels {
            overview_title: "Mining Overview",
            live_telemetry: "Live worker telemetry",
            perf_title: "Mining Performance",
            perf_sub: "Hash rate this panel has measured from the worker",
            collecting: "Collecting samples",
            stat_average: "Average",
            stat_peak: "Peak",
            stat_gpu_errors: "GPU errors",
            gpu_integrity_warning: "GPU verification failed. To use the CPU only, stop mining, choose No GPU and at least one CPU thread, then press Start.",
            stat_uptime: "Uptime",
            hw_title: "Hardware & Safety",
            hw_sub: "Device limits are enforced by the worker",
            hw_unit_size: "Unit size",
            gauge_load: "WORK GROUPS",
            gauge_threads: "CPU THREADS",
            gauge_temp: "GPU TEMP",
            temp_no_sensor: "No temperature sensor answered",
            guard_thermal: "Thermal guard",
            guard_restart: "Auto-restart",
            guard_oom: "OOM fallback",
            guard_profit: "Profit pause",
            limit_off: "Off",
            events_title: "Recent Worker Events",
            events_empty: "The worker has printed nothing yet",
            control_title: "Mining Control",
            control_sub: "Safe start, stop and recovery controls",
            control_locked: "Settings stay locked while the worker, the OpenCL check or Auto Tune is running.",
            btn_stop_safely: "■ Stop Mining Safely",
            btn_auto_tune: "Run Auto Tune",
            btn_worker_log: "Worker log",
            btn_hide_log: "Hide worker log",
            btn_cancel: "Cancel",
            btn_busy: "Working...",
            btn_restore: "Retry settings restore",
            pool_title: "Pool Earnings",
            pool_sub: "Reported by the connected payout pool",
            pool_none: "No payout pool is connected.",
            network_share: "Network share",
            not_measured: "Not measured by this panel",
            net_cost_only: "Power cost",
            net_price_unset: "Set the HAC price in Settings",
            node_not_probed: "node height not probed",
            telemetry_never: "no worker telemetry yet",
            vs_average: "vs {} average",
            telemetry_age: "worker telemetry {} old",
            retries: "{} / {} retries",
            ev_success: "Block accepted",
            ev_failure: "Worker error",
            ev_gpu: "GPU error",
            ev_paused: "Mining paused",
            ev_resumed: "Mining resumed",
            ev_notice: "Worker notice",
        },
        Lang::El => DashLabels {
            overview_title: "Επισκόπηση εξόρυξης",
            live_telemetry: "Ζωντανή τηλεμετρία worker",
            perf_title: "Απόδοση εξόρυξης",
            perf_sub: "Hashrate που έχει μετρήσει αυτό το panel από τον worker",
            collecting: "Συλλογή δειγμάτων",
            stat_average: "Μέσος όρος",
            stat_peak: "Μέγιστο",
            stat_gpu_errors: "Σφάλματα GPU",
            gpu_integrity_warning: "Ο έλεγχος της GPU απέτυχε. Για εξόρυξη μόνο με CPU, σταμάτησε την εξόρυξη, επίλεξε «Χωρίς GPU» και τουλάχιστον ένα νήμα CPU και πάτησε «Έναρξη».",
            stat_uptime: "Χρόνος λειτουργίας",
            hw_title: "Υλικό & ασφάλεια",
            hw_sub: "Τα όρια της συσκευής τα επιβάλλει ο worker",
            hw_unit_size: "Unit size",
            gauge_load: "WORK GROUPS",
            gauge_threads: "ΝΗΜΑΤΑ CPU",
            gauge_temp: "ΘΕΡΜ. GPU",
            temp_no_sensor: "Κανένας αισθητήρας θερμοκρασίας δεν απάντησε",
            guard_thermal: "Θερμική προστασία",
            guard_restart: "Αυτόματη επανεκκίνηση",
            guard_oom: "Εφεδρεία OOM",
            guard_profit: "Παύση κέρδους",
            limit_off: "Ανενεργό",
            events_title: "Πρόσφατα συμβάντα worker",
            events_empty: "Ο worker δεν έχει τυπώσει ακόμα τίποτα",
            control_title: "Έλεγχος εξόρυξης",
            control_sub: "Ασφαλής εκκίνηση, διακοπή και ανάκτηση",
            control_locked: "Οι ρυθμίσεις μένουν κλειδωμένες όσο τρέχει ο worker, ο έλεγχος OpenCL ή το Auto Tune.",
            btn_stop_safely: "■ Ασφαλής διακοπή",
            btn_auto_tune: "Εκτέλεση Auto Tune",
            btn_worker_log: "Καταγραφή worker",
            btn_hide_log: "Απόκρυψη καταγραφής",
            btn_cancel: "Ακύρωση",
            btn_busy: "Σε εξέλιξη...",
            btn_restore: "Επανάληψη επαναφοράς ρυθμίσεων",
            pool_title: "Έσοδα από το pool",
            pool_sub: "Όπως τα αναφέρει το συνδεδεμένο pool πληρωμών",
            pool_none: "Δεν είναι συνδεδεμένο pool πληρωμών.",
            network_share: "Μερίδιο δικτύου",
            not_measured: "Δεν μετριέται από αυτό το panel",
            net_cost_only: "Κόστος ρεύματος",
            net_price_unset: "Ορίστε την τιμή HAC στις Ρυθμίσεις",
            node_not_probed: "το ύψος κόμβου δεν ελέγχθηκε",
            telemetry_never: "καμία τηλεμετρία worker ακόμα",
            vs_average: "έναντι μέσου όρου {}",
            telemetry_age: "τηλεμετρία worker πριν {}",
            retries: "{} / {} προσπάθειες",
            ev_success: "Το μπλοκ έγινε δεκτό",
            ev_failure: "Σφάλμα worker",
            ev_gpu: "Σφάλμα GPU",
            ev_paused: "Παύση εξόρυξης",
            ev_resumed: "Συνέχιση εξόρυξης",
            ev_notice: "Ειδοποίηση worker",
        },
        Lang::Tr => DashLabels {
            overview_title: "Madencilik Özeti",
            live_telemetry: "Canlı worker telemetrisi",
            perf_title: "Madencilik Performansı",
            perf_sub: "Bu panelin worker'dan ölçtüğü hashrate",
            collecting: "Örnekler toplanıyor",
            stat_average: "Ortalama",
            stat_peak: "Zirve",
            stat_gpu_errors: "GPU hataları",
            gpu_integrity_warning: "GPU doğrulaması başarısız oldu. Yalnızca CPU kullanmak için madenciliği durdurun, GPU yok ve en az bir CPU iş parçacığı seçin ve Başlat'a basın.",
            stat_uptime: "Çalışma süresi",
            hw_title: "Donanım ve Güvenlik",
            hw_sub: "Cihaz sınırlarını worker uygular",
            hw_unit_size: "Unit size",
            gauge_load: "WORK GROUPS",
            gauge_threads: "CPU İŞ PARÇACIKLARI",
            gauge_temp: "GPU SICAKLIĞI",
            temp_no_sensor: "Hiçbir sıcaklık sensörü yanıt vermedi",
            guard_thermal: "Termal koruma",
            guard_restart: "Otomatik yeniden başlatma",
            guard_oom: "OOM yedeği",
            guard_profit: "Kar duraklatma",
            limit_off: "Kapalı",
            events_title: "Son Worker Olayları",
            events_empty: "Worker henüz hiçbir şey yazmadı",
            control_title: "Madencilik Kontrolü",
            control_sub: "Güvenli başlatma, durdurma ve kurtarma",
            control_locked: "Worker, OpenCL kontrolü veya Auto Tune çalışırken ayarlar kilitli kalır.",
            btn_stop_safely: "■ Güvenli Durdur",
            btn_auto_tune: "Auto Tune Çalıştır",
            btn_worker_log: "Worker günlüğü",
            btn_hide_log: "Günlüğü gizle",
            btn_cancel: "İptal",
            btn_busy: "Çalışıyor...",
            btn_restore: "Ayar geri yüklemeyi tekrar dene",
            pool_title: "Havuz Kazançları",
            pool_sub: "Bağlı ödeme havuzunun bildirdiği",
            pool_none: "Bağlı bir ödeme havuzu yok.",
            network_share: "Ağ payı",
            not_measured: "Bu panel tarafından ölçülmüyor",
            net_cost_only: "Elektrik maliyeti",
            net_price_unset: "Ayarlar bölümünde HAC fiyatını girin",
            node_not_probed: "düğüm yüksekliği sorulmadı",
            telemetry_never: "henüz worker telemetrisi yok",
            vs_average: "{} ortalamasına göre",
            telemetry_age: "worker telemetrisi {} önce",
            retries: "{} / {} deneme",
            ev_success: "Blok kabul edildi",
            ev_failure: "Worker hatası",
            ev_gpu: "GPU hatası",
            ev_paused: "Madencilik duraklatıldı",
            ev_resumed: "Madencilik devam ediyor",
            ev_notice: "Worker bildirimi",
        },
        Lang::Zh => DashLabels {
            overview_title: "挖矿总览",
            live_telemetry: "实时矿工遥测",
            perf_title: "挖矿性能",
            perf_sub: "本面板从矿工采样得到的算力",
            collecting: "正在采集样本",
            stat_average: "平均",
            stat_peak: "峰值",
            stat_gpu_errors: "GPU 错误",
            gpu_integrity_warning: "GPU 验证失败。要仅使用 CPU，请停止挖矿，选择“无 GPU”和至少一个 CPU 线程，然后点击“开始”。",
            stat_uptime: "运行时长",
            hw_title: "硬件与安全",
            hw_sub: "设备限制由矿工执行",
            hw_unit_size: "单元大小",
            gauge_load: "工作组",
            gauge_threads: "CPU 线程",
            gauge_temp: "GPU 温度",
            temp_no_sensor: "没有温度传感器响应",
            guard_thermal: "温度保护",
            guard_restart: "自动重启",
            guard_oom: "显存回退",
            guard_profit: "亏损暂停",
            limit_off: "关闭",
            events_title: "最近矿工事件",
            events_empty: "矿工尚未输出任何内容",
            control_title: "挖矿控制",
            control_sub: "安全启动、停止与恢复",
            control_locked: "矿工、OpenCL 检测或自动调优运行时，设置保持锁定。",
            btn_stop_safely: "■ 安全停止",
            btn_auto_tune: "运行自动调优",
            btn_worker_log: "矿工日志",
            btn_hide_log: "隐藏日志",
            btn_cancel: "取消",
            btn_busy: "处理中...",
            btn_restore: "重试恢复设置",
            pool_title: "矿池收益",
            pool_sub: "由已连接的支付矿池报告",
            pool_none: "未连接支付矿池。",
            network_share: "全网占比",
            not_measured: "本面板不测量此项",
            net_cost_only: "电费",
            net_price_unset: "请在设置中填写 HAC 价格",
            node_not_probed: "未查询节点高度",
            telemetry_never: "尚无矿工遥测",
            vs_average: "对比 {} 平均",
            telemetry_age: "矿工遥测 {} 前",
            retries: "{} / {} 次重试",
            ev_success: "区块被接受",
            ev_failure: "矿工错误",
            ev_gpu: "GPU 错误",
            ev_paused: "挖矿已暂停",
            ev_resumed: "挖矿已恢复",
            ev_notice: "矿工通知",
        },
        Lang::Ja => DashLabels {
            overview_title: "マイニング概要",
            live_telemetry: "ワーカーのライブ計測",
            perf_title: "マイニング性能",
            perf_sub: "このパネルがワーカーから測定したハッシュレート",
            collecting: "サンプル収集中",
            stat_average: "平均",
            stat_peak: "ピーク",
            stat_gpu_errors: "GPU エラー",
            gpu_integrity_warning: "GPU の検証に失敗しました。CPU のみを使うには、マイニングを停止し、「GPU なし」と 1 つ以上の CPU スレッドを選んでから「開始」を押してください。",
            stat_uptime: "稼働時間",
            hw_title: "ハードウェアと安全",
            hw_sub: "デバイスの上限はワーカーが適用します",
            hw_unit_size: "ユニットサイズ",
            gauge_load: "ワークグループ",
            gauge_threads: "CPU スレッド",
            gauge_temp: "GPU 温度",
            temp_no_sensor: "温度センサーの応答がありません",
            guard_thermal: "温度保護",
            guard_restart: "自動再起動",
            guard_oom: "OOM フォールバック",
            guard_profit: "採算停止",
            limit_off: "オフ",
            events_title: "最近のワーカーイベント",
            events_empty: "ワーカーはまだ何も出力していません",
            control_title: "マイニング制御",
            control_sub: "安全な開始、停止、復旧",
            control_locked: "ワーカー、OpenCL 確認、Auto Tune の実行中は設定がロックされます。",
            btn_stop_safely: "■ 安全に停止",
            btn_auto_tune: "Auto Tune を実行",
            btn_worker_log: "ワーカーログ",
            btn_hide_log: "ログを隠す",
            btn_cancel: "キャンセル",
            btn_busy: "処理中...",
            btn_restore: "設定復元を再試行",
            pool_title: "プール収益",
            pool_sub: "接続中の支払いプールの報告",
            pool_none: "支払いプールに接続していません。",
            network_share: "ネットワーク占有率",
            not_measured: "このパネルでは測定していません",
            net_cost_only: "電気代",
            net_price_unset: "設定で HAC 価格を入力してください",
            node_not_probed: "ノード高さは未確認",
            telemetry_never: "ワーカー計測はまだありません",
            vs_average: "{} 平均との比較",
            telemetry_age: "ワーカー計測 {} 前",
            retries: "{} / {} 回の再試行",
            ev_success: "ブロックが承認されました",
            ev_failure: "ワーカーエラー",
            ev_gpu: "GPU エラー",
            ev_paused: "マイニング一時停止",
            ev_resumed: "マイニング再開",
            ev_notice: "ワーカー通知",
        },
        Lang::Es => DashLabels {
            overview_title: "Resumen de minería",
            live_telemetry: "Telemetría en vivo del worker",
            perf_title: "Rendimiento de minería",
            perf_sub: "Hashrate que este panel ha medido desde el worker",
            collecting: "Recogiendo muestras",
            stat_average: "Media",
            stat_peak: "Pico",
            stat_gpu_errors: "Errores de GPU",
            gpu_integrity_warning: "Falló la verificación de la GPU. Para usar solo la CPU, detén la minería, selecciona Sin GPU y al menos un hilo de CPU y pulsa Iniciar.",
            stat_uptime: "Tiempo activo",
            hw_title: "Hardware y seguridad",
            hw_sub: "Los límites del dispositivo los aplica el worker",
            hw_unit_size: "Unit size",
            gauge_load: "WORK GROUPS",
            gauge_threads: "HILOS DE CPU",
            gauge_temp: "TEMP. GPU",
            temp_no_sensor: "Ningún sensor de temperatura respondió",
            guard_thermal: "Protección térmica",
            guard_restart: "Reinicio automático",
            guard_oom: "Respaldo OOM",
            guard_profit: "Pausa por rentabilidad",
            limit_off: "Desactivado",
            events_title: "Eventos recientes del worker",
            events_empty: "El worker aún no ha impreso nada",
            control_title: "Control de minería",
            control_sub: "Inicio, parada y recuperación seguros",
            control_locked: "Los ajustes quedan bloqueados mientras el worker, la comprobación OpenCL o Auto Tune están activos.",
            btn_stop_safely: "■ Detener con seguridad",
            btn_auto_tune: "Ejecutar Auto Tune",
            btn_worker_log: "Registro del worker",
            btn_hide_log: "Ocultar registro",
            btn_cancel: "Cancelar",
            btn_busy: "Trabajando...",
            btn_restore: "Reintentar restauración de ajustes",
            pool_title: "Ganancias del pool",
            pool_sub: "Informado por el pool de pagos conectado",
            pool_none: "No hay pool de pagos conectado.",
            network_share: "Cuota de red",
            not_measured: "Este panel no lo mide",
            net_cost_only: "Coste eléctrico",
            net_price_unset: "Fija el precio de HAC en Ajustes",
            node_not_probed: "altura del nodo sin consultar",
            telemetry_never: "aún no hay telemetría del worker",
            vs_average: "frente a la media de {}",
            telemetry_age: "telemetría del worker de hace {}",
            retries: "{} / {} reintentos",
            ev_success: "Bloque aceptado",
            ev_failure: "Error del worker",
            ev_gpu: "Error de GPU",
            ev_paused: "Minería pausada",
            ev_resumed: "Minería reanudada",
            ev_notice: "Aviso del worker",
        },
        Lang::Fr => DashLabels {
            overview_title: "Vue d'ensemble du minage",
            live_telemetry: "Télémétrie en direct du worker",
            perf_title: "Performance de minage",
            perf_sub: "Hashrate mesuré par ce panneau depuis le worker",
            collecting: "Collecte des échantillons",
            stat_average: "Moyenne",
            stat_peak: "Pic",
            stat_gpu_errors: "Erreurs GPU",
            gpu_integrity_warning: "Échec de la vérification du GPU. Pour utiliser uniquement le CPU, arrêtez le minage, choisissez Sans GPU et au moins un fil CPU, puis appuyez sur Démarrer.",
            stat_uptime: "Durée de fonctionnement",
            hw_title: "Matériel et sécurité",
            hw_sub: "Les limites de l'appareil sont appliquées par le worker",
            hw_unit_size: "Unit size",
            gauge_load: "WORK GROUPS",
            gauge_threads: "THREADS CPU",
            gauge_temp: "TEMP. GPU",
            temp_no_sensor: "Aucun capteur de température n'a répondu",
            guard_thermal: "Protection thermique",
            guard_restart: "Redémarrage automatique",
            guard_oom: "Repli OOM",
            guard_profit: "Pause rentabilité",
            limit_off: "Désactivé",
            events_title: "Événements récents du worker",
            events_empty: "Le worker n'a encore rien affiché",
            control_title: "Contrôle du minage",
            control_sub: "Démarrage, arrêt et reprise sûrs",
            control_locked: "Les réglages restent verrouillés pendant le worker, la vérification OpenCL ou Auto Tune.",
            btn_stop_safely: "■ Arrêter en sécurité",
            btn_auto_tune: "Lancer Auto Tune",
            btn_worker_log: "Journal du worker",
            btn_hide_log: "Masquer le journal",
            btn_cancel: "Annuler",
            btn_busy: "En cours...",
            btn_restore: "Réessayer la restauration",
            pool_title: "Gains du pool",
            pool_sub: "Communiqué par le pool de paiement connecté",
            pool_none: "Aucun pool de paiement connecté.",
            network_share: "Part du réseau",
            not_measured: "Non mesuré par ce panneau",
            net_cost_only: "Coût électrique",
            net_price_unset: "Renseignez le prix du HAC dans Réglages",
            node_not_probed: "hauteur du noeud non vérifiée",
            telemetry_never: "aucune télémétrie du worker",
            vs_average: "vs moyenne {}",
            telemetry_age: "télémétrie du worker il y a {}",
            retries: "{} / {} tentatives",
            ev_success: "Bloc accepté",
            ev_failure: "Erreur du worker",
            ev_gpu: "Erreur GPU",
            ev_paused: "Minage en pause",
            ev_resumed: "Minage repris",
            ev_notice: "Avis du worker",
        },
        Lang::Th => DashLabels {
            overview_title: "ภาพรวมการขุด",
            live_telemetry: "ข้อมูลสดจากตัวขุด",
            perf_title: "ประสิทธิภาพการขุด",
            perf_sub: "แฮชเรทที่แผงนี้วัดได้จากตัวขุด",
            collecting: "กำลังเก็บตัวอย่าง",
            stat_average: "เฉลี่ย",
            stat_peak: "สูงสุด",
            stat_gpu_errors: "ข้อผิดพลาด GPU",
            gpu_integrity_warning: "การตรวจสอบ GPU ล้มเหลว หากต้องการใช้ CPU เท่านั้น ให้หยุดขุด เลือก ไม่มี GPU และเลือก CPU อย่างน้อย 1 เธรด จากนั้นกด เริ่ม",
            stat_uptime: "เวลาทำงาน",
            hw_title: "ฮาร์ดแวร์และความปลอดภัย",
            hw_sub: "ขีดจำกัดอุปกรณ์บังคับใช้โดยตัวขุด",
            hw_unit_size: "Unit size",
            gauge_load: "WORK GROUPS",
            gauge_threads: "เธรด CPU",
            gauge_temp: "อุณหภูมิ GPU",
            temp_no_sensor: "ไม่มีเซ็นเซอร์อุณหภูมิตอบสนอง",
            guard_thermal: "ป้องกันความร้อน",
            guard_restart: "รีสตาร์ทอัตโนมัติ",
            guard_oom: "สำรอง OOM",
            guard_profit: "หยุดเมื่อขาดทุน",
            limit_off: "ปิด",
            events_title: "เหตุการณ์ล่าสุดของตัวขุด",
            events_empty: "ตัวขุดยังไม่ได้แสดงข้อความใด",
            control_title: "ควบคุมการขุด",
            control_sub: "เริ่ม หยุด และกู้คืนอย่างปลอดภัย",
            control_locked: "การตั้งค่าจะถูกล็อกขณะตัวขุด การตรวจ OpenCL หรือ Auto Tune ทำงาน",
            btn_stop_safely: "■ หยุดอย่างปลอดภัย",
            btn_auto_tune: "เรียกใช้ Auto Tune",
            btn_worker_log: "บันทึกตัวขุด",
            btn_hide_log: "ซ่อนบันทึก",
            btn_cancel: "ยกเลิก",
            btn_busy: "กำลังทำงาน...",
            btn_restore: "ลองกู้คืนการตั้งค่าอีกครั้ง",
            pool_title: "รายได้จากพูล",
            pool_sub: "รายงานโดยพูลจ่ายเงินที่เชื่อมต่ออยู่",
            pool_none: "ไม่ได้เชื่อมต่อพูลจ่ายเงิน",
            network_share: "ส่วนแบ่งเครือข่าย",
            not_measured: "แผงนี้ไม่ได้วัดค่านี้",
            net_cost_only: "ค่าไฟ",
            net_price_unset: "ตั้งราคา HAC ในการตั้งค่า",
            node_not_probed: "ยังไม่ได้ตรวจความสูงโหนด",
            telemetry_never: "ยังไม่มีข้อมูลจากตัวขุด",
            vs_average: "เทียบค่าเฉลี่ย {}",
            telemetry_age: "ข้อมูลตัวขุดเมื่อ {} ที่แล้ว",
            retries: "ลองใหม่ {} / {} ครั้ง",
            ev_success: "บล็อกได้รับการยอมรับ",
            ev_failure: "ข้อผิดพลาดตัวขุด",
            ev_gpu: "ข้อผิดพลาด GPU",
            ev_paused: "หยุดขุดชั่วคราว",
            ev_resumed: "กลับมาขุดต่อ",
            ev_notice: "ประกาศจากตัวขุด",
        },
        Lang::Ru => DashLabels {
            overview_title: "Обзор майнинга",
            live_telemetry: "Живая телеметрия воркера",
            perf_title: "Производительность майнинга",
            perf_sub: "Хешрейт, измеренный этой панелью по данным воркера",
            collecting: "Сбор образцов",
            stat_average: "Среднее",
            stat_peak: "Пик",
            stat_gpu_errors: "Ошибки GPU",
            gpu_integrity_warning: "Проверка GPU не пройдена. Для работы только на CPU остановите майнинг, выберите «Без GPU» и хотя бы один поток CPU, затем нажмите «Старт».",
            stat_uptime: "Время работы",
            hw_title: "Оборудование и защита",
            hw_sub: "Лимиты устройства применяет воркер",
            hw_unit_size: "Unit size",
            gauge_load: "WORK GROUPS",
            gauge_threads: "ПОТОКИ CPU",
            gauge_temp: "ТЕМП. GPU",
            temp_no_sensor: "Ни один датчик температуры не ответил",
            guard_thermal: "Тепловая защита",
            guard_restart: "Автоперезапуск",
            guard_oom: "Откат при OOM",
            guard_profit: "Пауза по прибыли",
            limit_off: "Выкл.",
            events_title: "Последние события воркера",
            events_empty: "Воркер пока ничего не вывел",
            control_title: "Управление майнингом",
            control_sub: "Безопасный запуск, остановка и восстановление",
            control_locked: "Настройки заблокированы, пока работают воркер, проверка OpenCL или Auto Tune.",
            btn_stop_safely: "■ Безопасная остановка",
            btn_auto_tune: "Запустить Auto Tune",
            btn_worker_log: "Журнал воркера",
            btn_hide_log: "Скрыть журнал",
            btn_cancel: "Отмена",
            btn_busy: "Выполняется...",
            btn_restore: "Повторить восстановление настроек",
            pool_title: "Выплаты пула",
            pool_sub: "По данным подключенного пула выплат",
            pool_none: "Пул выплат не подключен.",
            network_share: "Доля сети",
            not_measured: "Эта панель этого не измеряет",
            net_cost_only: "Стоимость электричества",
            net_price_unset: "Укажите цену HAC в настройках",
            node_not_probed: "высота узла не запрошена",
            telemetry_never: "телеметрии воркера еще нет",
            vs_average: "к среднему за {}",
            telemetry_age: "телеметрия воркера {} назад",
            retries: "{} / {} попыток",
            ev_success: "Блок принят",
            ev_failure: "Ошибка воркера",
            ev_gpu: "Ошибка GPU",
            ev_paused: "Майнинг приостановлен",
            ev_resumed: "Майнинг возобновлен",
            ev_notice: "Уведомление воркера",
        },
    }
}

#[cfg(test)]
mod dash_label_tests {
    use super::*;

    /// Every label the Dashboard draws, in one list, so a language that ships a
    /// blank cannot ship a blank card.
    fn all(d: &DashLabels) -> [&'static str; 52] {
        [
            d.overview_title,
            d.live_telemetry,
            d.perf_title,
            d.perf_sub,
            d.collecting,
            d.stat_average,
            d.stat_peak,
            d.stat_gpu_errors,
            d.gpu_integrity_warning,
            d.stat_uptime,
            d.hw_title,
            d.hw_sub,
            d.hw_unit_size,
            d.gauge_load,
            d.gauge_threads,
            d.gauge_temp,
            d.temp_no_sensor,
            d.guard_thermal,
            d.guard_restart,
            d.guard_oom,
            d.guard_profit,
            d.limit_off,
            d.events_title,
            d.events_empty,
            d.control_title,
            d.control_sub,
            d.control_locked,
            d.btn_stop_safely,
            d.btn_auto_tune,
            d.btn_worker_log,
            d.btn_hide_log,
            d.btn_cancel,
            d.btn_busy,
            d.btn_restore,
            d.pool_title,
            d.pool_sub,
            d.pool_none,
            d.network_share,
            d.not_measured,
            d.net_cost_only,
            d.net_price_unset,
            d.node_not_probed,
            d.telemetry_never,
            d.vs_average,
            d.telemetry_age,
            d.retries,
            d.ev_success,
            d.ev_failure,
            d.ev_gpu,
            d.ev_paused,
            d.ev_resumed,
            d.ev_notice,
        ]
    }

    #[test]
    fn the_dashboard_table_covers_exactly_the_languages_the_panel_ships() {
        // Asserted rather than assumed: a language added to `Lang::ALL` without
        // a block here would be a compile error in `dash_labels`, and this test
        // is what makes the count itself visible if that list ever changes.
        assert_eq!(Lang::ALL.len(), 9, "the panel ships nine languages");
        for lang in Lang::ALL {
            // Panics if a language has no arm; the match is exhaustive today.
            let _ = dash_labels(lang);
        }
    }

    #[test]
    fn every_gpu_warning_names_the_available_cpu_only_choice() {
        for lang in Lang::ALL {
            let warning = dash_labels(lang).gpu_integrity_warning;
            assert!(warning.contains(strings(lang).no_gpu), "{}", lang.code());
            assert!(warning.contains("CPU"), "{}", lang.code());
        }
    }

    #[test]
    fn no_language_leaves_a_dashboard_label_blank() {
        for lang in Lang::ALL {
            let d = dash_labels(lang);
            for text in all(&d) {
                assert!(
                    !text.trim().is_empty(),
                    "{} left a dashboard label blank",
                    lang.code()
                );
                assert!(
                    !text.contains('\u{2014}'),
                    "{} uses an em dash in a dashboard label: {text}",
                    lang.code()
                );
            }
        }
    }

    #[test]
    fn every_language_can_say_that_no_sensor_answered() {
        // The Hardware card ring becomes a work-group gauge on a machine with
        // no sensor. The sentence that says so is the only thing keeping that
        // from reading as a temperature, so a language shipping it blank, or
        // shipping the caption again by copy and paste, would ship the silence
        // back. The count is asserted, not assumed: nine blocks, nine lines.
        assert_eq!(Lang::ALL.len(), 9, "the panel ships nine languages");
        let mut seen = 0;
        for lang in Lang::ALL {
            let d = dash_labels(lang);
            let line = d.temp_no_sensor;
            assert!(
                !line.trim().is_empty(),
                "{} says nothing when no sensor answered",
                lang.code()
            );
            assert_ne!(
                line,
                d.gauge_temp,
                "{} repeats the ring caption instead of saying it",
                lang.code()
            );
            assert!(
                !line.contains('\n'),
                "{} needs more than the one line the card has room for",
                lang.code()
            );
            seen += 1;
        }
        assert_eq!(seen, Lang::ALL.len());
    }

    #[test]
    fn every_language_can_say_why_the_net_figure_is_blank() {
        // With no HAC price configured the Net per day card stops showing a
        // number, because the number would be a loss the rig is not making. The
        // blank is only honest if the card also says what fills it back in, so a
        // language shipping that line empty ships back a card that looks broken.
        // Nine blocks, nine lines, asserted rather than assumed.
        assert_eq!(Lang::ALL.len(), 9, "the panel ships nine languages");
        let mut seen = 0;
        for lang in Lang::ALL {
            let d = dash_labels(lang);
            assert!(
                !d.net_price_unset.trim().is_empty(),
                "{} does not say how to make the money figures real",
                lang.code()
            );
            assert!(
                d.net_price_unset.contains("HAC"),
                "{} must name the HAC price as the thing to set",
                lang.code()
            );
            assert!(
                !d.net_cost_only.trim().is_empty(),
                "{} does not name the cost it still shows",
                lang.code()
            );
            assert_ne!(
                d.net_cost_only,
                d.net_price_unset,
                "{} uses one line for both facts",
                lang.code()
            );
            seen += 1;
        }
        assert_eq!(seen, Lang::ALL.len());
    }

    #[test]
    fn a_work_group_breakdown_names_only_the_cap_that_actually_bit() {
        // `oom_allowed_work_groups` is a count, not a loss: on a healthy rig it
        // equals the configured count. The caller passes None for a cap that did
        // not bite, and the row must then not name one.
        for lang in Lang::ALL {
            let t = strings(lang);
            let healthy = t.wg_breakdown_display(48, 48, None, None);
            assert!(
                !healthy.contains("OOM"),
                "{} claims an OOM cap on an unclamped rig: {healthy}",
                lang.code()
            );
            assert!(healthy.contains("48"), "{}: {healthy}", lang.code());
            let clamped = t.wg_breakdown_display(24, 48, Some(24), None);
            assert!(
                clamped.contains("24") && clamped.contains("48"),
                "{}: {clamped}",
                lang.code()
            );
        }
    }

    #[test]
    fn the_dashboard_sentences_keep_their_placeholders() {
        for lang in Lang::ALL {
            let d = dash_labels(lang);
            assert_eq!(
                d.vs_average.matches("{}").count(),
                1,
                "{} must place the window name",
                lang.code()
            );
            assert_eq!(
                d.telemetry_age.matches("{}").count(),
                1,
                "{} must place the age",
                lang.code()
            );
            assert_eq!(
                d.retries.matches("{}").count(),
                2,
                "{} must place both the attempts spent and the budget",
                lang.code()
            );
            assert!(d.vs_average_display("1H").contains("1H"));
            assert!(d.telemetry_age_display("4s").contains("4s"));
            let retries = d.retries_display(1, 3);
            assert!(retries.contains('1') && retries.contains('3'), "{retries}");
        }
    }

    #[test]
    fn the_six_worker_event_headings_stay_distinct_in_every_language() {
        // Two event kinds sharing a heading is a feed where a GPU failure and a
        // routine notice look the same.
        for lang in Lang::ALL {
            let d = dash_labels(lang);
            let kinds = [
                d.ev_success,
                d.ev_failure,
                d.ev_gpu,
                d.ev_paused,
                d.ev_resumed,
                d.ev_notice,
            ];
            for i in 0..kinds.len() {
                for j in (i + 1)..kinds.len() {
                    assert_ne!(
                        kinds[i],
                        kinds[j],
                        "{} gives two worker event kinds the same heading",
                        lang.code()
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Master Panel and Help.
//
// A separate table, appended rather than folded into `Strings`, for the same
// reason `DashLabels` is: three screens are being rebuilt at once and a shared
// struct is a shared edit. Nine languages, asserted below rather than assumed.
// ---------------------------------------------------------------------------

/// Which language the panel is drawing in this frame.
///
/// `FleetState::show_master` is called from the frame loop with a `Ui` and the
/// local stats snapshot and nothing else, and its call site is in a file this
/// change must not touch, so it cannot be handed a `Lang`. The frame loop
/// records the language here before any screen is drawn; the fleet screen then
/// reads exactly what the rest of the frame is using. Relaxed ordering is
/// enough: one writer, one reader, same thread, and a one-frame-old language
/// would only ever be the value the user just chose.
static ACTIVE_LANG: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn note_active_lang(lang: Lang) {
    let index = Lang::ALL
        .iter()
        .position(|candidate| *candidate == lang)
        .unwrap_or(0) as u8;
    ACTIVE_LANG.store(index, std::sync::atomic::Ordering::Relaxed);
}

pub fn active_lang() -> Lang {
    let index = ACTIVE_LANG.load(std::sync::atomic::Ordering::Relaxed) as usize;
    Lang::ALL[index % Lang::ALL.len()]
}

#[derive(Clone, Copy)]
pub struct PanelLabels {
    // -- Master Panel --------------------------------------------------------
    pub master_title: &'static str,
    pub master_sub: &'static str,
    /// Drawn uppercase in the page header. It is a promise about this screen:
    /// the fleet endpoint can be read and never written.
    pub read_only: &'static str,
    pub polling: &'static str,
    pub kpi_hashrate: &'static str,
    pub kpi_workers: &'static str,
    pub kpi_power: &'static str,
    pub kpi_hac_day: &'static str,
    pub col_worker: &'static str,
    pub col_hashrate: &'static str,
    pub col_hac_day: &'static str,
    pub col_power: &'static str,
    pub col_height: &'static str,
    pub this_pc: &'static str,
    pub state_offline: &'static str,
    pub state_waiting: &'static str,
    /// The local row when the worker is not running. Not "offline": the machine
    /// is right here, it is simply not mining.
    pub state_idle: &'static str,
    pub lan_warning: &'static str,
    pub manage_title: &'static str,
    pub manage_sub: &'static str,
    pub manage_hint: &'static str,
    pub field_name: &'static str,
    pub field_address: &'static str,
    pub field_token: &'static str,
    pub btn_add_miner: &'static str,
    pub btn_remove: &'static str,
    pub no_peers: &'static str,
    pub share_title: &'static str,
    pub share_sub: &'static str,
    pub share_enable: &'static str,
    pub share_port: &'static str,
    pub share_token: &'static str,
    pub btn_copy: &'static str,
    pub btn_new_token: &'static str,
    /// "{}" is the port this panel is listening on.
    pub share_hint: &'static str,
    pub share_warning: &'static str,
    pub share_active: &'static str,
    // -- Help ----------------------------------------------------------------
    pub help_sub: &'static str,
    pub help_paths_title: &'static str,
    pub help_paths_sub: &'static str,
    pub help_notes_title: &'static str,
    pub help_notes_sub: &'static str,
    pub help_hacd_cpu_note: &'static str,
    pub help_reference_sub: &'static str,
}

impl PanelLabels {
    pub fn share_hint_display(&self, port: u16) -> String {
        apply_format_template(self.share_hint, &[port.to_string()])
    }
}

pub fn panel_labels(lang: Lang) -> PanelLabels {
    match lang {
        Lang::En => PanelLabels {
            master_title: "Master Panel",
            master_sub: "Local + LAN / VPS miners",
            read_only: "Read-only fleet",
            polling: "Polling",
            kpi_hashrate: "Total hashrate",
            kpi_workers: "Workers online",
            kpi_power: "Total power",
            kpi_hac_day: "Est. HAC / day",
            col_worker: "Worker",
            col_hashrate: "Hashrate",
            col_hac_day: "HAC/day",
            col_power: "Power",
            col_height: "Height",
            this_pc: "This PC",
            state_offline: "Offline",
            state_waiting: "Waiting for the first reply",
            state_idle: "Not mining",
            lan_warning: "Fleet telemetry uses a token-protected, read-only LAN endpoint. The connection is not encrypted and must never be exposed to the public internet.",
            manage_title: "Manage miners",
            manage_sub: "Add or remove a remote worker",
            manage_hint: "On every remote panel switch LAN sharing on, then enter its address and its token here.",
            field_name: "Miner name",
            field_address: "LAN address",
            field_token: "Access token",
            btn_add_miner: "Add miner",
            btn_remove: "Remove",
            no_peers: "Only this PC is reporting. Add a remote miner to see it in the table.",
            share_title: "LAN sharing",
            share_sub: "Let another panel read this miner",
            share_enable: "Allow this miner to be monitored over LAN",
            share_port: "Port",
            share_token: "Access token",
            btn_copy: "Copy",
            btn_new_token: "New token",
            share_hint: "Add this miner on the other panel as <this-PC-IP>:{} and paste the token.",
            share_warning: "Trusted LAN only: the stats connection is not encrypted. Never expose this port to the internet.",
            share_active: "Read-only LAN endpoint is active",
            help_sub: "How to start, what every option does, and where the files live",
            help_paths_title: "Files and folders",
            help_paths_sub: "Where this panel keeps things",
            help_notes_title: "Before you start",
            help_notes_sub: "Three things worth reading once",
            help_hacd_cpu_note: "HACD mines on the CPU only. OpenCL, CUDA and Auto Tune apply to HAC.",
            help_reference_sub: "Every setting, and what it changes",
        },
        Lang::El => PanelLabels {
            master_title: "Κεντρικός πίνακας",
            master_sub: "Τοπικοί + LAN / VPS miners",
            read_only: "Στόλος μόνο για ανάγνωση",
            polling: "Έλεγχος",
            kpi_hashrate: "Συνολικό hashrate",
            kpi_workers: "Ενεργοί workers",
            kpi_power: "Συνολική ισχύς",
            kpi_hac_day: "Εκτ. HAC / ημέρα",
            col_worker: "Worker",
            col_hashrate: "Hashrate",
            col_hac_day: "HAC/ημέρα",
            col_power: "Ισχύς",
            col_height: "Ύψος",
            this_pc: "Αυτό το PC",
            state_offline: "Εκτός σύνδεσης",
            state_waiting: "Αναμονή πρώτης απάντησης",
            state_idle: "Δεν εξορύσσει",
            lan_warning: "Η τηλεμετρία του στόλου χρησιμοποιεί ένα σημείο LAN μόνο για ανάγνωση, προστατευμένο με token. Η σύνδεση δεν είναι κρυπτογραφημένη και δεν πρέπει ποτέ να εκτεθεί στο δημόσιο internet.",
            manage_title: "Διαχείριση miners",
            manage_sub: "Προσθήκη ή αφαίρεση απομακρυσμένου worker",
            manage_hint: "Σε κάθε απομακρυσμένο panel ενεργοποιήστε τον διαμοιρασμό LAN και μετά δώστε εδώ τη διεύθυνση και το token του.",
            field_name: "Όνομα miner",
            field_address: "Διεύθυνση LAN",
            field_token: "Token πρόσβασης",
            btn_add_miner: "Προσθήκη miner",
            btn_remove: "Αφαίρεση",
            no_peers: "Μόνο αυτό το PC αναφέρει. Προσθέστε έναν απομακρυσμένο miner για να εμφανιστεί στον πίνακα.",
            share_title: "Διαμοιρασμός LAN",
            share_sub: "Επιτρέψτε σε άλλο panel να διαβάζει αυτόν τον miner",
            share_enable: "Να επιτρέπεται η παρακολούθηση αυτού του miner μέσω LAN",
            share_port: "Θύρα",
            share_token: "Token πρόσβασης",
            btn_copy: "Αντιγραφή",
            btn_new_token: "Νέο token",
            share_hint: "Προσθέστε αυτόν τον miner στο άλλο panel ως <IP-αυτού-του-PC>:{} και επικολλήστε το token.",
            share_warning: "Μόνο σε έμπιστο LAN: η σύνδεση στατιστικών δεν είναι κρυπτογραφημένη. Μην εκθέσετε ποτέ αυτή τη θύρα στο internet.",
            share_active: "Το σημείο LAN μόνο για ανάγνωση είναι ενεργό",
            help_sub: "Πώς ξεκινάτε, τι κάνει κάθε επιλογή και πού βρίσκονται τα αρχεία",
            help_paths_title: "Αρχεία και φάκελοι",
            help_paths_sub: "Πού κρατάει τα πράγματα αυτό το panel",
            help_notes_title: "Πριν ξεκινήσετε",
            help_notes_sub: "Τρία πράγματα που αξίζει να διαβάσετε μία φορά",
            help_hacd_cpu_note: "Το HACD εξορύσσει μόνο με CPU. Το OpenCL, το CUDA και το Auto Tune αφορούν το HAC.",
            help_reference_sub: "Κάθε ρύθμιση και τι αλλάζει",
        },
        Lang::Tr => PanelLabels {
            master_title: "Ana Panel",
            master_sub: "Yerel + LAN / VPS madenciler",
            read_only: "Salt okunur filo",
            polling: "Sorgulanıyor",
            kpi_hashrate: "Toplam hashrate",
            kpi_workers: "Çevrimiçi worker",
            kpi_power: "Toplam güç",
            kpi_hac_day: "Tahmini HAC / gün",
            col_worker: "Worker",
            col_hashrate: "Hashrate",
            col_hac_day: "HAC/gün",
            col_power: "Güç",
            col_height: "Yükseklik",
            this_pc: "Bu bilgisayar",
            state_offline: "Çevrimdışı",
            state_waiting: "İlk yanıt bekleniyor",
            state_idle: "Madencilik yapmıyor",
            lan_warning: "Filo telemetrisi token ile korunan, salt okunur bir LAN uç noktası kullanır. Bağlantı şifreli değildir ve asla halka açık internete açılmamalıdır.",
            manage_title: "Madencileri yönet",
            manage_sub: "Uzak bir worker ekleyin veya kaldırın",
            manage_hint: "Her uzak panelde LAN paylaşımını açın, sonra adresini ve token'ını buraya girin.",
            field_name: "Madenci adı",
            field_address: "LAN adresi",
            field_token: "Erişim token'ı",
            btn_add_miner: "Madenci ekle",
            btn_remove: "Kaldır",
            no_peers: "Yalnızca bu bilgisayar rapor veriyor. Tabloda görmek için uzak bir madenci ekleyin.",
            share_title: "LAN paylaşımı",
            share_sub: "Başka bir panelin bu madenciyi okumasına izin verin",
            share_enable: "Bu madencinin LAN üzerinden izlenmesine izin ver",
            share_port: "Port",
            share_token: "Erişim token'ı",
            btn_copy: "Kopyala",
            btn_new_token: "Yeni token",
            share_hint: "Bu madenciyi diğer panele <bu-PC-IP>:{} olarak ekleyin ve token'ı yapıştırın.",
            share_warning: "Yalnızca güvenilir LAN: istatistik bağlantısı şifreli değildir. Bu portu asla internete açmayın.",
            share_active: "Salt okunur LAN uç noktası etkin",
            help_sub: "Nasıl başlanır, her seçenek ne yapar ve dosyalar nerede",
            help_paths_title: "Dosyalar ve klasörler",
            help_paths_sub: "Bu panel her şeyi nerede tutuyor",
            help_notes_title: "Başlamadan önce",
            help_notes_sub: "Bir kez okunmaya değer üç şey",
            help_hacd_cpu_note: "HACD yalnızca CPU ile kazar. OpenCL, CUDA ve Auto Tune HAC içindir.",
            help_reference_sub: "Her ayar ve neyi değiştirdiği",
        },
        Lang::Zh => PanelLabels {
            master_title: "主控面板",
            master_sub: "本机 + 局域网 / VPS 矿机",
            read_only: "只读矿群",
            polling: "轮询中",
            kpi_hashrate: "总算力",
            kpi_workers: "在线矿机",
            kpi_power: "总功耗",
            kpi_hac_day: "预计 HAC / 天",
            col_worker: "矿机",
            col_hashrate: "算力",
            col_hac_day: "HAC/天",
            col_power: "功耗",
            col_height: "区块高度",
            this_pc: "本机",
            state_offline: "离线",
            state_waiting: "等待首次响应",
            state_idle: "未在挖矿",
            lan_warning: "矿群遥测使用受令牌保护的只读局域网端点。该连接未加密，绝不可暴露到公网。",
            manage_title: "管理矿机",
            manage_sub: "添加或移除远程矿机",
            manage_hint: "在每台远程面板上开启局域网共享，然后在此填入它的地址和令牌。",
            field_name: "矿机名称",
            field_address: "局域网地址",
            field_token: "访问令牌",
            btn_add_miner: "添加矿机",
            btn_remove: "移除",
            no_peers: "目前只有本机在上报。添加远程矿机后即可在表中看到。",
            share_title: "局域网共享",
            share_sub: "允许另一个面板读取本矿机",
            share_enable: "允许通过局域网监控本矿机",
            share_port: "端口",
            share_token: "访问令牌",
            btn_copy: "复制",
            btn_new_token: "新令牌",
            share_hint: "在另一个面板上以 <本机IP>:{} 添加本矿机，并粘贴令牌。",
            share_warning: "仅限可信局域网：统计连接未加密。切勿将此端口暴露到互联网。",
            share_active: "只读局域网端点已启用",
            help_sub: "如何开始、每个选项的作用，以及文件的位置",
            help_paths_title: "文件与目录",
            help_paths_sub: "本面板把东西放在哪里",
            help_notes_title: "开始之前",
            help_notes_sub: "值得读一次的三件事",
            help_hacd_cpu_note: "HACD 只用 CPU 挖矿。OpenCL、CUDA 和 Auto Tune 仅适用于 HAC。",
            help_reference_sub: "每一项设置及其影响",
        },
        Lang::Ja => PanelLabels {
            master_title: "マスターパネル",
            master_sub: "ローカル + LAN / VPS マイナー",
            read_only: "読み取り専用フリート",
            polling: "問い合わせ中",
            kpi_hashrate: "合計ハッシュレート",
            kpi_workers: "稼働中ワーカー",
            kpi_power: "合計電力",
            kpi_hac_day: "推定 HAC / 日",
            col_worker: "ワーカー",
            col_hashrate: "ハッシュレート",
            col_hac_day: "HAC/日",
            col_power: "電力",
            col_height: "ブロック高",
            this_pc: "このPC",
            state_offline: "オフライン",
            state_waiting: "最初の応答を待機中",
            state_idle: "採掘していません",
            lan_warning: "フリートのテレメトリはトークンで保護された読み取り専用の LAN エンドポイントを使います。この接続は暗号化されておらず、公開インターネットに晒してはいけません。",
            manage_title: "マイナーの管理",
            manage_sub: "リモートワーカーの追加と削除",
            manage_hint: "各リモートパネルで LAN 共有を有効にし、そのアドレスとトークンをここに入力します。",
            field_name: "マイナー名",
            field_address: "LAN アドレス",
            field_token: "アクセストークン",
            btn_add_miner: "マイナーを追加",
            btn_remove: "削除",
            no_peers: "報告しているのはこのPCだけです。リモートマイナーを追加すると表に並びます。",
            share_title: "LAN 共有",
            share_sub: "別のパネルからこのマイナーを読めるようにします",
            share_enable: "このマイナーを LAN 経由で監視できるようにする",
            share_port: "ポート",
            share_token: "アクセストークン",
            btn_copy: "コピー",
            btn_new_token: "新しいトークン",
            share_hint: "もう一方のパネルに <このPCのIP>:{} として追加し、トークンを貼り付けてください。",
            share_warning: "信頼できる LAN 限定です。統計の接続は暗号化されていません。このポートをインターネットに公開しないでください。",
            share_active: "読み取り専用 LAN エンドポイントは有効です",
            help_sub: "始め方、各オプションの働き、ファイルの場所",
            help_paths_title: "ファイルとフォルダ",
            help_paths_sub: "このパネルの保存場所",
            help_notes_title: "始める前に",
            help_notes_sub: "一度は読んでおきたい三つのこと",
            help_hacd_cpu_note: "HACD は CPU のみで採掘します。OpenCL、CUDA、Auto Tune は HAC 用です。",
            help_reference_sub: "すべての設定と、その効果",
        },
        Lang::Es => PanelLabels {
            master_title: "Panel maestro",
            master_sub: "Mineros locales + LAN / VPS",
            read_only: "Flota de solo lectura",
            polling: "Consultando",
            kpi_hashrate: "Hashrate total",
            kpi_workers: "Workers en línea",
            kpi_power: "Potencia total",
            kpi_hac_day: "HAC / día est.",
            col_worker: "Worker",
            col_hashrate: "Hashrate",
            col_hac_day: "HAC/día",
            col_power: "Potencia",
            col_height: "Altura",
            this_pc: "Este PC",
            state_offline: "Sin conexión",
            state_waiting: "Esperando la primera respuesta",
            state_idle: "No está minando",
            lan_warning: "La telemetría de la flota usa un punto LAN de solo lectura protegido por token. La conexión no está cifrada y nunca debe exponerse a internet.",
            manage_title: "Gestionar mineros",
            manage_sub: "Añadir o quitar un worker remoto",
            manage_hint: "En cada panel remoto activa el uso compartido por LAN y luego escribe aquí su dirección y su token.",
            field_name: "Nombre del minero",
            field_address: "Dirección LAN",
            field_token: "Token de acceso",
            btn_add_miner: "Añadir minero",
            btn_remove: "Quitar",
            no_peers: "Solo este PC está informando. Añade un minero remoto para verlo en la tabla.",
            share_title: "Compartir por LAN",
            share_sub: "Deja que otro panel lea este minero",
            share_enable: "Permitir que este minero se supervise por LAN",
            share_port: "Puerto",
            share_token: "Token de acceso",
            btn_copy: "Copiar",
            btn_new_token: "Token nuevo",
            share_hint: "Añade este minero en el otro panel como <IP-de-este-PC>:{} y pega el token.",
            share_warning: "Solo en una LAN de confianza: la conexión de estadísticas no está cifrada. Nunca expongas este puerto a internet.",
            share_active: "El punto LAN de solo lectura está activo",
            help_sub: "Cómo empezar, qué hace cada opción y dónde están los archivos",
            help_paths_title: "Archivos y carpetas",
            help_paths_sub: "Dónde guarda las cosas este panel",
            help_notes_title: "Antes de empezar",
            help_notes_sub: "Tres cosas que conviene leer una vez",
            help_hacd_cpu_note: "HACD mina solo con CPU. OpenCL, CUDA y Auto Tune son para HAC.",
            help_reference_sub: "Cada ajuste y lo que cambia",
        },
        Lang::Fr => PanelLabels {
            master_title: "Panneau principal",
            master_sub: "Mineurs locaux + LAN / VPS",
            read_only: "Parc en lecture seule",
            polling: "Interrogation",
            kpi_hashrate: "Hashrate total",
            kpi_workers: "Workers en ligne",
            kpi_power: "Puissance totale",
            kpi_hac_day: "HAC / jour est.",
            col_worker: "Worker",
            col_hashrate: "Hashrate",
            col_hac_day: "HAC/jour",
            col_power: "Puissance",
            col_height: "Hauteur",
            this_pc: "Ce PC",
            state_offline: "Hors ligne",
            state_waiting: "En attente de la première réponse",
            state_idle: "Ne mine pas",
            lan_warning: "La télémétrie du parc passe par un point LAN en lecture seule protégé par jeton. La connexion n'est pas chiffrée et ne doit jamais être exposée à internet.",
            manage_title: "Gérer les mineurs",
            manage_sub: "Ajouter ou retirer un worker distant",
            manage_hint: "Sur chaque panneau distant, activez le partage LAN, puis saisissez ici son adresse et son jeton.",
            field_name: "Nom du mineur",
            field_address: "Adresse LAN",
            field_token: "Jeton d'accès",
            btn_add_miner: "Ajouter un mineur",
            btn_remove: "Retirer",
            no_peers: "Seul ce PC remonte des données. Ajoutez un mineur distant pour le voir dans le tableau.",
            share_title: "Partage LAN",
            share_sub: "Laisser un autre panneau lire ce mineur",
            share_enable: "Autoriser la surveillance de ce mineur via le LAN",
            share_port: "Port",
            share_token: "Jeton d'accès",
            btn_copy: "Copier",
            btn_new_token: "Nouveau jeton",
            share_hint: "Ajoutez ce mineur sur l'autre panneau sous la forme <IP-de-ce-PC>:{} et collez le jeton.",
            share_warning: "LAN de confiance uniquement : la connexion des statistiques n'est pas chiffrée. N'exposez jamais ce port à internet.",
            share_active: "Le point LAN en lecture seule est actif",
            help_sub: "Comment démarrer, ce que fait chaque option et où sont les fichiers",
            help_paths_title: "Fichiers et dossiers",
            help_paths_sub: "Où ce panneau range les choses",
            help_notes_title: "Avant de commencer",
            help_notes_sub: "Trois points à lire une fois",
            help_hacd_cpu_note: "HACD mine uniquement sur le CPU. OpenCL, CUDA et Auto Tune concernent HAC.",
            help_reference_sub: "Chaque réglage, et ce qu'il change",
        },
        Lang::Th => PanelLabels {
            master_title: "แผงควบคุมหลัก",
            master_sub: "เครื่องขุดในเครื่อง + LAN / VPS",
            read_only: "ฟลีตแบบอ่านอย่างเดียว",
            polling: "กำลังสอบถาม",
            kpi_hashrate: "แฮชเรตรวม",
            kpi_workers: "เครื่องที่ออนไลน์",
            kpi_power: "กำลังไฟรวม",
            kpi_hac_day: "ประมาณ HAC / วัน",
            col_worker: "เครื่องขุด",
            col_hashrate: "แฮชเรต",
            col_hac_day: "HAC/วัน",
            col_power: "กำลังไฟ",
            col_height: "ความสูงบล็อก",
            this_pc: "เครื่องนี้",
            state_offline: "ออฟไลน์",
            state_waiting: "รอการตอบกลับครั้งแรก",
            state_idle: "ยังไม่ได้ขุด",
            lan_warning: "ข้อมูลของฟลีตใช้จุดเชื่อมต่อ LAN แบบอ่านอย่างเดียวที่ป้องกันด้วยโทเคน การเชื่อมต่อนี้ไม่ได้เข้ารหัส และต้องไม่เปิดออกสู่อินเทอร์เน็ตสาธารณะ",
            manage_title: "จัดการเครื่องขุด",
            manage_sub: "เพิ่มหรือลบเครื่องขุดระยะไกล",
            manage_hint: "เปิดการแชร์ผ่าน LAN บนแผงควบคุมของทุกเครื่อง แล้วกรอกที่อยู่และโทเคนของเครื่องนั้นที่นี่",
            field_name: "ชื่อเครื่องขุด",
            field_address: "ที่อยู่ LAN",
            field_token: "โทเคนการเข้าถึง",
            btn_add_miner: "เพิ่มเครื่องขุด",
            btn_remove: "ลบ",
            no_peers: "ตอนนี้มีเพียงเครื่องนี้ที่รายงานอยู่ เพิ่มเครื่องขุดระยะไกลเพื่อให้แสดงในตาราง",
            share_title: "การแชร์ผ่าน LAN",
            share_sub: "ให้แผงควบคุมอื่นอ่านเครื่องขุดนี้ได้",
            share_enable: "อนุญาตให้ตรวจสอบเครื่องขุดนี้ผ่าน LAN",
            share_port: "พอร์ต",
            share_token: "โทเคนการเข้าถึง",
            btn_copy: "คัดลอก",
            btn_new_token: "โทเคนใหม่",
            share_hint: "เพิ่มเครื่องขุดนี้ในแผงควบคุมอีกเครื่องเป็น <IP-ของเครื่องนี้>:{} แล้ววางโทเคน",
            share_warning: "ใช้เฉพาะ LAN ที่ไว้ใจได้: การเชื่อมต่อสถิติไม่ได้เข้ารหัส อย่าเปิดพอร์ตนี้สู่อินเทอร์เน็ต",
            share_active: "จุดเชื่อมต่อ LAN แบบอ่านอย่างเดียวทำงานอยู่",
            help_sub: "เริ่มอย่างไร แต่ละตัวเลือกทำอะไร และไฟล์อยู่ที่ไหน",
            help_paths_title: "ไฟล์และโฟลเดอร์",
            help_paths_sub: "แผงควบคุมนี้เก็บของไว้ที่ไหน",
            help_notes_title: "ก่อนเริ่ม",
            help_notes_sub: "สามเรื่องที่ควรอ่านสักครั้ง",
            help_hacd_cpu_note: "HACD ขุดด้วย CPU เท่านั้น OpenCL, CUDA และ Auto Tune ใช้กับ HAC",
            help_reference_sub: "ทุกการตั้งค่า และสิ่งที่มันเปลี่ยน",
        },
        Lang::Ru => PanelLabels {
            master_title: "Главная панель",
            master_sub: "Локальные + LAN / VPS майнеры",
            read_only: "Парк только для чтения",
            polling: "Опрос",
            kpi_hashrate: "Общий хешрейт",
            kpi_workers: "Воркеров в сети",
            kpi_power: "Общая мощность",
            kpi_hac_day: "Оценка HAC / день",
            col_worker: "Воркер",
            col_hashrate: "Хешрейт",
            col_hac_day: "HAC/день",
            col_power: "Мощность",
            col_height: "Высота",
            this_pc: "Этот ПК",
            state_offline: "Не в сети",
            state_waiting: "Ожидание первого ответа",
            state_idle: "Не майнит",
            lan_warning: "Телеметрия парка использует защищённую токеном точку LAN только для чтения. Соединение не шифруется и не должно быть открыто в интернет.",
            manage_title: "Управление майнерами",
            manage_sub: "Добавить или убрать удалённый воркер",
            manage_hint: "На каждой удалённой панели включите обмен по LAN, затем введите здесь её адрес и токен.",
            field_name: "Имя майнера",
            field_address: "Адрес в LAN",
            field_token: "Токен доступа",
            btn_add_miner: "Добавить майнер",
            btn_remove: "Убрать",
            no_peers: "Отчитывается только этот ПК. Добавьте удалённый майнер, чтобы он появился в таблице.",
            share_title: "Обмен по LAN",
            share_sub: "Разрешить другой панели читать этот майнер",
            share_enable: "Разрешить наблюдать за этим майнером по LAN",
            share_port: "Порт",
            share_token: "Токен доступа",
            btn_copy: "Копировать",
            btn_new_token: "Новый токен",
            share_hint: "Добавьте этот майнер на другой панели как <IP-этого-ПК>:{} и вставьте токен.",
            share_warning: "Только доверенная LAN: соединение статистики не шифруется. Никогда не открывайте этот порт в интернет.",
            share_active: "Точка LAN только для чтения активна",
            help_sub: "С чего начать, что делает каждая настройка и где лежат файлы",
            help_paths_title: "Файлы и папки",
            help_paths_sub: "Где эта панель хранит данные",
            help_notes_title: "Перед запуском",
            help_notes_sub: "Три вещи, которые стоит прочитать один раз",
            help_hacd_cpu_note: "HACD майнит только на CPU. OpenCL, CUDA и Auto Tune относятся к HAC.",
            help_reference_sub: "Каждая настройка и что она меняет",
        },
    }
}

#[cfg(test)]
mod panel_label_tests {
    use super::*;

    /// Nine, checked rather than trusted: a language added without a block here
    /// would fall out of `panel_labels` as a compile error, and a language
    /// removed would silently shrink every loop below.
    #[test]
    fn there_are_nine_languages() {
        assert_eq!(Lang::ALL.len(), 9);
    }

    #[test]
    fn every_language_fills_every_master_panel_label() {
        for lang in Lang::ALL {
            let l = panel_labels(lang);
            let fields = [
                ("master_title", l.master_title),
                ("master_sub", l.master_sub),
                ("read_only", l.read_only),
                ("polling", l.polling),
                ("kpi_hashrate", l.kpi_hashrate),
                ("kpi_workers", l.kpi_workers),
                ("kpi_power", l.kpi_power),
                ("kpi_hac_day", l.kpi_hac_day),
                ("col_worker", l.col_worker),
                ("col_hashrate", l.col_hashrate),
                ("col_hac_day", l.col_hac_day),
                ("col_power", l.col_power),
                ("col_height", l.col_height),
                ("this_pc", l.this_pc),
                ("state_offline", l.state_offline),
                ("state_waiting", l.state_waiting),
                ("state_idle", l.state_idle),
                ("lan_warning", l.lan_warning),
                ("manage_title", l.manage_title),
                ("manage_sub", l.manage_sub),
                ("manage_hint", l.manage_hint),
                ("field_name", l.field_name),
                ("field_address", l.field_address),
                ("field_token", l.field_token),
                ("btn_add_miner", l.btn_add_miner),
                ("btn_remove", l.btn_remove),
                ("no_peers", l.no_peers),
                ("share_title", l.share_title),
                ("share_sub", l.share_sub),
                ("share_enable", l.share_enable),
                ("share_port", l.share_port),
                ("share_token", l.share_token),
                ("btn_copy", l.btn_copy),
                ("btn_new_token", l.btn_new_token),
                ("share_hint", l.share_hint),
                ("share_warning", l.share_warning),
                ("share_active", l.share_active),
                ("help_sub", l.help_sub),
                ("help_paths_title", l.help_paths_title),
                ("help_paths_sub", l.help_paths_sub),
                ("help_notes_title", l.help_notes_title),
                ("help_notes_sub", l.help_notes_sub),
                ("help_hacd_cpu_note", l.help_hacd_cpu_note),
                ("help_reference_sub", l.help_reference_sub),
            ];
            for (name, value) in fields {
                assert!(
                    !value.trim().is_empty(),
                    "{} leaves {name} empty",
                    lang.code()
                );
            }
        }
    }

    #[test]
    fn the_five_table_headings_stay_distinct_in_every_language() {
        // Two columns sharing a heading is a table nobody can read.
        for lang in Lang::ALL {
            let l = panel_labels(lang);
            let headings = [
                l.col_worker,
                l.col_hashrate,
                l.col_hac_day,
                l.col_power,
                l.col_height,
            ];
            for i in 0..headings.len() {
                for j in (i + 1)..headings.len() {
                    assert_ne!(
                        headings[i],
                        headings[j],
                        "{} gives two fleet columns the same heading",
                        lang.code()
                    );
                }
            }
        }
    }

    #[test]
    fn the_sharing_hint_places_the_port_exactly_once() {
        for lang in Lang::ALL {
            let l = panel_labels(lang);
            assert_eq!(
                l.share_hint.matches("{}").count(),
                1,
                "{} must place the port exactly once",
                lang.code()
            );
            assert!(l.share_hint_display(19_120).contains("19120"));
        }
    }

    #[test]
    fn the_active_language_survives_a_round_trip() {
        // The fleet screen reads its language from here, so a language that
        // does not come back is a Master Panel stuck in English.
        for lang in Lang::ALL {
            note_active_lang(lang);
            assert_eq!(active_lang().code(), lang.code());
        }
        note_active_lang(Lang::En);
    }
}

// ---------------------------------------------------------------------------
// The Logs screen.
//
// A third table, for the same reason as the other two: `Strings` is nine literal
// blocks that every screen edits at once, and a new screen must not force an
// edit inside all nine of them. Nine blocks here, counted by a test rather than
// assumed.
// ---------------------------------------------------------------------------

/// Every word the Logs screen puts on the page.
#[derive(Clone, Copy)]
pub struct LogLabels {
    /// The sidebar entry. It leads to a screen that exists, which is the only
    /// reason it is in the sidebar at all.
    pub nav_logs: &'static str,
    pub title: &'static str,
    pub sub: &'static str,
    pub file_label: &'static str,
    pub file_unknown: &'static str,
    /// "{} of {} lines kept": what is held, out of the ceiling that holds it.
    pub kept: &'static str,
    pub empty: &'static str,
    pub empty_hint: &'static str,
    /// Says plainly that this screen is a window on the log and not the whole
    /// of it, so nobody reads an absent line as a line the worker never wrote.
    pub full_history: &'static str,
}

impl LogLabels {
    pub fn kept_display(&self, held: usize, ceiling: usize) -> String {
        apply_format_template(self.kept, &[held.to_string(), ceiling.to_string()])
    }
}

pub fn log_labels(lang: Lang) -> LogLabels {
    match lang {
        Lang::En => LogLabels {
            nav_logs: "Logs",
            title: "Worker Log",
            sub: "Every line the worker printed, as it printed it",
            file_label: "Log file",
            file_unknown: "No worker has been started in this session yet.",
            kept: "{} of {} lines kept",
            empty: "The worker has printed nothing yet.",
            empty_hint: "Start mining and the worker's output appears here as it arrives.",
            full_history: "This screen holds the newest lines only. The whole run is in the file above, which the worker caps and rotates itself.",
        },
        Lang::El => LogLabels {
            nav_logs: "Καταγραφές",
            title: "Καταγραφή worker",
            sub: "Κάθε γραμμή που τύπωσε ο worker, όπως την τύπωσε",
            file_label: "Αρχείο καταγραφής",
            file_unknown: "Δεν έχει ξεκινήσει worker σε αυτή τη συνεδρία.",
            kept: "{} από {} γραμμές",
            empty: "Ο worker δεν έχει τυπώσει τίποτα ακόμη.",
            empty_hint: "Ξεκίνα την εξόρυξη και η έξοδος του worker θα εμφανίζεται εδώ καθώς έρχεται.",
            full_history: "Αυτή η οθόνη κρατά μόνο τις πιο πρόσφατες γραμμές. Ολόκληρη η εκτέλεση βρίσκεται στο παραπάνω αρχείο, το οποίο ο worker περιορίζει και εναλλάσσει μόνος του.",
        },
        Lang::Tr => LogLabels {
            nav_logs: "Günlükler",
            title: "Worker günlüğü",
            sub: "Worker'ın yazdığı her satır, yazdığı gibi",
            file_label: "Günlük dosyası",
            file_unknown: "Bu oturumda henüz worker başlatılmadı.",
            kept: "{} / {} satır tutuluyor",
            empty: "Worker henüz bir şey yazmadı.",
            empty_hint: "Kazmayı başlatın; worker'ın çıktısı geldikçe burada görünür.",
            full_history: "Bu ekran yalnızca en yeni satırları tutar. Çalışmanın tamamı yukarıdaki dosyadadır; worker onu kendisi sınırlar ve döndürür.",
        },
        Lang::Zh => LogLabels {
            nav_logs: "日志",
            title: "矿工日志",
            sub: "worker 打印的每一行，原样显示",
            file_label: "日志文件",
            file_unknown: "本次会话尚未启动 worker。",
            kept: "保留 {} / {} 行",
            empty: "worker 还没有输出。",
            empty_hint: "开始挖矿后，worker 的输出会实时显示在这里。",
            full_history: "本页面只保留最新的若干行。完整记录在上面的文件中，由 worker 自行限制大小并轮换。",
        },
        Lang::Ja => LogLabels {
            nav_logs: "ログ",
            title: "ワーカーログ",
            sub: "ワーカーが出力した各行を、そのまま表示します",
            file_label: "ログファイル",
            file_unknown: "このセッションではまだワーカーが起動していません。",
            kept: "{} / {} 行を保持",
            empty: "ワーカーはまだ何も出力していません。",
            empty_hint: "マイニングを開始すると、ワーカーの出力がここに順次表示されます。",
            full_history: "この画面には最新の行のみを保持します。実行全体は上のファイルにあり、サイズの上限と入れ替えはワーカーが行います。",
        },
        Lang::Es => LogLabels {
            nav_logs: "Registros",
            title: "Registro del worker",
            sub: "Cada línea que imprimió el worker, tal como la imprimió",
            file_label: "Archivo de registro",
            file_unknown: "Todavía no se ha iniciado ningún worker en esta sesión.",
            kept: "{} de {} líneas guardadas",
            empty: "El worker todavía no ha impreso nada.",
            empty_hint: "Inicia la minería y la salida del worker aparecerá aquí a medida que llegue.",
            full_history: "Esta pantalla guarda solo las líneas más recientes. La ejecución completa está en el archivo de arriba, que el propio worker limita y rota.",
        },
        Lang::Fr => LogLabels {
            nav_logs: "Journaux",
            title: "Journal du worker",
            sub: "Chaque ligne imprimée par le worker, telle qu'il l'a imprimée",
            file_label: "Fichier journal",
            file_unknown: "Aucun worker n'a encore été lancé dans cette session.",
            kept: "{} lignes sur {} conservées",
            empty: "Le worker n'a encore rien imprimé.",
            empty_hint: "Lancez le minage et la sortie du worker apparaîtra ici au fil de son arrivée.",
            full_history: "Cet écran ne garde que les lignes les plus récentes. L'exécution complète se trouve dans le fichier ci-dessus, que le worker limite et fait tourner lui-même.",
        },
        Lang::Th => LogLabels {
            nav_logs: "บันทึก",
            title: "บันทึกของ worker",
            sub: "ทุกบรรทัดที่ worker พิมพ์ออกมา ตามที่พิมพ์จริง",
            file_label: "ไฟล์บันทึก",
            file_unknown: "ยังไม่ได้เริ่ม worker ในเซสชันนี้",
            kept: "เก็บไว้ {} จาก {} บรรทัด",
            empty: "worker ยังไม่ได้พิมพ์อะไรเลย",
            empty_hint: "เริ่มขุดแล้วผลลัพธ์ของ worker จะปรากฏที่นี่ทันทีที่เข้ามา",
            full_history: "หน้านี้เก็บเฉพาะบรรทัดล่าสุด บันทึกทั้งหมดอยู่ในไฟล์ด้านบน ซึ่ง worker จำกัดขนาดและหมุนไฟล์เอง",
        },
        Lang::Ru => LogLabels {
            nav_logs: "Журналы",
            title: "Журнал воркера",
            sub: "Каждая строка, которую напечатал воркер, как есть",
            file_label: "Файл журнала",
            file_unknown: "В этой сессии воркер ещё не запускался.",
            kept: "Сохранено {} из {} строк",
            empty: "Воркер пока ничего не напечатал.",
            empty_hint: "Запустите майнинг, и вывод воркера будет появляться здесь по мере поступления.",
            full_history: "На этом экране хранятся только последние строки. Весь прогон лежит в файле выше; воркер сам ограничивает его размер и ротирует.",
        },
    }
}

#[cfg(test)]
mod log_label_tests {
    use super::*;

    /// Nine, checked rather than trusted. A language added without a block here
    /// is a compile error in `log_labels`; a language removed would silently
    /// shrink every loop below, and this is what catches that.
    #[test]
    fn there_are_nine_languages() {
        assert_eq!(Lang::ALL.len(), 9);
    }

    #[test]
    fn every_language_fills_every_log_label() {
        let mut checked = 0;
        for lang in Lang::ALL {
            let l = log_labels(lang);
            let fields = [
                ("nav_logs", l.nav_logs),
                ("title", l.title),
                ("sub", l.sub),
                ("file_label", l.file_label),
                ("file_unknown", l.file_unknown),
                ("kept", l.kept),
                ("empty", l.empty),
                ("empty_hint", l.empty_hint),
                ("full_history", l.full_history),
            ];
            for (name, value) in fields {
                assert!(
                    !value.trim().is_empty(),
                    "{} leaves {name} empty",
                    lang.code()
                );
                // The house rule the other three tables already enforce: the
                // panel's fonts are loaded from the system and an em dash is
                // the character most likely to arrive as a box.
                assert!(
                    !value.contains('\u{2014}'),
                    "{} uses an em dash in {name}: {value}",
                    lang.code()
                );
            }
            checked += 1;
        }
        assert_eq!(checked, 9, "every one of the nine blocks must be visited");
    }

    #[test]
    fn the_line_count_places_both_numbers_exactly_once() {
        for lang in Lang::ALL {
            let l = log_labels(lang);
            assert_eq!(
                l.kept.matches("{}").count(),
                2,
                "{} must place both numbers",
                lang.code()
            );
            let text = l.kept_display(128, 500);
            assert!(text.contains("128"), "{}: {text}", lang.code());
            assert!(text.contains("500"), "{}: {text}", lang.code());
        }
    }

    #[test]
    fn the_sidebar_entry_is_short_enough_for_the_sidebar() {
        // The nav column is 236px wide with an icon and padding in it. A label
        // longer than this wraps and breaks the row height every item shares.
        for lang in Lang::ALL {
            let label = log_labels(lang).nav_logs;
            assert!(
                label.chars().count() <= 16,
                "{} gives the Logs entry a {}-character label",
                lang.code(),
                label.chars().count()
            );
        }
    }
}
