//! The `MKLINK` command's hard-link subset.

use super::{help, paths, session::Session};
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

const SYNTAX_ERROR: &str = "The syntax of the command is incorrect.";

pub(super) const HELP_TEXT: &[u8] = b"MKLINK [[/D] | [/H] | [/J]] link target\n\
\n\
Creates a native symbolic or hard link.\n\
\n\
  /D      Create a directory symbolic link.\n\
  /H      Create a hard link rather than a symbolic link.\n\
  /J      Create a directory junction backed by a native symbolic link.\n\
  link    New virtual file path; it must not already exist.\n\
  target  Virtual target; /H requires a regular file and /J an existing directory.\n\
\n\
Product link kind and the original Windows target are stored durably for\n\
symbolic links and junctions. Stale metadata is not trusted.\n";

#[derive(Clone, Copy)]
enum LinkKind {
    FileSymbolic,
    DirectorySymbolic,
    Hard,
    Junction,
}

impl LinkKind {
    fn record_tag(self) -> u8 {
        match self {
            Self::FileSymbolic => 1,
            Self::DirectorySymbolic => 2,
            Self::Junction => 3,
            Self::Hard => unreachable!("hard links do not have records"),
        }
    }
}

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return help::show(session, b"MKLINK");
    }
    let Some(operands) = paths::file_operands(argument) else {
        session.fail(SYNTAX_ERROR);
        return Ok(());
    };
    let (kind, link_operand, target_operand) = match operands.as_slice() {
        [link, target] => (LinkKind::FileSymbolic, link, target),
        [option, link, target] if option.eq_ignore_ascii_case(b"/D") => {
            (LinkKind::DirectorySymbolic, link, target)
        }
        [option, link, target] if option.eq_ignore_ascii_case(b"/H") => {
            (LinkKind::Hard, link, target)
        }
        [option, link, target] if option.eq_ignore_ascii_case(b"/J") => {
            (LinkKind::Junction, link, target)
        }
        _ => {
            session.fail(SYNTAX_ERROR);
            return Ok(());
        }
    };
    let link_text = match paths::without_quotes(link_operand) {
        Ok(path) => path,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let target_text = match paths::without_quotes(target_operand) {
        Ok(path) => path,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let link = match session.drives.native(&link_text) {
        Ok(path) => path,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let target = match session.drives.native(&target_text) {
        Ok(path) => path,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    if fs::symlink_metadata(&link).is_ok() {
        session.fail("The link path already exists.");
        return Ok(());
    }
    let target_metadata = fs::symlink_metadata(&target).ok();
    if matches!(kind, LinkKind::Hard) {
        return create_hard_link(
            session,
            &link,
            &target,
            &link_text,
            &target_text,
            target_metadata,
        );
    }
    if fs::symlink_metadata(&link).is_ok() {
        session.fail("The link path already exists.");
        return Ok(());
    }
    match kind {
        LinkKind::DirectorySymbolic | LinkKind::Junction
            if target_metadata.as_ref().is_some_and(|metadata| {
                !metadata.is_dir() || metadata.file_type().is_symlink()
            }) =>
        {
            session.fail("The target is not a directory.");
            return Ok(());
        }
        LinkKind::FileSymbolic
            if target_metadata
                .as_ref()
                .is_some_and(|metadata| metadata.is_dir()) =>
        {
            session.fail("Use MKLINK /D to link to a directory.");
            return Ok(());
        }
        LinkKind::Junction if target_metadata.is_none() => {
            session.fail("A junction target must be an existing directory.");
            return Ok(());
        }
        _ => {}
    }
    let native_target = if matches!(kind, LinkKind::Junction) {
        target.clone()
    } else {
        relative_link_target(&link, &target)
    };
    if let Err(error) = std::os::unix::fs::symlink(&native_target, &link) {
        session.fail(&error.to_string());
        return Ok(());
    }
    if let Err(error) = persist_link(session, &link, kind, &target_text) {
        session.fail(&format!(
            "The link was created, but its Windows type and target could not be saved: {error}"
        ));
        return Ok(());
    }
    session.set_status(0);
    session.print(
        format!(
            "{} created for {link_text} <<===>> {target_text}\n",
            match kind {
                LinkKind::FileSymbolic => "symbolic link",
                LinkKind::DirectorySymbolic => "symbolic directory link",
                LinkKind::Junction => "junction",
                LinkKind::Hard => unreachable!(),
            }
        )
        .as_bytes(),
    )
}

fn create_hard_link(
    session: &mut Session,
    link: &Path,
    target: &Path,
    link_text: &str,
    target_text: &str,
    target_metadata: Option<fs::Metadata>,
) -> io::Result<()> {
    let target_metadata = match target_metadata {
        Some(metadata) => metadata,
        None => {
            session.fail("The system cannot find the path specified.");
            return Ok(());
        }
    };
    if !target_metadata.is_file() || target_metadata.file_type().is_symlink() {
        session.fail("The target is not a regular file.");
        return Ok(());
    }
    match fs::hard_link(target, link) {
        Ok(()) => {
            session.set_status(0);
            session.print(
                format!("Hardlink created for {link_text} <<===>> {target_text}\n").as_bytes(),
            )
        }
        Err(error) => {
            session.fail(&error.to_string());
            Ok(())
        }
    }
}

fn relative_link_target(link: &Path, target: &Path) -> PathBuf {
    let Some(parent) = link.parent() else {
        return target.to_owned();
    };
    let base = parent.components().collect::<Vec<_>>();
    let goal = target.components().collect::<Vec<_>>();
    let common = base
        .iter()
        .zip(&goal)
        .take_while(|(left, right)| left == right)
        .count();
    if common == 0 {
        return target.to_owned();
    }
    let mut relative = PathBuf::new();
    for component in &base[common..] {
        if matches!(component, Component::Normal(_)) {
            relative.push("..");
        }
    }
    for component in &goal[common..] {
        relative.push(component.as_os_str());
    }
    relative
}

fn persist_link(
    session: &Session,
    link: &Path,
    kind: LinkKind,
    windows_target: &str,
) -> Result<(), String> {
    let metadata = fs::symlink_metadata(link)
        .map_err(|error| format!("cannot inspect the new link: {error}"))?;
    if !metadata.file_type().is_symlink() {
        return Err("the link changed before its metadata could be saved".into());
    }
    let name = format!("link-{}-{}", metadata.dev(), metadata.ino());
    let payload = encode_link(&metadata, kind, windows_target.as_bytes());
    let store = session.persistent_state("links")?;
    store.write(&name, &payload)?;
    let validated = fs::symlink_metadata(link)
        .map_err(|error| format!("cannot revalidate the new link: {error}"))?;
    if identity(&validated) != identity(&metadata) || !validated.file_type().is_symlink() {
        return Err("the link changed before metadata validation completed".into());
    }
    let stored = store
        .read(&name)?
        .ok_or_else(|| "the link metadata disappeared before validation".to_owned())?;
    let record = decode_link(&stored, &validated)?;
    if record.0 != kind.record_tag() || record.1 != windows_target.as_bytes() {
        return Err("the saved link metadata differs from the created link".into());
    }
    Ok(())
}

pub(crate) fn refresh_record_after_rename(
    session: &Session,
    link: &Path,
    before: &fs::Metadata,
) -> Result<(), String> {
    if !before.file_type().is_symlink() {
        return Ok(());
    }
    let Ok(store) = session.persistent_state("links") else {
        return Ok(());
    };
    let name = format!("link-{}-{}", before.dev(), before.ino());
    let Some(payload) = store.read(&name)? else {
        return Ok(());
    };
    let (kind, target) = match decode_link(&payload, before) {
        Ok(record) => record,
        Err(_) => return Ok(()),
    };
    let current = fs::symlink_metadata(link)
        .map_err(|error| format!("cannot inspect the renamed link: {error}"))?;
    if !current.file_type().is_symlink()
        || current.dev() != before.dev()
        || current.ino() != before.ino()
    {
        return Err("the renamed entry is no longer the tracked link".into());
    }
    let kind_value = match kind {
        1 => LinkKind::FileSymbolic,
        2 => LinkKind::DirectorySymbolic,
        3 => LinkKind::Junction,
        _ => return Err("link metadata contains an unknown kind".into()),
    };
    store.write(&name, &encode_link(&current, kind_value, &target))?;
    let saved = store
        .read(&name)?
        .ok_or_else(|| "updated link metadata disappeared".to_owned())?;
    decode_link(&saved, &current)?;
    Ok(())
}

fn encode_link(metadata: &fs::Metadata, kind: LinkKind, target: &[u8]) -> Vec<u8> {
    let mut output = b"LNK1".to_vec();
    output.extend_from_slice(&metadata.dev().to_le_bytes());
    output.extend_from_slice(&metadata.ino().to_le_bytes());
    output.extend_from_slice(&metadata.ctime().to_le_bytes());
    output.extend_from_slice(&metadata.ctime_nsec().to_le_bytes());
    output.push(kind.record_tag());
    output.extend_from_slice(&(target.len() as u64).to_le_bytes());
    output.extend_from_slice(target);
    output
}

fn identity(metadata: &fs::Metadata) -> (u64, u64, i64, i64) {
    (
        metadata.dev(),
        metadata.ino(),
        metadata.ctime(),
        metadata.ctime_nsec(),
    )
}

fn decode_link(payload: &[u8], current: &fs::Metadata) -> Result<(u8, Vec<u8>), String> {
    if !payload.starts_with(b"LNK1") {
        return Err("link metadata has an unknown format".into());
    }
    let mut rest = &payload[4..];
    let device = take_u64(&mut rest).ok_or("link metadata is truncated")?;
    let inode = take_u64(&mut rest).ok_or("link metadata is truncated")?;
    let ctime = take_u64(&mut rest).ok_or("link metadata is truncated")? as i64;
    let ctime_nsec = take_u64(&mut rest).ok_or("link metadata is truncated")? as i64;
    if identity(current) != (device, inode, ctime, ctime_nsec) {
        return Err("link metadata identity is stale".into());
    }
    let kind = *rest.first().ok_or("link metadata is truncated")?;
    rest = &rest[1..];
    let length = take_u64(&mut rest)
        .ok_or("link metadata is truncated")?
        .try_into()
        .map_err(|_| "link metadata target length is invalid".to_owned())?;
    if length > rest.len() {
        return Err("link metadata is truncated".into());
    }
    let target = rest[..length].to_vec();
    rest = &rest[length..];
    if !rest.is_empty() {
        return Err("link metadata has trailing bytes".into());
    }
    Ok((kind, target))
}

fn take_u64(payload: &mut &[u8]) -> Option<u64> {
    let bytes: [u8; 8] = payload.get(..8)?.try_into().ok()?;
    *payload = &payload[8..];
    Some(u64::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::{decode_link, encode_link, LinkKind};
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn link_records_reject_replaced_symlink_identity() {
        let root = std::env::temp_dir().join(format!(
            "bat-link-record-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        symlink("first", root.join("link")).unwrap();
        let original = fs::symlink_metadata(root.join("link")).unwrap();
        let payload = encode_link(&original, LinkKind::FileSymbolic, b"first");
        assert_eq!(decode_link(&payload, &original).unwrap().0, 1);

        fs::remove_file(root.join("link")).unwrap();
        symlink("second", root.join("link")).unwrap();
        let replacement = fs::symlink_metadata(root.join("link")).unwrap();
        assert!(decode_link(&payload, &replacement).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
