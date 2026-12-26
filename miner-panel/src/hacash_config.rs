#[cfg(unix)]
use std::fs::File;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_FILE_NONCE: AtomicU64 = AtomicU64::new(0);

use field::{Address, Amount};

pub fn find_hacash_config(work_dir: &Path) -> PathBuf {
    // The official Full archive carries a distinct template. Never discover
    // an ancestor's DB8 config for this installation, even on first launch.
    let official = work_dir.join(crate::db1::CONFIG);
    if crate::db1::packaged(work_dir) {
        return official;
    }
    let candidates = [
        work_dir.join("hacash.config.ini"),
        work_dir.join("..").join("hacash.config.ini"),
        work_dir.join("..").join("..").join("hacash.config.ini"),
    ];
    for c in &candidates {
        if c.is_file() {
            return c.canonicalize().unwrap_or(c.clone());
        }
    }
    // A packaged release must never write outside its extracted folder. The
    // development layout is already handled by the candidates above.
    work_dir.join("hacash.config.ini")
}

fn strip_comment(value: &str) -> String {
    value.split(';').next().unwrap_or(value).trim().to_string()
}

pub fn read_reward_wallet(path: &Path) -> String {
    let Ok(content) = std::fs::read_to_string(path) else {
        return String::new();
    };
    parse_miner_reward(&content)
}

fn parse_miner_reward(content: &str) -> String {
    let mut in_miner = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_miner = trimmed.eq_ignore_ascii_case("[miner]");
            continue;
        }
        if in_miner {
            let key = trimmed.split('=').next().unwrap_or("").trim();
            if key.eq_ignore_ascii_case("reward") {
                if let Some((_, val)) = line.split_once('=') {
                    return strip_comment(val);
                }
            }
        }
    }
    String::new()
}

pub fn validate_wallet(wallet: &str) -> Result<(), String> {
    let trimmed = wallet.trim();
    if trimmed.is_empty() {
        return Err("empty".to_string());
    }
    // Both reward types require a version-0 receiving address. The internal
    // PRIVAKEY tag refers to the address type, never to secret key material.
    let address = Address::from_readable(trimmed).map_err(|_| "invalid".to_string())?;
    if !address.is_privakey() || address.is_privakey_unknown() {
        return Err("invalid".to_string());
    }
    Ok(())
}

pub fn validate_hacd_wallet(wallet: &str) -> Result<(), String> {
    validate_wallet(wallet)
}

/// The password every Hacash tutorial uses. Its private key is public, so any
/// balance held there can be swept by anyone. `sys::ini::ini_must_account_required`
/// panics on it at node startup, so the panel must refuse it first and say why.
pub const WELL_KNOWN_BID_PASSWORD: &str = "123456";

/// Same rule as the node: the bid account password must be present and must not
/// be the publicly known one. `Err("empty")` and `Err("well_known")` are marker
/// codes the caller maps to a localized message.
pub fn validate_bid_password(password: &str) -> Result<(), String> {
    let trimmed = password.trim();
    if trimmed.is_empty() {
        return Err("empty".to_string());
    }
    if trimmed == WELL_KNOWN_BID_PASSWORD {
        return Err("well_known".to_string());
    }
    Ok(())
}

#[derive(Clone, Default)]
pub struct DiamondMinerSettings {
    pub reward: String,
    pub bid_password: String,
    pub bid_min: String,
    pub bid_max: String,
    pub bid_step: String,
}

pub fn validate_diamond_settings(d: &DiamondMinerSettings) -> Result<(), String> {
    let min = Amount::from(d.bid_min.trim()).map_err(|e| format!("invalid minimum bid: {e}"))?;
    let max = Amount::from(d.bid_max.trim()).map_err(|e| format!("invalid maximum bid: {e}"))?;
    let _step = Amount::from(d.bid_step.trim()).map_err(|e| format!("invalid bid step: {e}"))?;
    let zero = Amount::zero();
    if min < zero || max < zero {
        return Err("diamond bid values cannot be negative".into());
    }

    if min > max {
        return Err("minimum diamond bid cannot exceed maximum bid".into());
    }
    Ok(())
}

pub fn read_diamond_miner(path: &Path) -> DiamondMinerSettings {
    let Ok(content) = std::fs::read_to_string(path) else {
        return DiamondMinerSettings {
            // Bid amounts are plain HAC (mei/decimal): "1" = 1 HAC, "0.5" = half a
            // HAC. The colon form "X:Y" is coin(mantissa X, unit Y), so "1:0" is
            // 10^-248 HAC (dust), NOT 1 HAC: do not use it here.
            bid_min: "1".to_string(),
            bid_max: "31".to_string(),
            bid_step: "0.5".to_string(),
            ..Default::default()
        };
    };
    DiamondMinerSettings {
        reward: read_section_key(&content, "diamondminer", "reward"),
        bid_password: read_section_key(&content, "diamondminer", "bid_password"),
        bid_min: {
            let v = read_section_key(&content, "diamondminer", "bid_min");
            if v.is_empty() { "1".into() } else { v }
        },
        bid_max: {
            let v = read_section_key(&content, "diamondminer", "bid_max");
            if v.is_empty() { "31".into() } else { v }
        },
        bid_step: {
            let v = read_section_key(&content, "diamondminer", "bid_step");
            if v.is_empty() { "0.5".into() } else { v }
        },
    }
}

fn read_section_key(content: &str, section: &str, key: &str) -> String {
    let section_tag = format!("[{section}]");
    let mut in_section = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed.eq_ignore_ascii_case(&section_tag);
            continue;
        }
        if in_section {
            let k = trimmed.split('=').next().unwrap_or("").trim();
            if k.eq_ignore_ascii_case(key) {
                if let Some((_, val)) = line.split_once('=') {
                    return strip_comment(val);
                }
            }
        }
    }
    String::new()
}

pub fn write_diamond_miner(
    path: &Path,
    wallet: &str,
    d: &DiamondMinerSettings,
    rpc_port: Option<u16>,
) -> std::io::Result<()> {
    // Last line of defence: never persist a bid password the node refuses. A
    // config written with a blank or well known password makes hacash panic at
    // startup, and "123456" would put the bid funds on a public private key.
    if let Err(reason) = validate_bid_password(&d.bid_password) {
        let detail = if reason == "well_known" {
            "the bid account password must not be the publicly known '123456'"
        } else {
            "the bid account password is required"
        };
        return Err(io::Error::new(io::ErrorKind::InvalidInput, detail));
    }
    let content = ensure_mainnet_node_section(&read_or_empty(path));
    let mut updated = upsert_section_fields(
        &content,
        "diamondminer",
        &[
            ("enable", "true"),
            ("reward", wallet.trim()),
            ("bid_password", d.bid_password.trim()),
            ("bid_min", d.bid_min.trim()),
            ("bid_max", d.bid_max.trim()),
            ("bid_step", d.bid_step.trim()),
        ],
    );
    updated = upsert_section_fields(&updated, "miner", &[("enable", "false")]);
    if let Some(port) = rpc_port {
        let listen = port.to_string();
        updated = upsert_section_fields(
            &updated,
            "server",
            &[
                ("enable", "true"),
                ("listen", &listen),
                ("bind", "127.0.0.1"),
                ("diamond_form", "true"),
            ],
        );
    }
    write_config(path, &updated)
}

pub fn write_hac_miner_only(
    path: &Path,
    wallet: &str,
    rpc_port: Option<u16>,
) -> std::io::Result<()> {
    if crate::db1::is_config(path) {
        return write_db1_reward(path, wallet, rpc_port);
    }
    let content = ensure_mainnet_node_section(&read_or_empty(path));
    let mut updated = upsert_miner_reward(&content, wallet);
    updated = upsert_section_fields(&updated, "diamondminer", &[("enable", "false")]);
    if let Some(port) = rpc_port {
        let listen = port.to_string();
        updated = upsert_section_fields(
            &updated,
            "server",
            &[
                ("enable", "true"),
                ("listen", &listen),
                ("bind", "127.0.0.1"),
                ("diamond_form", "true"),
            ],
        );
    }
    write_config(path, &updated)
}

/// DB1 only accepts its own schema. Use the template once, then preserve all
/// settings other than the two HAC fields the operator explicitly saves.
fn write_db1_reward(path: &Path, wallet: &str, rpc_port: Option<u16>) -> io::Result<()> {
    if rpc_port.is_none() {
        return Ok(()); // A pool does not control this local node.
    }
    let invalid = |msg| io::Error::new(io::ErrorKind::InvalidInput, msg);
    if rpc_port != Some(8080) || validate_wallet(wallet).is_err() {
        return Err(invalid(
            "DB1 requires a public HAC address and local port 8080.",
        ));
    }
    let source = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            std::fs::read_to_string(path.with_file_name(crate::db1::TEMPLATE))?
        }
        Err(e) => return Err(e),
    };
    let key = |section, name| read_section_key(&source, section, name);
    if !matches!(
        key("engine", "data_dir").as_str(),
        "./hacash_mainnet_db1" | "hacash_mainnet_db1"
    ) || key("server", "listen_ip") != "127.0.0.1"
        || key("server", "listen_port") != "8080"
        || key("server", "enable") != "true"
        || !matches!(key("server", "debug_routes").as_str(), "" | "false")
        || key("mint", "chain_id") != "0"
        || key("p2p", "boot_nodes").is_empty()
    {
        return Err(invalid(
            "Check hacash-db1.ini against hacash-db1.ini.example. Existing settings were preserved.",
        ));
    }
    if path.is_file() && key("miner", "enable") == "true" && key("miner", "reward") == wallet.trim()
    {
        return Ok(());
    }
    let changed = upsert_section_fields(
        &source,
        "miner",
        &[("enable", "true"), ("reward", wallet.trim())],
    );
    atomic_write_private(path, &changed)
}

fn read_or_empty(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// Guarantee the fullnode joins MAINNET. Without a `[node]` section (boot nodes +
/// `not_find_nodes = false`) hacash starts an ISOLATED LOCAL chain: the height stays
/// near 0, so x16rs runs at repeat=1 (an inflated MH/s that is NOT real mining). The
/// panel writes hacash.config.ini for the reward wallet, so it must ensure `[node]` is
/// present — otherwise a config created before START-MAINNET.bat has run is off-network.
/// An existing `[node]` section is left untouched (respects a user/launcher setup).
fn ensure_mainnet_node_section(content: &str) -> String {
    let has_node = content
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case("[node]"));
    if has_node {
        return content.to_string();
    }
    // fast_sync is deliberately FALSE, and NOT for the reason first written here.
    // This comment used to claim the flag corrupts the chain. It does not: a
    // controlled test on 2026-07-28 synced from zero with fast_sync = true and
    // reached the tip with no errors. What repaired the damaged chain seen the day
    // before was the clean RESYNC, not the flag, and saying otherwise was reading
    // causation out of a single sample with no control.
    //
    // The real reason is what it relaxes: fast_sync trusts a Type3 transaction's
    // declared signers instead of verifying signatures, and runs a lighter action
    // precheck. A panel user mining to their own wallet deserves the full checks;
    // a faster first sync is not worth trading them for.
    let node = "[node]\nname = rust_node\nlisten = 3337\nboots = 54.193.49.59:3337, 182.92.163.225:3337, 54.219.80.127:3337\nnot_find_nodes = false\nfast_sync = false\n\n";
    format!("{node}{content}")
}

fn write_config(path: &Path, content: &str) -> std::io::Result<()> {
    atomic_write_private(path, content)
}

/// Write to a private, uniquely named file in the destination directory and
/// replace the old config atomically. A crash can leave the old or new complete
/// file, never a partially written config.
pub(crate) fn atomic_write_private(path: &Path, content: &str) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let stem = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config");
    let (temporary_path, mut temporary_file) = (0..64)
        .find_map(|_| {
            let nonce = TEMP_FILE_NONCE.fetch_add(1, Ordering::Relaxed);
            let candidate = parent.join(format!(".{stem}.{}.{}.tmp", std::process::id(), nonce));
            match options.open(&candidate) {
                Ok(file) => Some(Ok((candidate, file))),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => None,
                Err(error) => Some(Err(error)),
            }
        })
        .transpose()?
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "could not allocate a unique temporary config file",
            )
        })?;

    let write_result = temporary_file
        .write_all(content.as_bytes())
        .and_then(|_| temporary_file.sync_all());
    drop(temporary_file);
    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&temporary_path);
        return Err(error);
    }

    if let Err(error) = atomic_replace(&temporary_path, path) {
        let _ = std::fs::remove_file(&temporary_path);
        return Err(error);
    }

    #[cfg(unix)]
    File::open(parent)?.sync_all()?;

    Ok(())
}

#[cfg(not(windows))]
fn atomic_replace(source: &Path, destination: &Path) -> io::Result<()> {
    std::fs::rename(source, destination)
}

#[cfg(windows)]
fn atomic_replace(source: &Path, destination: &Path) -> io::Result<()> {
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    let source: Vec<u16> = source.as_os_str().encode_wide().chain(once(0)).collect();
    let destination: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(once(0))
        .collect();
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
    // SAFETY: both buffers are valid, NUL-terminated UTF-16 paths and remain
    // alive for the duration of the call.
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), flags) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn upsert_section_fields(content: &str, section: &str, fields: &[(&str, &str)]) -> String {
    let section_tag = format!("[{section}]");
    let mut lines: Vec<String> = if content.is_empty() {
        Vec::new()
    } else {
        content.lines().map(|l| l.to_string()).collect()
    };

    let section_start = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case(&section_tag));

    if let Some(start) = section_start {
        let end = lines
            .iter()
            .enumerate()
            .skip(start + 1)
            .find(|(_, l)| {
                let t = l.trim();
                t.starts_with('[') && t.ends_with(']')
            })
            .map(|(i, _)| i)
            .unwrap_or(lines.len());

        let mut present: std::collections::HashSet<String> = std::collections::HashSet::new();
        for line in &mut lines[start + 1..end] {
            let key = line.split('=').next().unwrap_or("").trim().to_lowercase();
            for (k, v) in fields {
                if key == k.to_lowercase() {
                    *line = format!("{k} = {v}");
                    present.insert(k.to_lowercase());
                }
            }
        }
        let mut insert_pos = start + 1;
        for (k, v) in fields {
            if !present.contains(&k.to_lowercase()) {
                lines.insert(insert_pos, format!("{k} = {v}"));
                insert_pos += 1;
            }
        }
    } else {
        if !lines.is_empty() && !lines.last().map(|l| l.is_empty()).unwrap_or(true) {
            lines.push(String::new());
        }
        lines.push(section_tag);
        for (k, v) in fields {
            lines.push(format!("{k} = {v}"));
        }
    }

    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn upsert_miner_reward(content: &str, wallet: &str) -> String {
    let mut lines: Vec<String> = if content.is_empty() {
        Vec::new()
    } else {
        content.lines().map(|l| l.to_string()).collect()
    };

    let miner_start = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case("[miner]"));

    if let Some(start) = miner_start {
        let end = lines
            .iter()
            .enumerate()
            .skip(start + 1)
            .find(|(_, l)| {
                let t = l.trim();
                t.starts_with('[') && t.ends_with(']')
            })
            .map(|(i, _)| i)
            .unwrap_or(lines.len());

        let mut has_reward = false;
        let mut has_enable = false;
        for line in &mut lines[start + 1..end] {
            let key = line
                .split('=')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            if key == "reward" {
                *line = format!("reward = {wallet}");
                has_reward = true;
            } else if key == "enable" {
                *line = "enable = true".to_string();
                has_enable = true;
            }
        }
        let mut insert_pos = start + 1;
        if !has_reward {
            lines.insert(insert_pos, format!("reward = {wallet}"));
            insert_pos += 1;
        }
        if !has_enable {
            lines.insert(insert_pos, "enable = true".to_string());
        }
    } else {
        if !lines.is_empty() && !lines.last().map(|l| l.is_empty()).unwrap_or(true) {
            lines.push(String::new());
        }
        lines.push("[miner]".to_string());
        lines.push("enable = true".to_string());
        lines.push(format!("reward = {wallet}"));
    }

    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db1_only_seeds_its_own_ini_and_preserves_existing_operator_settings() {
        let dir = std::env::temp_dir().join(format!("hacash-db1-panel-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let old_ini = dir.join("hacash.config.ini");
        let example = dir.join(crate::db1::TEMPLATE);
        let template = include_str!("../../mainnet-configs/hacash-db1.ini.example");
        std::fs::write(&old_ini, "legacy settings").unwrap();
        std::fs::write(&example, template).unwrap();
        let selected = find_hacash_config(&dir);
        assert_eq!(selected, dir.join(crate::db1::CONFIG));
        assert_eq!(
            crate::platform::find_fullnode(&dir),
            crate::db1::binary(&dir)
        );
        assert!(!selected.exists());
        let address = Address::create_privakey([43; 20]).to_readable();
        write_hac_miner_only(&selected, &address, Some(8080)).unwrap();
        let first = std::fs::read_to_string(&selected).unwrap();
        assert_eq!(read_section_key(&first, "miner", "enable"), "true");
        assert_eq!(read_section_key(&first, "miner", "reward"), address);
        assert_eq!(read_section_key(&first, "diamond_miner", "enable"), "false");
        assert_eq!(read_section_key(&first, "p2p", "listen_port"), "0");
        assert!(!first.contains("[node]") && !first.contains("[diamondminer]"));
        let custom = first.replace("[miner]", "[miner]\nmessage = my rig");
        std::fs::write(&selected, &custom).unwrap();
        std::fs::remove_file(&example).unwrap();
        write_hac_miner_only(&selected, &address, Some(8080)).unwrap();
        write_hac_miner_only(&selected, "unused", None).unwrap();
        assert_eq!(std::fs::read_to_string(&selected).unwrap(), custom);
        let other = Address::create_privakey([44; 20]).to_readable();
        write_hac_miner_only(&selected, &other, Some(8080)).unwrap();
        assert_eq!(read_reward_wallet(&selected), other);
        assert!(
            std::fs::read_to_string(&selected)
                .unwrap()
                .contains("message = my rig")
        );
        std::fs::write(&selected, "legacy settings").unwrap();
        assert!(write_hac_miner_only(&selected, &other, Some(8080)).is_err());
        assert_eq!(
            std::fs::read_to_string(&old_ini).unwrap(),
            "legacy settings"
        );
        assert_eq!(
            std::fs::read_to_string(&selected).unwrap(),
            "legacy settings"
        );
        std::fs::remove_file(old_ini).unwrap();
        std::fs::remove_file(selected).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn reward_requires_a_public_user_address_and_never_echoes_bad_input() {
        let public = Address::create_privakey([42; 20]).to_readable();
        let script = Address::create_scriptmh([42; 20]).to_readable();
        assert!(public.starts_with('1'));
        assert!(script.starts_with('3'));
        for validate in [validate_wallet, validate_hacd_wallet] {
            assert!(validate(&public).is_ok());
            assert!(validate(&script).is_err());
            assert!(validate(&Address::zero().to_readable()).is_err());
            assert_eq!(validate(&"a".repeat(64)).unwrap_err(), "invalid");
            assert_eq!(validate("  ").unwrap_err(), "empty");
        }
    }

    #[test]
    fn reward_instructions_match_the_accepted_prefix_in_every_language() {
        for lang in crate::i18n::Lang::ALL {
            let t = crate::i18n::strings(lang);
            for line in [t.hacd_wallet_hint, t.help_hacd_step2, t.wallet_hint] {
                assert!(line.contains('1'), "{line}");
                assert!(!line.contains("3x") && !line.contains("PRIVAKEY"), "{line}");
            }
            for section in crate::help_options::option_reference(lang) {
                for line in section.lines {
                    assert!(!line.contains("3x") && !line.contains("PRIVAKEY"), "{line}");
                }
            }
        }
    }

    #[test]
    fn upsert_existing_section() {
        let input = "[node]\nlisten = 3033\n\n[miner]\nenable = true\nreward = old\n";
        let out = upsert_miner_reward(input, "1NewWalletAddr");
        assert!(out.contains("reward = 1NewWalletAddr"));
        assert!(!out.contains("reward = old"));
    }

    #[test]
    fn upsert_new_section() {
        let address = Address::create_privakey([42; 20]).to_readable();
        let out = upsert_miner_reward("", &address);
        assert!(out.contains("[miner]"));
        assert!(out.contains(&format!("reward = {address}")));
    }

    #[test]
    fn upsert_is_case_insensitive_without_duplicates() {
        let input = "[miner]\nEnable = false\nReward = old\n";
        let out = upsert_miner_reward(input, "1NewWalletAddr");
        assert_eq!(out.matches("reward = 1NewWalletAddr").count(), 1);
        assert_eq!(out.matches("enable = true").count(), 1);
    }

    #[test]
    fn validates_diamond_bid_range() {
        let valid = DiamondMinerSettings {
            bid_min: "1".into(),
            bid_max: "31".into(),
            bid_step: "0.5".into(),
            ..Default::default()
        };
        assert!(validate_diamond_settings(&valid).is_ok());

        let mut invalid = valid;
        invalid.bid_min = "40".into();
        assert!(validate_diamond_settings(&invalid).is_err());
    }

    #[test]
    fn bid_password_must_be_present_and_not_well_known() {
        // The node panics at startup on both of these, so the panel has to catch
        // them while the user can still read a message.
        assert_eq!(validate_bid_password(""), Err("empty".to_string()));
        assert_eq!(validate_bid_password("   "), Err("empty".to_string()));
        assert_eq!(
            validate_bid_password("123456"),
            Err("well_known".to_string())
        );
        assert_eq!(
            validate_bid_password("  123456  "),
            Err("well_known".to_string()),
            "the node trims before comparing, so padding must not sneak it through"
        );
        assert!(validate_bid_password("a-real-wallet-password").is_ok());
        assert!(
            validate_bid_password("1234567").is_ok(),
            "only the exact well known password is refused"
        );
    }

    #[test]
    fn diamond_config_is_never_written_with_a_refused_bid_password() {
        let path = std::env::temp_dir().join(format!(
            "hacash-bidpass-cfg-{}-{}.ini",
            std::process::id(),
            TEMP_FILE_NONCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_file(&path);
        for bad in ["", "   ", "123456"] {
            let settings = DiamondMinerSettings {
                bid_password: bad.into(),
                ..Default::default()
            };
            let err = write_diamond_miner(
                &path,
                "1AhGNNrHUNaiwS2GWBPR4UuDXjEiDwoE3v",
                &settings,
                Some(8080),
            )
            .unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "password '{bad}'");
            assert!(
                !path.exists(),
                "a refused password must leave no config: '{bad}'"
            );
        }
    }

    #[test]
    fn local_rpc_settings_are_written() {
        let path =
            std::env::temp_dir().join(format!("hacash-fullnode-config-{}.ini", std::process::id()));
        write_hac_miner_only(&path, "wallet", Some(8085)).unwrap();
        let raw = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(path);
        assert!(raw.contains("[server]"));
        assert!(raw.contains("listen = 8085"));
        assert!(raw.contains("bind = 127.0.0.1"));
        assert!(raw.contains("diamond_form = true"));
    }

    #[test]
    fn fresh_hac_and_hacd_configs_get_mainnet_node_section() {
        // A panel-written config on an empty file must join MAINNET. Without [node]
        // (boots + not_find_nodes=false) hacash starts an isolated LOCAL chain
        // (height ~0 -> x16rs repeat=1 -> inflated MH/s, not real mining).
        let path = std::env::temp_dir().join(format!("hacash-node-cfg-{}.ini", std::process::id()));

        let _ = std::fs::remove_file(&path);
        write_hac_miner_only(&path, "1AhGNNrHUNaiwS2GWBPR4UuDXjEiDwoE3v", Some(8080)).unwrap();
        let hac = std::fs::read_to_string(&path).unwrap();
        assert!(hac.contains("[node]"), "HAC config missing [node]:\n{hac}");
        assert!(hac.contains("not_find_nodes = false"), "{hac}");
        assert!(hac.contains("boots = 54.193.49.59:3337"), "{hac}");

        let _ = std::fs::remove_file(&path);
        write_diamond_miner(
            &path,
            "1AhGNNrHUNaiwS2GWBPR4UuDXjEiDwoE3v",
            &DiamondMinerSettings {
                // A real password: the writer refuses a blank or well known one.
                bid_password: "a-real-wallet-password".into(),
                ..Default::default()
            },
            Some(8080),
        )
        .unwrap();
        let hacd = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(
            hacd.contains("[node]"),
            "HACD config missing [node]:\n{hacd}"
        );
        assert!(hacd.contains("not_find_nodes = false"), "{hacd}");
    }

    #[test]
    fn existing_node_section_is_preserved() {
        // An existing [node] (from START-MAINNET.bat or a custom user setup) must not
        // be clobbered or duplicated when the panel rewrites the miner fields.
        let path =
            std::env::temp_dir().join(format!("hacash-keepnode-cfg-{}.ini", std::process::id()));
        std::fs::write(
            &path,
            "[node]\nlisten = 9999\nnot_find_nodes = false\n\n[miner]\nreward = old\n",
        )
        .unwrap();
        write_hac_miner_only(&path, "1NewWallet", Some(8080)).unwrap();
        let raw = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(
            raw.contains("listen = 9999"),
            "custom [node] listen lost:\n{raw}"
        );
        assert_eq!(raw.matches("[node]").count(), 1, "duplicate [node]:\n{raw}");
    }

    #[test]
    fn config_write_replaces_existing_file() {
        let path = std::env::temp_dir().join(format!(
            "hacash-atomic-config-{}-{}.ini",
            std::process::id(),
            TEMP_FILE_NONCE.fetch_add(1, Ordering::Relaxed)
        ));
        write_config(&path, "old").unwrap();
        write_config(&path, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        let _ = std::fs::remove_file(path);
    }

    #[cfg(unix)]
    #[test]
    fn config_file_is_private_on_unix() {
        use std::os::unix::fs::PermissionsExt;

        let path = std::env::temp_dir().join(format!(
            "hacash-private-config-{}-{}.ini",
            std::process::id(),
            TEMP_FILE_NONCE.fetch_add(1, Ordering::Relaxed)
        ));
        write_config(&path, "bid_password = secret").unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let _ = std::fs::remove_file(path);
        assert_eq!(mode, 0o600);
    }
}
