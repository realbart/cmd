//! Calculates the fourth version component from a UTC build time.

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_HOUR: u64 = 3600;

pub fn epoch(manifest: &str) -> Result<u64, &'static str> {
    let mut values = manifest
        .lines()
        .filter_map(|line| line.strip_prefix("build-epoch = "));
    let value = values.next().ok_or("missing build-epoch in Cargo.toml")?;
    if values.next().is_some() {
        return Err("duplicate build-epoch in Cargo.toml");
    }
    value
        .split('#')
        .next()
        .unwrap_or("")
        .trim()
        .parse()
        .map_err(|_| "invalid build-epoch")
}

pub fn hours(epoch: u64, now: u64) -> Result<u16, &'static str> {
    let elapsed = now
        .checked_sub(epoch)
        .ok_or("build clock is before the version epoch")?;
    u16::try_from(elapsed / SECONDS_PER_HOUR)
        .map_err(|_| "build number exceeds 65535; run python3 scripts/rollover-version.py")
}

pub fn current(manifest: &str) -> Result<u16, &'static str> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "invalid build clock")?;
    hours(epoch(manifest)?, now.as_secs())
}
