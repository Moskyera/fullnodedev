//! Offline recovery must never enter a normal settlement or open a wallet.
use hbit_pool::{acquire_settle_lock, pool_state_path, settle_lock_path};
use std::fs;
use std::process::Command;

#[test]
fn acknowledgment_is_standalone_offline_and_preserves_the_checkpoint() {
    let path = std::env::temp_dir().join(format!("hbit-ack-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let wallet = path.join("placeholder").to_string_lossy().into_owned();
    let state = pool_state_path(&wallet);
    let checkpoint = br#"{"schema":1,"order":[],"settle_pending_txs":[],"immature":[]}"#;
    fs::write(&state, checkpoint).unwrap();
    let hash = [0xacu8; 32];
    let mut lock = acquire_settle_lock(&wallet).unwrap();
    lock.prepare_for_blocks().unwrap();
    lock.halt_for_block(17, &hash).unwrap();
    drop(lock);

    let acknowledge = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_hbit-pool-payout"))
            .current_dir(&path)
            .env_remove("HBIT_WALLET_PASSWORD")
            .env_remove("HBIT_WALLET_PASSWORD_FILE")
            .args([
                "--acknowledge-reconciled-block",
                &wallet,
                &hex::encode(hash),
            ])
            .args(extra)
            .output()
            .unwrap()
    };
    assert!(!acknowledge(&["--commit"]).status.success());
    assert!(acquire_settle_lock(&wallet).is_err());
    let result = acknowledge(&[]);
    assert!(result.status.success(), "{:?}", result.stderr);
    assert!(String::from_utf8_lossy(&result.stdout).contains("No payment was made"));
    assert!(!acknowledge(&[]).status.success());
    assert!(!std::path::Path::new(&wallet).exists());
    assert_eq!(fs::read(&state).unwrap(), checkpoint);
    assert!(acquire_settle_lock(&wallet).is_ok());
    fs::remove_file(state).unwrap();
    fs::remove_file(settle_lock_path(&wallet)).unwrap();
    fs::remove_dir(path).unwrap();
}
