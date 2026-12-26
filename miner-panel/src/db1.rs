//! Isolated official Full profile. A listening RPC port alone does not establish
//! mainnet identity, connectivity, a recent chain tip, or the payee of a job.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::connect::ConnectMode;
use crate::node_sync::{SyncStatus, status_from};
use crate::{Lang, MinerApp};

pub const CONFIG: &str = "hacash-db1.ini";
pub const TEMPLATE: &str = "hacash-db1.ini.example";
const BLOCK_ONE: &str = "001e231cb03f9938d54f04407797b8188f0375eb10f0bcb426dccae87dcadb56";
const PENDING: &str = "/query/miner/pending?detail=true&stuff=true";

pub fn binary(dir: &Path) -> PathBuf {
    dir.join(format!("fullnode{}", std::env::consts::EXE_SUFFIX))
}

pub fn packaged(dir: &Path) -> bool {
    dir.join(CONFIG).exists()
        || dir.join(TEMPLATE).exists()
        || (binary(dir).is_file()
            && !dir
                .join(format!("hacash{}", std::env::consts::EXE_SUFFIX))
                .exists()
            && !dir.join("hacash.config.ini").exists())
}

pub fn configure(cmd: &mut Command, dir: &Path) {
    cmd.current_dir(dir)
        .arg(dir.join(CONFIG))
        .env_remove("HACASH_DATA_DIR")
        .env("HACASH_DB_SYNC", "1");
}

pub fn is_config(path: &Path) -> bool {
    path.file_name().and_then(|s| s.to_str()) == Some(CONFIG)
}

impl MinerApp {
    pub(super) fn official_full(&self) -> bool {
        is_config(&self.hacash_config_path)
    }

    pub(super) fn managed_db1(&self) -> bool {
        self.official_full() && self.connect_mode == ConnectMode::Solo
    }

    pub(super) fn db1_diamond_notice(&self) -> &'static str {
        if self.lang == Lang::El {
            "Ο τοπικός κόμβος DB1 υποστηρίζει εδώ μόνο HAC. Για HACD επίλεξε απομακρυσμένο κόμβο με ρυθμισμένες προσφορές."
        } else {
            "The panel supports local DB1 mining for HAC only. For HACD choose a remote node with bidding configured."
        }
    }

    pub(super) fn db1_labels(&self, t: &mut crate::Strings) {
        let el = self.lang == Lang::El;
        t.fullnode_starting = if el {
            "Εκκίνηση Hacash 1.4.1 · DB1…"
        } else {
            "Starting Hacash 1.4.1 · DB1…"
        };
        t.fullnode_not_ready = if el {
            "Έλεγξε το hacash-db1.ini και τη θύρα 8080."
        } else {
            "Check hacash-db1.ini and port 8080."
        };
        t.fullnode_exe_not_found = if el {
            "Λείπει ο επίσημος κόμβος από το πακέτο Full."
        } else {
            "The official node is missing from this Full package."
        };
        t.connect_solo_unavailable_hint = t.fullnode_exe_not_found;
        t.connect_solo_sub = "Hacash 1.4.1 · DB1 · 127.0.0.1:8080";
        t.connect_hacd_local_sub = if el {
            "Δεν υποστηρίζεται τοπικά στον DB1"
        } else {
            "Unavailable locally on DB1"
        };
        t.wallet_restart_hint = if el {
            "Μετά από αλλαγή διεύθυνσης επανεκκίνησε τον κόμβο DB1."
        } else {
            "Restart the DB1 node after changing the reward address."
        };
        t.help_step1 = if el {
            "1. Επίλεξε HAC και τον τοπικό κόμβο DB1. Δώσε τη δημόσια διεύθυνσή σου που αρχίζει με 1."
        } else {
            "1. Select HAC and the local DB1 node. Enter your public address starting with 1."
        };
    }
}

#[derive(Debug, PartialEq)]
pub enum State {
    Waiting(u64, u64),
    Syncing(SyncStatus, u64),
    Warmup,
    Ready,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Problem {
    Unavailable,
    Mainnet,
    MiningDisabled,
    Template,
    Reward,
}

impl Problem {
    pub fn message(self, el: bool) -> &'static str {
        match (self, el) {
            (Self::Unavailable, true) => "Αναμονή απάντησης από το API του κόμβου DB1…",
            (Self::Unavailable, false) => "Waiting for the DB1 node API…",
            (Self::Mainnet, true) => {
                "Έλεγξε τον κόμβο στη θύρα 8080. Δεν επιβεβαιώθηκε το κύριο δίκτυο Hacash."
            }
            (Self::Mainnet, false) => {
                "Check the node on port 8080. Hacash mainnet could not be verified."
            }
            (Self::MiningDisabled, true) => {
                "Η εξόρυξη HAC είναι ανενεργή στον συνδεδεμένο κόμβο. Έλεγξε το hacash-db1.ini και επανεκκίνησε τον κόμβο."
            }
            (Self::MiningDisabled, false) => {
                "HAC mining is disabled on the connected node. Check hacash-db1.ini and restart the node."
            }
            (Self::Template, true) => {
                "Ο κόμβος DB1 δεν έδωσε έγκυρη εργασία εξόρυξης. Έλεγξε το API και δοκίμασε ξανά."
            }
            (Self::Template, false) => {
                "The DB1 node did not supply valid mining work. Check its API and retry."
            }
            (Self::Reward, true) => {
                "Η διεύθυνση ανταμοιβής του κόμβου διαφέρει. Έλεγξε τη διεύθυνση και επανεκκίνησε τον κόμβο με το hacash-db1.ini."
            }
            (Self::Reward, false) => {
                "The node's reward address differs. Check it and restart the node with hacash-db1.ini."
            }
        }
    }
}

pub fn probe(connect: &str, reward: &str) -> Result<State, Problem> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Problem::Unavailable)?;
    check(reward, now.as_secs() as i64, |path| {
        let (code, body) = crate::stats_poll::http_get(connect, path).ok()?;
        if code != 200 {
            return None;
        }
        serde_json::from_str(&body).ok()
    })
}

fn check(
    reward: &str,
    now: i64,
    mut get: impl FnMut(&str) -> Option<Value>,
) -> Result<State, Problem> {
    let status = get("/status").ok_or(Problem::Unavailable)?;
    if status["chain_id"].as_u64() != Some(0) {
        return Err(Problem::Mainnet);
    }
    let peers = status["peers"].as_u64().ok_or(Problem::Unavailable)?;
    let height = status["height"].as_u64().ok_or(Problem::Unavailable)?;
    if peers == 0 || height == 0 {
        return Ok(State::Waiting(height, peers));
    }
    let first = get("/query/block/intro?height=1").ok_or(Problem::Unavailable)?;
    if first["ret"] != 0 || first["height"] != 1 || first["hash"] != BLOCK_ONE {
        return Err(Problem::Mainnet);
    }
    let origin = first["timestamp"]
        .as_i64()
        .filter(|t| *t > 0 && *t <= now)
        .ok_or(Problem::Mainnet)?;
    let tip = get(&format!("/query/block/intro?height={height}")).ok_or(Problem::Unavailable)?;
    if tip["ret"] != 0 || tip["height"] != height {
        return Err(Problem::Unavailable);
    }
    let timestamp = tip["timestamp"]
        .as_i64()
        .filter(|t| *t >= origin && *t <= now + 300)
        .ok_or(Problem::Unavailable)?;
    let sync = status_from(height, timestamp, origin, now);
    if !sync.is_synced() {
        return Ok(State::Syncing(sync, peers));
    }
    let job = get(PENDING).ok_or(Problem::Unavailable)?;
    if job["ret"] != 0 {
        return match job["err"].as_str().unwrap_or("") {
            "miner not enabled" => Err(Problem::MiningDisabled),
            s if s.contains("at least 30 secs after node start") => Ok(State::Warmup),
            _ => Err(Problem::Template),
        };
    }
    let hash = tip["hash"]
        .as_str()
        .filter(|s| hex_len(s, 64))
        .ok_or(Problem::Template)?;
    let next = height.checked_add(1).ok_or(Problem::Template)?;
    if job["height"] != next || job["prevhash"] != hash {
        // A block may have arrived between the independent HTTP requests.
        return Err(Problem::Unavailable);
    }
    let header = job["block_intro"]
        .as_str()
        .filter(|s| hex_len(s, 178))
        .ok_or(Problem::Template)?;
    // Official v1 header: version (1), height (5), timestamp (5), parent (32).
    if !header.starts_with("01")
        || u64::from_str_radix(&header[2..12], 16).ok() != Some(next)
        || &header[22..86] != hash
        || !job["target_hash"]
            .as_str()
            .is_some_and(|s| hex_len(s, 64) && s.bytes().any(|b| b != b'0'))
        || !job["coinbase_nonce"]
            .as_str()
            .is_some_and(|s| hex_len(s, 64))
        || !job["mkrl_modify_list"].as_array().is_some_and(|list| {
            list.iter()
                .all(|v| v.as_str().is_some_and(|s| hex_len(s, 64)))
        })
    {
        return Err(Problem::Template);
    }
    // Both the human-readable detail and the actual coinbase transaction
    // must pay the selected address. Its type byte precedes the 21-byte payee.
    let address = field::Address::from_readable(reward).map_err(|_| Problem::Reward)?;
    let body = job["coinbase_body"]
        .as_str()
        .filter(|s| s.len() >= 82 && s.len() % 2 == 0 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(Problem::Template)?;
    if job["reward_address"] != reward
        || !body.starts_with("00")
        || !address
            .as_ref()
            .iter()
            .zip(body[2..44].as_bytes().chunks_exact(2))
            .all(|(byte, pair)| {
                std::str::from_utf8(pair)
                    .ok()
                    .and_then(|s| u8::from_str_radix(s, 16).ok())
                    == Some(*byte)
            })
    {
        return Err(Problem::Reward);
    }
    Ok(State::Ready)
}

fn hex_len(s: &str, length: usize) -> bool {
    s.len() == length && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn db1_command_uses_isolated_config_and_synchronous_writes() {
        let dir = std::env::temp_dir().join("miner full");
        let mut cmd = Command::new(binary(&dir));
        configure(&mut cmd, &dir);
        assert_eq!(cmd.get_current_dir(), Some(dir.as_path()));
        assert_eq!(
            cmd.get_args().collect::<Vec<_>>(),
            vec![dir.join(CONFIG).as_os_str()]
        );
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == "HACASH_DB_SYNC" && v == Some("1".as_ref()))
        );
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == "HACASH_DATA_DIR" && v.is_none())
        );
    }

    fn fixture(path: &str) -> Value {
        let parent = "ab".repeat(32);
        match path {
            "/status" => json!({"chain_id": 0, "peers": 3, "height": 20}),
            "/query/block/intro?height=1" => {
                json!({"ret":0,"height":1,"hash":BLOCK_ONE,"timestamp":1})
            }
            "/query/block/intro?height=20" => {
                json!({"ret":0,"height":20,"hash":parent,"timestamp":9900})
            }
            PENDING => json!({
                "ret":0, "height":21, "prevhash":parent,
                "target_hash":"01".repeat(32), "coinbase_nonce":"02".repeat(32),
                "block_intro":format!("01{:010x}{:010x}{}{}", 21, 10000, parent, "00".repeat(46)),
                "coinbase_body":format!("0000{}{}", "2a".repeat(20), "00".repeat(52)),
                "reward_address":field::Address::create_privakey([42; 20]).to_readable(),
                "mkrl_modify_list":[]
            }),
            _ => panic!("unexpected URL {path}"),
        }
    }

    fn run(edit: impl Fn(&str, &mut Value)) -> Result<State, Problem> {
        let wallet = field::Address::create_privakey([42; 20]).to_readable();
        check(&wallet, 10000, |path| {
            let mut answer = fixture(path);
            edit(path, &mut answer);
            Some(answer)
        })
    }

    #[test]
    fn db1_requires_mainnet_peers_and_a_fresh_tip_before_requesting_work() {
        assert_eq!(run(|_, _| {}), Ok(State::Ready));
        assert_eq!(
            run(|path, v| {
                assert_ne!(path, PENDING);
                v["peers"] = json!(0);
            }),
            Ok(State::Waiting(20, 0))
        );
        assert!(matches!(
            run(|path, v| {
                assert_ne!(path, PENDING);
                if v["height"] == 20 {
                    v["timestamp"] = json!(1000);
                }
            }),
            Ok(State::Syncing(_, 3))
        ));
        assert_eq!(run(|_, v| v["chain_id"] = json!(1)), Err(Problem::Mainnet));
        assert_eq!(
            run(|_, v| v["hash"] = json!("foreign")),
            Err(Problem::Mainnet)
        );
        assert_eq!(check("", 10000, |_| None), Err(Problem::Unavailable));
    }

    #[test]
    fn db1_never_launches_on_wrong_payee_stale_work_or_miner_errors() {
        let job = |key: &str, value: Value| {
            run(|path, answer| {
                if path == PENDING {
                    answer[key] = value.clone();
                }
            })
        };
        assert_eq!(job("height", json!(20)), Err(Problem::Unavailable));
        assert_eq!(job("prevhash", json!("old")), Err(Problem::Unavailable));
        assert_eq!(job("reward_address", json!("other")), Err(Problem::Reward));
        assert_eq!(
            job("coinbase_body", json!("00".repeat(74))),
            Err(Problem::Reward)
        );
        assert_eq!(
            job("block_intro", json!("00".repeat(89))),
            Err(Problem::Template)
        );
        assert_eq!(job("target_hash", Value::Null), Err(Problem::Template));
        assert_eq!(job("ret", json!(1)), Err(Problem::Template));
        let refused = |err| {
            run(|path, v| {
                if path == PENDING {
                    *v = json!({"ret":1, "err":err});
                }
            })
        };
        assert_eq!(refused("miner not enabled"), Err(Problem::MiningDisabled));
        assert_eq!(
            refused("miner worker must be launched at least 30 secs after node start"),
            Ok(State::Warmup)
        );
    }
}
