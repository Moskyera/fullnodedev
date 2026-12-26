//! An emergency halt lives in the settlement lock, outside the snapshot that
//! failed. Keep its inode locked throughout. Renaming it would let a second
//! settler lock a replacement while the first is still running.
use super::{
    SettleLock, StateFile, acquire_raw_settle_lock, classify_state_file, fsync_parent_dir,
    pool_state_path,
};
use std::io::{self, Read, Seek, Write};

const CLEAR: [u8; 96] = [b'.'; 96];

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn record(height: u64, hash: &[u8; 32]) -> [u8; 96] {
    format!("HBIT HALT {height:020} {}\n", hex::encode(hash))
        .as_bytes()
        .try_into()
        .expect("fixed-width block record")
}

impl SettleLock {
    // The fallback must still be at the exact name a restart will open.
    // Also avoid writing recovery data through a symlink or a hard link.
    pub(super) fn check_path(&self) -> io::Result<()> {
        let entry = std::fs::symlink_metadata(&self.path)?;
        if !entry.is_file() {
            return Err(invalid("The settlement lock must be a regular file."));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let held = self.file.metadata()?;
            if entry.nlink() != 1 || entry.dev() != held.dev() || entry.ino() != held.ino() {
                return Err(invalid("The settlement lock was linked or replaced."));
            }
        }
        Ok(())
    }

    fn incident(&mut self) -> io::Result<Option<(u64, [u8; 32])>> {
        let malformed = || {
            invalid(format!(
                "Unreadable accounting halt in {}. Preserve the file and reconcile the ledger before recovery.",
                self.path
            ))
        };
        let length = self.file.metadata()?.len();
        if length == 0 {
            return Ok(None);
        } // legacy lock without a recovery record
        if length != CLEAR.len() as u64 {
            return Err(malformed());
        }
        let mut bytes = [0; CLEAR.len()];
        self.file.rewind()?;
        self.file.read_exact(&mut bytes)?;
        if bytes == CLEAR {
            return Ok(None);
        }
        let height = std::str::from_utf8(&bytes[10..30])
            .ok()
            .and_then(|n| n.parse().ok())
            .ok_or_else(malformed)?;
        let mut hash = [0; 32];
        hex::decode_to_slice(&bytes[31..95], &mut hash).map_err(|_| malformed())?;
        if bytes != record(height, &hash) {
            return Err(malformed());
        }
        Ok(Some((height, hash)))
    }

    pub(super) fn check_accounting(&mut self) -> io::Result<()> {
        if let Some((height, hash)) = self.incident()? {
            return Err(invalid(format!(
                "ACCOUNTING HALTED at block {height} ({}). Preserve {}. Reconcile all affected blocks and payments per POOL-OPERATOR.md before restarting.",
                hex::encode(hash),
                self.path
            )));
        }
        Ok(())
    }

    fn overwrite(&mut self, bytes: &[u8; 96]) -> io::Result<()> {
        self.check_path()?;
        self.file.rewind()?;
        self.file.write_all(bytes)?;
        self.file.sync_all()
    }

    /// Allocate the emergency record before taking work. A full volume can
    /// still allow an overwrite of an existing block. A failed fsync is fatal.
    pub fn prepare_for_blocks(&mut self) -> io::Result<()> {
        self.check_accounting()?;
        if self.file.metadata()?.len() == 0 {
            self.overwrite(&CLEAR)?;
        } else {
            self.file.sync_all()?;
        }
        fsync_parent_dir(&self.path)
    }

    /// Serialize callers and preserve the first affected block for review.
    /// Always sync again, even if an earlier write returned a flush error.
    pub fn halt_for_block(&mut self, height: u64, hash: &[u8; 32]) -> io::Result<()> {
        if self.incident()?.is_none() {
            self.overwrite(&record(height, hash))?;
        } else {
            self.file.sync_all()?;
        }
        self.check_path()?;
        if self.incident()?.is_none() {
            return Err(invalid("Cannot confirm the block accounting halt."));
        }
        Ok(())
    }
}

/// Separate, offline operator action. It never opens a key, edits accounting,
/// contacts the node, or pays a miner. Matching the incident is necessary but
/// the operator must independently reconcile the chain and the restored ledger.
pub fn acknowledge_block_reconciliation(wallet: &str, hash: &str) -> io::Result<()> {
    let mut lock = acquire_raw_settle_lock(wallet, false)?;
    let (_, expected) = lock
        .incident()?
        .ok_or_else(|| invalid("No accounting halt to acknowledge."))?;
    if hash != hex::encode(expected) {
        return Err(invalid(
            "The supplied hash does not match the recorded block.",
        ));
    }
    let path = pool_state_path(wallet);
    let StateFile::Readable(state) = classify_state_file(&path) else {
        return Err(invalid("Restore and reconcile a readable ledger first."));
    };
    for key in ["order", "settle_pending_txs", "immature"] {
        if !state[key].is_array() {
            return Err(invalid(format!(
                "Missing or invalid {key} in the restored ledger."
            )));
        }
    }
    // Require a writable, durable checkpoint before acknowledging anything.
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)?
        .sync_all()?;
    fsync_parent_dir(&path)?;
    lock.overwrite(&CLEAR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{acquire_settle_lock, settle_lock_path};
    use std::fs;

    fn wallet(tag: &str) -> String {
        std::env::temp_dir()
            .join(format!("hbit-recovery-{tag}-{}", std::process::id()))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn an_existing_ledger_survives_upgrade_and_only_a_reconciled_halt_can_clear() {
        let wallet = wallet("restart");
        let lock_path = settle_lock_path(&wallet);
        let state = pool_state_path(&wallet);
        let body = br#"{"schema":1,"order":[],"settle_pending_txs":[],"immature":[]}"#;
        fs::write(&lock_path, []).unwrap();
        fs::write(&state, body).unwrap();
        let mut server = acquire_settle_lock(&wallet).unwrap();
        server.prepare_for_blocks().unwrap();
        assert_eq!(server.file.metadata().unwrap().len(), CLEAR.len() as u64);
        assert_eq!(fs::read(&state).unwrap(), body);
        let hash = [0x3c; 32];
        server.halt_for_block(123, &hash).unwrap();
        // A second failure cannot erase the first incident.
        server.halt_for_block(124, &[0x11; 32]).unwrap();
        assert!(acknowledge_block_reconciliation(&wallet, &hex::encode(hash)).is_err());
        drop(server);
        let error = acquire_settle_lock(&wallet).err().unwrap().to_string();
        assert!(error.contains("123") && error.contains(&hex::encode(hash)));
        assert!(acknowledge_block_reconciliation(&wallet, &hex::encode([0x11; 32])).is_err());
        fs::remove_file(&state).unwrap();
        assert!(acknowledge_block_reconciliation(&wallet, &hex::encode(hash)).is_err());
        for invalid in [b"{}".as_slice(), b"broken"] {
            fs::write(&state, invalid).unwrap();
            assert!(acknowledge_block_reconciliation(&wallet, &hex::encode(hash)).is_err());
            assert!(acquire_settle_lock(&wallet).is_err());
        }
        fs::write(&state, body).unwrap();
        acknowledge_block_reconciliation(&wallet, &hex::encode(hash)).unwrap();
        assert!(acknowledge_block_reconciliation(&wallet, &hex::encode(hash)).is_err());
        assert_eq!(fs::read(&state).unwrap(), body);
        assert!(!std::path::Path::new(&wallet).exists());
        acquire_settle_lock(&wallet)
            .unwrap()
            .prepare_for_blocks()
            .unwrap();
        fs::remove_file(&state).unwrap();
        fs::remove_file(&lock_path).unwrap();
    }

    #[test]
    fn a_replaced_lock_cannot_claim_a_persisted_halt() {
        let wallet = wallet("replaced");
        let lock_path = settle_lock_path(&wallet);
        let mut server = acquire_settle_lock(&wallet).unwrap();
        server.prepare_for_blocks().unwrap();
        let other = format!("{lock_path}.other");
        fs::rename(&lock_path, &other).unwrap();
        assert!(server.halt_for_block(1, &[1; 32]).is_err());
        drop(server);
        fs::remove_file(other).unwrap();
    }

    #[test]
    fn partial_or_unknown_emergency_records_are_never_treated_as_clean() {
        let wallet = wallet("partial");
        let lock_path = settle_lock_path(&wallet);
        for broken in [b"HBIT HALT".as_slice(), &[0u8; 96], &[b'.'; 97]] {
            fs::write(&lock_path, broken).unwrap();
            assert!(acquire_settle_lock(&wallet).is_err());
            assert!(acknowledge_block_reconciliation(&wallet, &"00".repeat(32)).is_err());
            assert_eq!(fs::read(&lock_path).unwrap(), broken);
        }
        fs::remove_file(&lock_path).unwrap();
    }
}
