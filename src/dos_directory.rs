//! Finds the DOS directory: the one that holds our `cmd.exe`.

use crate::{module_file, platform};
use std::fs;
use std::path::{Path, PathBuf};

const COMMAND_FILE: &str = "cmd.exe";

/// Searches `root` and everything below it, level by level and by name, without
/// following symlinked directories.
pub fn find(root: &Path) -> Option<PathBuf> {
    let mut level = vec![root.to_owned()];
    while !level.is_empty() {
        let mut below = Vec::new();
        for directory in level {
            let (files, directories) = entries(&directory);
            if files.iter().any(|file| is_our_cmd(file)) {
                return Some(directory);
            }
            below.extend(directories);
        }
        level = below;
    }
    None
}

/// The files and real subdirectories, each sorted by name. A directory that cannot
/// be read is empty here: nothing in it could be used either.
fn entries(directory: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut files = Vec::new();
    let mut directories = Vec::new();
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => directories.push(entry.path()),
            Ok(_) => files.push(entry.path()),
            Err(_) => {}
        }
    }
    files.sort();
    directories.sort();
    (files, directories)
}

fn is_our_cmd(path: &Path) -> bool {
    let named_cmd =
        path.file_name().is_some_and(|name| name.eq_ignore_ascii_case(COMMAND_FILE));
    // Checking the kind first keeps a pipe or device from blocking the read.
    named_cmd
        && fs::metadata(path)
            .is_ok_and(|metadata| metadata.is_file() && platform::is_protected(&metadata))
        && fs::read(path).is_ok_and(|contents| module_file::is_cmd(&contents))
}
