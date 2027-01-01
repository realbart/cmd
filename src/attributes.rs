//! Boot-scoped product attributes bound to filesystem entry identity.

use crate::shared_state::StateStore;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

const FORMAT: &[u8; 3] = b"AT1";
const DEFAULT: u8 = 2;

pub fn state_name(metadata: &fs::Metadata) -> String {
    format!("attr-{}-{}", metadata.dev(), metadata.ino())
}

pub fn effective_hidden(
    store: Option<&StateStore>,
    path: &Path,
    name: &str,
) -> Result<bool, String> {
    let fallback = name.starts_with('.');
    let Some(store) = store else {
        return Ok(fallback);
    };
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect attribute target: {error}"))?;
    let Some(payload) = store.read(&state_name(&metadata))? else {
        return Ok(fallback);
    };
    match decode(&payload, &metadata) {
        Some(DEFAULT) | None => Ok(fallback),
        Some(value) => Ok(value != 0),
    }
}

pub fn set_hidden(store: &StateStore, path: &Path, name: &str, hidden: bool) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect attribute target: {error}"))?;
    let value = if hidden == name.starts_with('.') {
        DEFAULT
    } else if hidden {
        1
    } else {
        0
    };
    let mut payload = FORMAT.to_vec();
    payload.extend_from_slice(&metadata.ctime().to_le_bytes());
    payload.extend_from_slice(&metadata.ctime_nsec().to_le_bytes());
    payload.push(value);
    store.write(&state_name(&metadata), &payload)?;
    let current = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot revalidate attribute target: {error}"))?;
    if state_name(&metadata) != state_name(&current)
        || metadata.ctime() != current.ctime()
        || metadata.ctime_nsec() != current.ctime_nsec()
    {
        return Err("attribute target changed while state was saved".into());
    }

    Ok(())
}

pub fn refresh(store: &StateStore, path: &Path, before: &fs::Metadata) -> Result<(), String> {
    let Some(payload) = store.read(&state_name(before))? else {
        return Ok(());
    };
    let Some(value) = decode(&payload, before) else {
        return Ok(());
    };
    let current = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect renamed attribute target: {error}"))?;
    if current.dev() != before.dev() || current.ino() != before.ino() {
        return Err("renamed attribute target has different identity".into());
    }
    let mut next = FORMAT.to_vec();
    next.extend_from_slice(&current.ctime().to_le_bytes());
    next.extend_from_slice(&current.ctime_nsec().to_le_bytes());
    next.push(value);
    store.write(&state_name(&current), &next)
}

fn decode(payload: &[u8], metadata: &fs::Metadata) -> Option<u8> {
    if !payload.starts_with(FORMAT) || payload.len() != FORMAT.len() + 17 {
        return None;
    }
    let rest = &payload[FORMAT.len()..];
    let ctime = i64::from_le_bytes(rest[..8].try_into().ok()?);
    let ctime_nsec = i64::from_le_bytes(rest[8..16].try_into().ok()?);
    let value = rest[16];
    (ctime == metadata.ctime() && ctime_nsec == metadata.ctime_nsec()).then_some(value)
}
