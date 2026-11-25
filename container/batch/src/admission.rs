//! Admission arithmetic over the operator's observable cgroup envelope.

use std::fs;
use std::io;
use std::path::Path;

const MIB: u64 = 1_048_576;

pub(super) fn fits(slots: u64, worker_bytes: u64, available: u64) -> bool {
    worker_bytes
        .checked_add(4 * MIB)
        .and_then(|per_slot| slots.checked_mul(per_slot))
        .and_then(|workers| workers.checked_add(32 * MIB))
        .is_some_and(|total| total <= available)
}

fn counter(path: &Path) -> io::Result<Option<u64>> {
    let data = fs::read_to_string(path)?;
    if data.trim() == "max" {
        return Ok(None);
    }
    data.trim()
        .parse()
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub(super) fn admit(parent: &Path, slots: u64, worker_mib: u64) -> io::Result<()> {
    let parent = parent.canonicalize()?;
    let available = available(&parent)?;
    let bytes = worker_mib
        .checked_mul(MIB)
        .ok_or_else(|| invalid("worker budget overflow"))?;
    if !fits(slots, bytes, available) {
        return Err(invalid(
            "worker ceilings and supervisor headroom exceed available cgroup memory",
        ));
    }
    Ok(())
}

fn available(parent: &Path) -> io::Result<u64> {
    if counter(&parent.join("memory.swap.max"))? != Some(0) {
        return Err(invalid("delegated parent must disable swap"));
    }
    let own_limit = counter(&parent.join("memory.max"))?
        .ok_or_else(|| invalid("delegated parent must have a finite memory cap"))?;
    let mut available = own_limit;
    for level in parent.ancestors() {
        match counter(&level.join("memory.max")) {
            Ok(Some(limit)) => {
                let current = counter(&level.join("memory.current"))?
                    .ok_or_else(|| invalid("invalid memory.current"))?;
                available = available.min(limit.saturating_sub(current));
            }
            Ok(None) => {}
            Err(error) if level != parent && error.kind() == io::ErrorKind::NotFound => break,
            Err(error) => return Err(error),
        }
    }
    Ok(available)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_boundary_and_headroom() {
        let required = 104 * MIB;
        assert!(fits(2, 32 * MIB, required));
        assert!(!fits(2, 32 * MIB, required - 1));
        assert!(!fits(1, 32 * MIB, 32 * MIB));
        assert!(!fits(1, u64::MAX, u64::MAX));
        assert!(!fits(u64::MAX, 32 * MIB, u64::MAX));
    }

    #[test]
    fn tighter_ancestor_and_existing_charges() {
        let root = std::env::temp_dir().join(format!(
            "asl-budget-{}-{}",
            std::process::id(),
            fs::read_to_string("/proc/sys/kernel/random/uuid")
                .unwrap()
                .trim()
        ));
        let parent = root.join("parent");
        fs::create_dir_all(&parent).unwrap();
        fs::write(root.join("memory.max"), "100").unwrap();
        fs::write(root.join("memory.current"), "90").unwrap();
        fs::write(parent.join("memory.max"), "200").unwrap();
        fs::write(parent.join("memory.current"), "50").unwrap();
        fs::write(parent.join("memory.swap.max"), "0").unwrap();
        let result = available(&parent);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(result.unwrap(), 10);
    }
}
