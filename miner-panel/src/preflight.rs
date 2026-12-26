//! Read-only setup hints. Only Start runs the worker and its live checks.
use crate::{Lang, MinerApp, MiningKind, connect, hacash_config, theme, theme::colors};
use eframe::egui;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

impl MinerApp {
    pub(super) fn ui_preflight(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let el = self.lang == Lang::El;
        let diamonds = self.mining_kind == MiningKind::Hacd;
        let gpu = !diamonds && self.gpu_presets[self.gpu_idx].slug != "none";
        let worker = self.worker_exe();
        let hardware = if gpu {
            self.opencl_status.has_usable_device()
                && self
                    .opencl_status
                    .selection_is_usable(self.platform_id, self.device_id)
                && std::path::Path::new(&crate::opencl_dir_for(&self.work_dir))
                    .join("x16rs_main.cl")
                    .is_file()
                && !self.opencl_probe_active()
        } else {
            self.cpu_presets[self.cpu_idx].supervene > 0
        };
        let wallet = if diamonds {
            hacash_config::validate_hacd_wallet(&self.wallet)
        } else {
            hacash_config::validate_wallet(&self.wallet)
        };
        let mut checks = vec![
            (t.status_worker, worker.is_file()),
            (if gpu { "OpenCL" } else { "CPU" }, hardware),
            ("RPC", connect::normalize_connect(&self.connect).is_ok()),
            (t.dash_detail_wallet, wallet.is_ok()),
        ];
        let unsupported = diamonds && self.managed_db1();
        if unsupported {
            checks.push(("DB1 · HACD", false));
        } else if diamonds && !self.official_full() {
            checks.push((
                t.step_bid_title,
                hacash_config::validate_bid_password(&self.bid_password).is_ok()
                    && hacash_config::validate_diamond_settings(&self.diamond_settings()).is_ok(),
            ));
        }
        let count = checks.iter().filter(|(_, ok)| *ok).count();
        let hint = if unsupported {
            self.db1_diamond_notice()
        } else if !worker.is_file() {
            if diamonds {
                t.diaworker_not_found
            } else {
                t.poworker_not_found
            }
        } else if gpu && self.opencl_probe_active() {
            if el {
                "Έλεγχος OpenCL…"
            } else {
                "Scanning OpenCL…"
            }
        } else if !hardware {
            if gpu {
                if el {
                    "Έλεγξε τον οδηγό, τα αναγνωριστικά GPU και τον φάκελο x16rs/opencl."
                } else {
                    "Check the driver, selected GPU IDs and x16rs/opencl folder."
                }
            } else if el {
                "Επίλεξε τουλάχιστον ένα νήμα CPU."
            } else {
                "Select at least one CPU thread."
            }
        } else if !checks[2].1 {
            if el {
                "Έλεγξε τη διεύθυνση RPC και τη θύρα."
            } else {
                "Check the RPC address and port."
            }
        } else if wallet.is_err() {
            if self.wallet.trim().is_empty() {
                t.wallet_required
            } else {
                t.wallet_invalid_prefix
            }
        } else if count != checks.len() {
            if el {
                "Έλεγξε τον κωδικό και τα ποσά προσφοράς HACD."
            } else {
                "Check the HACD bid password and amounts."
            }
        } else if self.managed_db1() && el {
            "DB1 · Στην εκκίνηση ελέγχονται το κύριο δίκτυο, οι συνδέσεις, ο συγχρονισμός και η διεύθυνση ανταμοιβής."
        } else if self.managed_db1() {
            "DB1 · Start checks mainnet, peers, sync and the actual mining reward address."
        } else if el {
            "Τοπικοί έλεγχοι μόνο. Η σύνδεση και η παροχή εργασίας δεν έχουν επιβεβαιωθεί."
        } else {
            "Local checks only. Connectivity and mining work are still unverified."
        };
        theme::section_card()
            .inner_margin(egui::Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  {count}/{}",
                            if el { "Έλεγχοι" } else { "Setup checks" },
                            checks.len()
                        ))
                        .strong()
                        .size(13.0),
                    );
                    for (title, ok) in checks {
                        crate::dashboard::chip(
                            ui,
                            title,
                            Some(if ok { colors::ACCENT } else { colors::RED }),
                            false,
                        );
                    }
                    if ui.small_button(t.tab_help).clicked() {
                        self.tab = crate::TAB_HELP;
                    }
                });
                ui.label(
                    egui::RichText::new(hint)
                        .size(12.0)
                        .color(colors::TEXT_MUTED),
                );
            });
    }
}

/// A TCP test belongs only to its input, expires quickly and cannot block the UI
/// during DNS resolution. It never authenticates the pool or launches a miner.
#[derive(Default)]
pub(super) struct Reachability {
    target: String,
    pending: Option<Receiver<Result<u128, String>>>,
    last: Option<(Instant, Result<u128, String>)>,
}

impl Reachability {
    fn refresh(&mut self, target: &str) {
        if self.target != target
            || self
                .last
                .as_ref()
                .is_some_and(|(at, _)| at.elapsed() >= Duration::from_secs(30))
        {
            *self = Self::default();
        }
        let result = match self.pending.as_ref().map(Receiver::try_recv) {
            Some(Ok(result)) => result,
            Some(Err(TryRecvError::Disconnected)) => Err("TCP test interrupted".into()),
            _ => return,
        };
        self.pending = None;
        self.last = Some((Instant::now(), result));
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, target: &str, label: &str, lang: Lang) {
        self.refresh(target);
        let el = lang == Lang::El;
        if ui
            .add_enabled(self.pending.is_none(), egui::Button::new(label))
            .on_hover_text(if el {
                "Δοκιμή TCP από αυτόν τον υπολογιστή"
            } else {
                "Test TCP connectivity from this PC only"
            })
            .clicked()
        {
            let (send, receive) = mpsc::channel();
            self.target = target.to_owned();
            self.last = None;
            self.pending = Some(receive);
            let host = self.target.clone();
            let _ = std::thread::Builder::new()
                .name("miner-panel-tcp".into())
                .spawn(move || {
                    let _ = send.send(connect::probe_reachable(&host, 1500));
                });
        }
        if self.pending.is_some() {
            ui.spinner();
        } else if let Some((_, result)) = &self.last {
            let (label, color) = match result {
                Ok(ms) => (format!("TCP · {ms} ms"), colors::ACCENT),
                Err(message) => (format!("TCP · {message}"), colors::RED),
            };
            ui.label(egui::RichText::new(label).size(11.5).color(color));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_tcp_results_cannot_follow_edits_or_late_replies() {
        let (send, receive) = mpsc::channel();
        let mut test = Reachability {
            target: "old:80".into(),
            pending: Some(receive),
            last: None,
        };
        test.refresh("new:80");
        assert!(send.send(Ok(5)).is_err());
        assert!(test.pending.is_none());
        test.target = "new:80".into();
        test.last = Some((Instant::now() - Duration::from_secs(31), Ok(1)));
        test.refresh("new:80");
        assert!(test.last.is_none());
    }
}
