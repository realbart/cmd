//! Shared `%~` and FOR path modifier expansion.

use super::UnsupportedModifier;
use crate::drives::Drives;

pub(crate) fn apply(
    drives: &Drives,
    value: &[u8],
    modifiers: &[u8],
    full_override: Option<&[u8]>,
) -> Result<Vec<u8>, UnsupportedModifier> {
    let modifiers = modifiers
        .iter()
        .map(|modifier| modifier.to_ascii_lowercase())
        .collect::<Vec<_>>();
    if modifiers
        .iter()
        .any(|modifier| !matches!(modifier, b'f' | b'd' | b'p' | b'n' | b'x' | b'z'))
    {
        return Err(UnsupportedModifier);
    }
    let value = String::from_utf8_lossy(value);
    let value = value.trim_matches('"');
    let shown = match full_override {
        Some(full) => String::from_utf8_lossy(full).into_owned(),
        None => drives.shown(value).unwrap_or_else(|_| value.to_owned()),
    };
    let normalized = shown.replace('/', "\\");
    let slash = normalized.rfind('\\');
    let (drive_path, name) = slash.map_or(("", normalized.as_str()), |index| {
        (&normalized[..=index], &normalized[index + 1..])
    });
    let dot = name.rfind('.');
    let stem = dot.map_or(name, |index| &name[..index]);
    let extension = dot.map_or("", |index| &name[index..]);
    let drive = if normalized.get(1..2).is_some_and(|colon| colon == ":") {
        &normalized[..2]
    } else {
        ""
    };
    let path = drive_path.strip_prefix(drive).unwrap_or(drive_path);
    if modifiers.len() == 1 && modifiers[0] == b'z' {
        let size = drives
            .native(value)
            .ok()
            .and_then(|path| path.metadata().ok())
            .filter(|metadata| metadata.is_file())
            .map(|metadata| metadata.len().to_string())
            .unwrap_or_default();
        return Ok(size.into_bytes());
    }
    if !modifiers
        .iter()
        .any(|modifier| matches!(modifier, b'd' | b'p' | b'n' | b'x'))
    {
        return Ok(normalized.into_bytes());
    }
    let mut result = String::new();
    if modifiers.contains(&b'd') {
        result.push_str(drive);
    }
    if modifiers.contains(&b'p') {
        result.push_str(path);
    }
    if modifiers.contains(&b'n') {
        result.push_str(stem);
    }
    if modifiers.contains(&b'x') {
        result.push_str(extension);
    }
    Ok(result.into_bytes())
}
