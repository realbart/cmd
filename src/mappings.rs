//! The mount table: which native directory each Windows location shows.

use crate::configuration::{self, Owner};
use crate::platform;
use crate::text::fold;
use crate::virtual_path::{is_name, VirtualPath};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The command-line option that adds a mount.
pub const MOUNT_OPTION: &str = "-m";

const DEFAULT_LOCATION: &str = "A:\\";
const DEFAULT_NATIVE: &str = "/";

/// The home directory of the account, for `~`; `None` without a usable one.
pub struct Home(pub Option<PathBuf>);

#[derive(Debug, Clone)]
pub struct Mount {
    /// A drive root or a directory below it, such as `C:\Users`.
    pub location: String,
    /// The native directory shown there; `None` if there is nothing.
    pub native: Option<PathBuf>,
}

/// The mounts of a session, the latest defined last.
#[derive(Debug, Clone)]
pub struct MountTable {
    mounts: Vec<Mount>,
}

impl Default for MountTable {
    fn default() -> Self {
        let native = Some(DEFAULT_NATIVE.into());
        Self {
            mounts: vec![Mount {
                location: DEFAULT_LOCATION.into(),
                native,
            }],
        }
    }
}

impl MountTable {
    /// The table of a new session: the default, then the system file, the file
    /// of the user and the `-m` values, each replacing earlier mounts.
    pub fn load(options: &[impl AsRef<OsStr>]) -> Result<Self, String> {
        let home = Home(platform::home_directory());
        let mut table = Self::default();
        table.apply_system_file(Path::new(configuration::SYSTEM_FILE), &home)?;
        if let Some(directory) = &home.0 {
            table.apply_user_file(&directory.join(configuration::USER_FILE), &home)?;
        }
        table.apply_options(options, &home)?;
        Ok(table)
    }

    pub fn mounts(&self) -> &[Mount] {
        &self.mounts
    }

    /// Direct virtual child mounts below `directory`, with latest definition winning.
    pub fn mounted_children(&self, directory: &VirtualPath) -> Vec<(String, Option<PathBuf>)> {
        let mut children = BTreeMap::new();
        for mount in &self.mounts {
            let Some(location) =
                VirtualPath::resolve(&mount.location, directory.drive, VirtualPath::root)
            else {
                continue;
            };
            if location.drive != directory.drive
                || location.names.len() != directory.names.len() + 1
                || !location
                    .names
                    .iter()
                    .zip(&directory.names)
                    .all(|(left, right)| fold(left.as_bytes()) == fold(right.as_bytes()))
            {
                continue;
            }
            let name = location.names.last().expect("one child is required");
            children.insert(fold(name.as_bytes()), (name.clone(), mount.native.clone()));
        }
        children
            .into_values()
            .filter_map(|(name, native)| native.map(|native| (name, Some(native))))
            .collect()
    }

    /// Whether any directory is shown on a drive.
    pub fn has_drive(&self, drive: char) -> bool {
        let drive = drive.to_ascii_uppercase();
        self.mounts
            .iter()
            .any(|mount| mount.native.is_some() && mount.location.starts_with(drive))
    }

    /// The location of the latest mount that shows a directory.
    pub fn latest_location(&self) -> Option<String> {
        let mount = self
            .mounts
            .iter()
            .rev()
            .find(|mount| mount.native.is_some())?;
        Some(mount.location.clone())
    }

    /// The native directory of the deepest mount that holds `path`, and how many
    /// of the names of `path` lead to that mount. Takes over the case of those.
    pub fn native_root(&self, path: &mut VirtualPath) -> Option<(&Path, usize)> {
        let (mount, location) = self
            .mounts
            .iter()
            .filter_map(|mount| {
                let location =
                    VirtualPath::resolve(&mount.location, path.drive, VirtualPath::root)?;
                let holds = location.drive == path.drive
                    && location.names.len() <= path.names.len()
                    && location
                        .names
                        .iter()
                        .zip(&path.names)
                        .all(|(a, b)| fold(a.as_bytes()) == fold(b.as_bytes()));
                holds.then_some((mount, location))
            })
            .max_by_key(|(_, location)| location.names.len())?;
        let depth = location.names.len();
        path.names.splice(..depth, location.names);
        Some((mount.native.as_deref()?, depth))
    }

    /// How Windows writes a native directory or file, such as `A:\usr`: through
    /// the latest mount that shows it. `None` if no mount does, or if a name in
    /// it cannot be written in Windows.
    pub fn windows_path(&self, native: &Path) -> Option<String> {
        self.mounts.iter().rev().find_map(|mount| {
            let below = native.strip_prefix(mount.native.as_ref()?).ok()?;
            let mut path = mount.location.clone();
            for name in below.components() {
                let name = name.as_os_str().to_str().filter(|name| is_name(name))?;
                if !path.ends_with('\\') {
                    path.push('\\');
                }
                path.push_str(name);
            }
            (!self.is_hidden(&path, &mount.location)).then_some(path)
        })
    }

    /// Whether a mount deeper than `through` shows something else at `path`.
    fn is_hidden(&self, path: &str, through: &str) -> bool {
        let path = path.to_lowercase();
        self.mounts.iter().any(|mount| {
            let location = mount.location.to_lowercase();
            location.len() > through.len()
                && path.strip_prefix(&location).is_some_and(|rest| {
                    rest.is_empty() || location.ends_with('\\') || rest.starts_with('\\')
                })
        })
    }

    pub fn apply_system_file(&mut self, file: &Path, home: &Home) -> Result<(), String> {
        self.apply_file(file, Owner::Administrator, home)
    }

    pub fn apply_user_file(&mut self, file: &Path, home: &Home) -> Result<(), String> {
        self.apply_file(file, Owner::User, home)
    }

    fn apply_file(&mut self, file: &Path, owner: Owner, home: &Home) -> Result<(), String> {
        let directory = file.parent();
        let mut defined = Vec::new();
        for entry in configuration::read_mounts(file, owner)? {
            location(&entry.key)
                .and_then(|location| {
                    let native = native_directory(OsStr::new(&entry.value), home, directory)?;
                    self.define(Mount { location, native }, &mut defined)
                })
                .map_err(|reason| format!("{}:{}: {reason}", file.display(), entry.line))?;
        }
        Ok(())
    }

    /// Applies the values of `-m`, each `drive=/native/directory`.
    pub fn apply_options(
        &mut self,
        options: &[impl AsRef<OsStr>],
        home: &Home,
    ) -> Result<(), String> {
        let mut defined = Vec::new();
        for option in options {
            let option = option.as_ref();
            self.apply_option(option, home, &mut defined)
                .map_err(|reason| {
                    format!("{MOUNT_OPTION} {}: {reason}", option.to_string_lossy())
                })?;
        }
        Ok(())
    }

    fn apply_option(
        &mut self,
        option: &OsStr,
        home: &Home,
        defined: &mut Vec<String>,
    ) -> Result<(), String> {
        let bytes = platform::into_bytes(option.to_os_string());
        let equals = bytes
            .iter()
            .position(|&byte| byte == b'=')
            .ok_or("expected drive=directory, such as c=/srv/data")?;
        let location = location(&String::from_utf8_lossy(&bytes[..equals]))?;
        let native = native_directory(&platform::to_os(&bytes[equals + 1..]), home, None)?;
        self.define(Mount { location, native }, defined)
    }

    /// `defined` holds the locations that the same source defined before.
    fn define(&mut self, mount: Mount, defined: &mut Vec<String>) -> Result<(), String> {
        let key = mount.location.to_lowercase();
        if defined.contains(&key) {
            return Err(format!("{} is defined twice", mount.location));
        }
        self.mounts
            .retain(|other| other.location.to_lowercase() != key);
        self.mounts.push(mount);
        defined.push(key);
        Ok(())
    }
}

/// Accepts `c`, `c:`, `C:\` and `C:\dir`, and writes them as `C:\` and `C:\dir`.
fn location(text: &str) -> Result<String, String> {
    let invalid = || format!("'{text}' is not a drive or a directory on a drive");
    let mut characters = text.chars();
    let drive = characters
        .next()
        .filter(char::is_ascii_alphabetic)
        .ok_or_else(invalid)?;
    let rest = characters.as_str();
    let below = match rest.strip_prefix(':').unwrap_or(rest) {
        "" => "",
        path if rest.starts_with(':') => path.strip_prefix('\\').ok_or_else(invalid)?,
        _ => return Err(invalid()),
    };
    let below = below.strip_suffix('\\').unwrap_or(below);
    if !below.is_empty() && !below.split('\\').all(is_name) {
        return Err(invalid());
    }
    Ok(format!("{}:\\{below}", drive.to_ascii_uppercase()))
}

/// The directory that a value names, which must be readable; `None` if empty.
/// A relative path is only accepted with a `base` directory.
fn native_directory(
    value: &OsStr,
    home: &Home,
    base: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    if value.is_empty() {
        return Ok(None);
    }
    let mut path = PathBuf::from(value);
    if let Ok(below) = path.strip_prefix("~") {
        let home = home.0.as_ref().ok_or("there is no home directory for ~")?;
        path = home.components().chain(below.components()).collect();
    }
    if path.is_relative() {
        let base = base.ok_or("the directory must be an absolute path")?;
        path = base.join(path);
    }
    // Reading it tells both whether it is a directory and whether it is allowed.
    fs::read_dir(&path).map_err(|error| {
        format!(
            "{} is not a directory that can be read: {error}",
            path.display()
        )
    })?;
    if path
        .components()
        .any(|component| component == Component::ParentDir)
    {
        path = fs::canonicalize(&path)
            .map_err(|error| format!("cannot resolve {}: {error}", path.display()))?;
    }
    Ok(Some(path))
}
