//! Lock-protected per-user state shared by Bat sessions.

use crate::platform;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const FORMAT: &[u8; 4] = b"BAT1";
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;
const PRIVATE_FILE_MODE: u32 = 0o600;
const BOOT_DIRECTORY_PREFIX: &str = "boot-";
const LOCK_FILE: &str = "lock";
const TEMP_FILE_PREFIX: &str = ".tmp-";
const MAX_TEMP_CREATE_ATTEMPTS: usize = 128;

static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);

/// A user's lock-protected boot-scoped or persistent state directory on one host.
#[derive(Clone)]
pub struct StateStore {
    directory: PathBuf,
    // Keep both inodes alive so replacements cannot reuse their identities.
    original_directory: Arc<File>,
    original_lock: Arc<File>,
}

impl StateStore {
    /// Opens shared state for this host and current boot.
    pub fn open_current(home: &Path) -> Result<Self, String> {
        let host = platform::host_name()
            .map_err(|error| format!("cannot determine the host name: {error}"))?;
        let boot = platform::boot_identity()
            .map_err(|error| format!("cannot determine the boot identity: {error}"))?;
        Self::open(home, &host, &boot)
    }

    /// Opens persistent state shared across boots for one host and namespace.
    pub fn open_persistent_current(home: &Path, namespace: &str) -> Result<Self, String> {
        let host = platform::host_name()
            .map_err(|error| format!("cannot determine the host name: {error}"))?;
        Self::open_persistent(home, &host, namespace)
    }

    /// Opens or initializes `~/.bat/run/<host>/boot-<boot>` for one boot.
    pub fn open(home: &Path, host: &str, boot: &str) -> Result<Self, String> {
        validate_name(host)?;
        validate_name(boot)?;
        let bat = private_directory(home.join(".bat"), ".bat")?;
        let run = private_directory(bat.join("run"), "run")?;
        let host_directory = private_directory(run.join(host), host)?;
        reject_legacy_layout(&host_directory)?;
        let boot_directory = format!("{BOOT_DIRECTORY_PREFIX}{boot}");
        let directory = private_directory(host_directory.join(&boot_directory), &boot_directory)?;
        Self::from_directory(directory)
    }

    /// Opens or initializes `~/.bat/<namespace>/<host>` for persistent state.
    pub fn open_persistent(home: &Path, host: &str, namespace: &str) -> Result<Self, String> {
        validate_name(host)?;
        validate_name(namespace)?;
        let bat = private_directory(home.join(".bat"), ".bat")?;
        let category = private_directory(bat.join(namespace), namespace)?;
        let directory = private_directory(category.join(host), host)?;
        Self::from_directory(directory)
    }

    fn from_directory(directory: PathBuf) -> Result<Self, String> {
        let original_directory = Arc::new(
            platform::open_directory_no_follow(&directory)
                .map_err(|error| format!("cannot open shared-state directory: {error}"))?,
        );
        validate_directory(&directory, &original_directory)?;
        let original_lock = Arc::new(open_lock_file(&directory, None)?);
        validate_directory(&directory, &original_directory)?;
        Ok(Self {
            directory,
            original_directory,
            original_lock,
        })
    }

    pub fn path(&self) -> &Path {
        &self.directory
    }

    pub fn read(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        validate_state_name(name)?;
        let mut lock = self.lock()?;
        let result = self.read_under_lock(name).and_then(|value| {
            validate_directory(&self.directory, &self.original_directory)?;
            Ok(value)
        });
        let unlocked = platform::unlock(&mut lock)
            .map_err(|error| format!("cannot unlock shared state: {error}"));
        match (result, unlocked) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(error), _) => Err(error),
            (Ok(_), Err(error)) => Err(error),
        }
    }

    pub fn write(&self, name: &str, payload: &[u8]) -> Result<(), String> {
        validate_state_name(name)?;
        let mut lock = self.lock()?;
        let result = self.write_atomic_under_lock(name, payload);
        let unlocked = platform::unlock(&mut lock)
            .map_err(|error| format!("cannot unlock shared state: {error}"));
        result.and(unlocked)
    }

    /// Runs a read-modify-write operation while holding the shared-state lock.
    pub fn update(
        &self,
        name: &str,
        change: impl FnOnce(Option<&[u8]>) -> Result<Vec<u8>, String>,
    ) -> Result<(), String> {
        validate_state_name(name)?;
        let mut lock = self.lock()?;
        let result = (|| {
            let payload = self.read_under_lock(name)?;
            let next = change(payload.as_deref())?;
            self.write_atomic_under_lock(name, &next)
        })();
        let unlocked = platform::unlock(&mut lock)
            .map_err(|error| format!("cannot unlock shared state: {error}"));
        result.and(unlocked)
    }

    fn open_lock(&self) -> Result<File, String> {
        open_lock_file(&self.directory, Some(&self.original_lock))
    }

    fn lock(&self) -> Result<File, String> {
        validate_directory(&self.directory, &self.original_directory)?;
        let mut lock = self.open_lock()?;
        platform::lock_exclusive(&mut lock)
            .map_err(|error| format!("cannot lock shared state: {error}"))?;
        validate_directory(&self.directory, &self.original_directory)?;
        self.validate_locked_file(&lock)?;
        Ok(lock)
    }

    fn validate_locked_file(&self, lock: &File) -> Result<(), String> {
        let locked = lock
            .metadata()
            .map_err(|error| format!("cannot inspect locked shared-state lock: {error}"))?;
        let current = fs::symlink_metadata(self.directory.join(LOCK_FILE))
            .map_err(|error| format!("cannot inspect shared-state lock path: {error}"))?;
        if !platform::has_one_link(&locked)
            || !current.file_type().is_file()
            || !platform::same_file(&locked, &current)
        {
            return Err("shared-state lock was replaced or unlinked while waiting".into());
        }
        Ok(())
    }

    fn write_atomic_under_lock(&self, name: &str, payload: &[u8]) -> Result<(), String> {
        validate_directory(&self.directory, &self.original_directory)?;
        self.read_under_lock(name)?;
        let (temp, mut file) = self.create_temporary_file()?;
        self.write_and_replace(&mut file, &temp, name, payload)
            .map_err(|error| {
                format!(
                    "{error}; temporary file {temp} left in the original shared-state directory"
                )
            })?;
        self.original_directory.sync_all().map_err(|error| {
            format!("shared state was committed but cannot sync its directory: {error}")
        })?;
        validate_directory(&self.directory, &self.original_directory).map_err(|error| {
            format!("shared state was committed to the original directory, but {error}")
        })
    }

    fn write_and_replace(
        &self,
        file: &mut File,
        temp: &str,
        name: &str,
        payload: &[u8],
    ) -> Result<(), String> {
        let mut contents = FORMAT.to_vec();
        contents.extend_from_slice(payload);
        file.write_all(&contents)
            .and_then(|_| file.sync_all())
            .map_err(|error| format!("cannot write shared state: {error}"))?;
        validate_directory(&self.directory, &self.original_directory)?;
        platform::rename_state_file(&self.original_directory, temp, name)
            .map_err(|error| format!("cannot replace shared state: {error}"))
    }

    fn create_temporary_file(&self) -> Result<(String, File), String> {
        for _ in 0..MAX_TEMP_CREATE_ATTEMPTS {
            let number = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let name = format!("{TEMP_FILE_PREFIX}{}-{number}", std::process::id());
            let result =
                platform::create_state_file(&self.original_directory, &name, PRIVATE_FILE_MODE);
            match result {
                Ok(file) => return Ok((name, file)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(format!(
                        "cannot create shared state temporary file: {error}"
                    ));
                }
            }
        }
        Err(format!(
            "cannot create shared state temporary file: {MAX_TEMP_CREATE_ATTEMPTS} names already exist"
        ))
    }

    fn read_under_lock(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        read_optional(&self.original_directory, name, &self.directory.join(name))
    }
}

fn validate_directory(path: &Path, original: &File) -> Result<(), String> {
    let original = original
        .metadata()
        .map_err(|error| format!("cannot inspect original shared-state directory: {error}"))?;
    let current = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect shared-state directory: {error}"))?;
    if !current.is_dir() || !platform::same_file(&original, &current) {
        return Err("shared-state directory was replaced".into());
    }
    if !platform::is_private(&original) || original.mode() & 0o777 != PRIVATE_DIRECTORY_MODE {
        return Err("shared-state directory is not private".into());
    }
    Ok(())
}

fn open_lock_file(directory: &Path, original: Option<&File>) -> Result<File, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(original.is_none())
        .truncate(false)
        .mode(PRIVATE_FILE_MODE)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(directory.join(LOCK_FILE))
        .map_err(|error| format!("cannot open shared-state lock: {error}"))?;
    let metadata = file
        .metadata()
        .map_err(|error| format!("cannot inspect shared-state lock: {error}"))?;
    if let Some(original) = original {
        let original_metadata = original
            .metadata()
            .map_err(|error| format!("cannot inspect original shared-state lock: {error}"))?;
        if !platform::same_file(&metadata, &original_metadata) {
            return Err("shared-state lock was replaced".into());
        }
    }
    if !metadata.is_file() || !platform::is_private(&metadata) {
        return Err("shared-state lock is not private".into());
    }
    if !platform::has_one_link(&metadata) {
        return Err("shared-state lock has multiple hard links or was unlinked".into());
    }
    file.set_permissions(fs::Permissions::from_mode(PRIVATE_FILE_MODE))
        .map_err(|error| format!("cannot protect shared-state lock: {error}"))?;
    Ok(file)
}

fn private_directory(path: PathBuf, label: &str) -> Result<PathBuf, String> {
    let protected = match fs::symlink_metadata(&path) {
        Ok(metadata) => Some(protect_existing_directory(&path, label, &metadata)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Err(error) = fs::DirBuilder::new()
                .mode(PRIVATE_DIRECTORY_MODE)
                .create(&path)
            {
                if error.kind() != std::io::ErrorKind::AlreadyExists {
                    return Err(format!("cannot create private directory {label}: {error}"));
                }
            }
            None
        }
        Err(error) => {
            return Err(format!("cannot inspect private directory {label}: {error}"));
        }
    };
    let metadata = fs::symlink_metadata(&path)
        .map_err(|error| format!("cannot inspect private directory {label}: {error}"))?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!("private path {label} is not a directory"));
    }
    if let Some(directory) = protected {
        let opened = directory
            .metadata()
            .map_err(|error| format!("cannot inspect private directory {label}: {error}"))?;
        if !platform::same_file(&opened, &metadata) {
            return Err(format!("private directory {label} was replaced"));
        }
    }
    if !platform::is_private(&metadata) {
        return Err(format!(
            "private directory {label} is not owned by this user"
        ));
    }
    if metadata.mode() & 0o777 != PRIVATE_DIRECTORY_MODE {
        return Err(format!("private directory {label} is not mode 0700"));
    }
    Ok(path)
}

fn protect_existing_directory(
    path: &Path,
    label: &str,
    expected: &Metadata,
) -> Result<File, String> {
    if !expected.is_dir() {
        return Err(format!("private path {label} is not a directory"));
    }
    let directory = platform::open_directory_for_permissions(path)
        .map_err(|error| format!("cannot open private directory {label}: {error}"))?;
    let opened = directory
        .metadata()
        .map_err(|error| format!("cannot inspect private directory {label}: {error}"))?;
    if !platform::same_file(expected, &opened) {
        return Err(format!("private directory {label} was replaced"));
    }
    if !platform::is_owned_by_current_user(&opened) {
        return Err(format!(
            "private directory {label} is owned by another user"
        ));
    }
    platform::protect_directory(&directory, PRIVATE_DIRECTORY_MODE)
        .map_err(|error| format!("cannot protect private directory {label}: {error}"))?;
    Ok(directory)
}

fn reject_legacy_layout(host: &Path) -> Result<(), String> {
    let entries = fs::read_dir(host)
        .map_err(|error| format!("cannot scan shared-state host directory: {error}"))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read shared-state entry: {error}"))?;
        let is_boot_directory = entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with(BOOT_DIRECTORY_PREFIX))
            && entry
                .file_type()
                .map_err(|error| format!("cannot inspect shared-state entry: {error}"))?
                .is_dir();
        if !is_boot_directory {
            return Err(format!(
                "legacy or unrecognized shared state in {}; manual migration required",
                host.display()
            ));
        }
    }
    Ok(())
}

fn validate_state_name(name: &str) -> Result<(), String> {
    validate_name(name)?;
    if name == LOCK_FILE || name.starts_with(TEMP_FILE_PREFIX) {
        return Err(format!("reserved shared-state name '{name}'"));
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        Err(format!("invalid shared-state name '{name}'"))
    } else {
        Ok(())
    }
}

fn read_optional(directory: &File, name: &str, path: &Path) -> Result<Option<Vec<u8>>, String> {
    let mut file = match platform::open_state_file(directory, name) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot open {}: {error}", path.display())),
    };
    let metadata = file
        .metadata()
        .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!(
            "shared state file {} is not a regular file",
            path.display()
        ));
    }
    if !platform::is_private(&metadata) {
        return Err(format!(
            "shared state file {} is not private",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let payload = bytes
        .strip_prefix(FORMAT)
        .ok_or_else(|| format!("unknown format in shared state file {}", path.display()))?;
    Ok(Some(payload.to_vec()))
}
