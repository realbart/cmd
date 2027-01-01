//! Shared, lock-protected state files.

mod common;

use bat::shared_state::StateStore;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);
const WORKER_ROLE: &str = "BAT_SHARED_STATE_TEST_ROLE";
const WORKER_HOME: &str = "BAT_SHARED_STATE_TEST_HOME";
const WORKER_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const PROCESS_COUNT: usize = 4;
const WRITES_PER_PROCESS: usize = 5;
const STAGED_TEMPORARY_NAMES: usize = 1024;
#[cfg(target_os = "linux")]
const INTERRUPTED_FILE_LIMIT: libc::rlim_t = 4096;
#[cfg(target_os = "linux")]
const INTERRUPTED_PAYLOAD_SIZE: usize = 64 * 1024;

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let number = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("bat-shared-state-{}-{number}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn counter(payload: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let value = match payload {
        None => 0,
        Some(bytes) => u64::from_le_bytes(bytes.try_into().unwrap()),
    };
    Ok((value + 1).to_le_bytes().to_vec())
}

fn value(payload: &[u8]) -> u64 {
    u64::from_le_bytes(payload.try_into().unwrap())
}

#[test]
fn state_files_are_private_atomic_and_concurrent_updates_are_not_lost() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();

    let threads = (0..8)
        .map(|_| {
            let store = store.clone();
            thread::spawn(move || store.update("subst", counter))
        })
        .collect::<Vec<_>>();
    for thread in threads {
        thread.join().unwrap().unwrap();
    }

    let payload = store.read("subst").unwrap();
    assert_eq!(payload.as_deref().map(value), Some(8));
    let metadata = fs::metadata(store.path()).unwrap();
    assert_eq!(metadata.mode() & 0o777, 0o700);
}

#[test]
fn persistent_namespaces_survive_store_reopen_and_keep_hosts_separate() {
    let root = TestDirectory::new();
    let first = StateStore::open_persistent(&root.0, "host-a", "history").unwrap();
    first.update("history", counter).unwrap();
    drop(first);

    let reopened = StateStore::open_persistent(&root.0, "host-a", "history").unwrap();
    assert_eq!(
        reopened.read("history").unwrap().as_deref().map(value),
        Some(1)
    );
    let other = StateStore::open_persistent(&root.0, "host-b", "history").unwrap();
    assert!(other.read("history").unwrap().is_none());
    for store in [&reopened, &other] {
        let metadata = fs::metadata(store.path()).unwrap();
        assert_eq!(metadata.mode() & 0o777, 0o700);
    }
}

#[test]
fn concurrent_sessions_can_create_the_same_boot_directory() {
    let root = TestDirectory::new();
    let barrier = Arc::new(Barrier::new(8));
    let threads = (0..8)
        .map(|_| {
            let home = root.0.clone();
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                StateStore::open(&home, "linux-host", "boot-a")
                    .and_then(|store| store.update("subst", counter))
            })
        })
        .collect::<Vec<_>>();
    for thread in threads {
        thread.join().unwrap().unwrap();
    }

    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    assert_eq!(store.read("subst").unwrap().as_deref().map(value), Some(8));
}

fn worker(home: &std::path::Path, role: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "shared_state_subprocess_worker", "--nocapture"])
        .env(WORKER_ROLE, role)
        .env(WORKER_HOME, home);
    command
}

fn exercise_name_exhaustion(store: &StateStore) {
    let paths = (0..STAGED_TEMPORARY_NAMES)
        .map(|number| {
            store
                .path()
                .join(format!(".tmp-{}-{number}", std::process::id()))
        })
        .collect::<Vec<_>>();
    for path in &paths {
        fs::write(path, b"preserve").unwrap();
    }

    let error = store.write("subst", b"new").unwrap_err();
    let attempts: usize = error
        .strip_prefix("cannot create shared state temporary file: ")
        .and_then(|message| message.strip_suffix(" names already exist"))
        .expect("expected a bounded exhaustion error")
        .parse()
        .unwrap();
    assert!(attempts > 0 && attempts <= STAGED_TEMPORARY_NAMES / 2);
    assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"old"[..]));

    let available = attempts * 2 - 1;
    fs::remove_file(&paths[available]).unwrap();
    store
        .write("subst", b"new")
        .expect("last retry should succeed");
    for (index, path) in paths.iter().enumerate() {
        if index != available {
            assert_eq!(fs::read(path).unwrap(), b"preserve");
        }
    }
}

#[test]
fn shared_state_subprocess_worker() {
    let Some(role) = std::env::var_os(WORKER_ROLE) else {
        return;
    };
    let home = PathBuf::from(std::env::var_os(WORKER_HOME).unwrap());
    #[cfg(target_os = "linux")]
    if role == "directory-permission-race" {
        assert!(StateStore::open(&home, "linux-host", "boot-a").is_err());
        return;
    }
    let store = StateStore::open(&home, "linux-host", "boot-a").unwrap();
    match role.to_str().unwrap() {
        "collision" => {
            let stale = (0..3)
                .map(|number| {
                    store
                        .path()
                        .join(format!(".tmp-{}-{number}", std::process::id()))
                })
                .collect::<Vec<_>>();
            for path in &stale {
                fs::write(path, b"left by interrupted writer").unwrap();
            }
            store
                .write("subst", b"new")
                .expect("recover from stale temporary name");
            for path in stale {
                assert_eq!(fs::read(path).unwrap(), b"left by interrupted writer");
            }
        }
        "exhaustion" => exercise_name_exhaustion(&store),
        "increment" => {
            for _ in 0..WRITES_PER_PROCESS {
                store.update("subst", counter).unwrap();
            }
        }
        "hold" => {
            store
                .update("subst", |_| {
                    fs::write(home.join("ready"), b"locked").unwrap();
                    let deadline = Instant::now() + WORKER_TIMEOUT;
                    while Instant::now() < deadline {
                        thread::sleep(POLL_INTERVAL);
                    }
                    Err("lock holder was not terminated in time".into())
                })
                .unwrap();
        }
        "verify" => {
            assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"old"[..]));
            store.write("subst", b"new").unwrap();
        }
        #[cfg(target_os = "linux")]
        "rename-directory-race" => {
            let outcome = match store.write("subst", b"new") {
                Ok(()) => "accepted".to_owned(),
                Err(error) => error,
            };
            fs::write(home.join("write-result"), outcome).unwrap();
        }
        #[cfg(target_os = "linux")]
        "waiting-write" => {
            let result = store.write("subst", b"unexpected");
            let outcome = match result {
                Ok(()) => "accepted".to_owned(),
                Err(error) => error,
            };
            fs::write(home.join("waiting-result"), outcome).unwrap();
        }
        #[cfg(target_os = "linux")]
        "interrupt-write" => {
            let size_limit = libc::rlimit {
                rlim_cur: INTERRUPTED_FILE_LIMIT,
                rlim_max: INTERRUPTED_FILE_LIMIT,
            };
            let no_core = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            // SAFETY: this dedicated subprocess limits only itself and both
            // pointers refer to initialized limits.
            unsafe {
                assert_eq!(libc::setrlimit(libc::RLIMIT_CORE, &no_core), 0);
                assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &size_limit), 0);
                assert_ne!(libc::signal(libc::SIGXFSZ, libc::SIG_DFL), libc::SIG_ERR);
            }
            let result = store.write("subst", &vec![b'x'; INTERRUPTED_PAYLOAD_SIZE]);
            panic!("writer unexpectedly survived: {result:?}");
        }
        _ => panic!("unknown worker role"),
    }
}

#[test]
fn directory_replaced_during_update_does_not_change_other_state() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let outside = root.0.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("subst"), b"BAT1outside").unwrap();
    fs::set_permissions(outside.join("subst"), fs::Permissions::from_mode(0o600)).unwrap();
    let moved = root.0.join("moved-boot");

    let result = store.update("subst", |_| {
        fs::rename(store.path(), &moved).unwrap();
        std::os::unix::fs::symlink(&outside, store.path()).unwrap();
        Ok(b"new".to_vec())
    });

    assert_eq!(fs::read(outside.join("subst")).unwrap(), b"BAT1outside");
    assert_eq!(fs::read(moved.join("subst")).unwrap(), b"BAT1old");
    assert!(result.is_err(), "directory replacement was accepted");
}

#[cfg(target_os = "linux")]
fn state_rename_interposer(root: &TestDirectory) -> PathBuf {
    let library = root.0.join("rename-race.so");
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/state_rename_race.c");
    let mut compiler = Command::new("cc");
    compiler
        .args(["-shared", "-fPIC", "-Wall", "-Wextra", "-Werror"])
        .arg(format!("-DWORKER_HOME_ENV=\"{WORKER_HOME}\""))
        .arg(fixture)
        .args(["-o"])
        .arg(&library)
        .arg("-ldl");
    let build = common::run_piped(compiler, Vec::new());
    assert_eq!(
        build.status, 0,
        "interposer compilation failed: {}",
        build.stderr
    );
    library
}

#[cfg(target_os = "linux")]
#[test]
fn directory_replaced_at_rename_does_not_change_other_state() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let outside = root.0.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("subst"), b"BAT1outside").unwrap();
    fs::set_permissions(outside.join("subst"), fs::Permissions::from_mode(0o600)).unwrap();
    let library = state_rename_interposer(&root);

    let mut command = worker(&root.0, "rename-directory-race");
    command.env("LD_PRELOAD", &library);
    let output = common::run_piped(command, Vec::new());
    assert_eq!(
        output.status,
        0,
        "worker failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        output.stderr
    );
    assert_eq!(fs::read(root.0.join("swap-complete")).unwrap(), b"swapped");
    assert_eq!(fs::read(outside.join("subst")).unwrap(), b"BAT1outside");
    let unrelated = fs::read_dir(&outside)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".tmp-")
        })
        .expect("replacement directory's temporary file disappeared");
    assert_eq!(fs::read(unrelated).unwrap(), b"unrelated");
    assert_eq!(
        fs::read(root.0.join("moved-boot/subst")).unwrap(),
        b"BAT1new"
    );
    let outcome = fs::read_to_string(root.0.join("write-result")).unwrap();
    assert!(
        outcome.contains("committed"),
        "unexpected outcome: {outcome}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn failed_rename_reports_and_preserves_the_temporary_file() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    fs::write(root.0.join("fail-rename"), b"fail").unwrap();
    let library = state_rename_interposer(&root);

    let mut command = worker(&root.0, "rename-directory-race");
    command.env("LD_PRELOAD", &library);
    let output = common::run_piped(command, Vec::new());
    assert_eq!(output.status, 0, "worker failed: {}", output.stderr);
    let outcome = fs::read_to_string(root.0.join("write-result")).unwrap();
    let temporary = fs::read_dir(store.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".tmp-")
        })
        .expect("failed write did not retain its temporary file");
    assert!(outcome.contains(temporary.file_name().unwrap().to_str().unwrap()));
    assert_eq!(fs::read(&temporary).unwrap(), b"BAT1new");
    assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"old"[..]));
    store.write("subst", b"after").unwrap();
    assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"after"[..]));
    assert_eq!(fs::read(temporary).unwrap(), b"BAT1new");
}

#[test]
fn stale_temporary_name_does_not_prevent_a_later_write() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let output = common::run_piped(worker(&root.0, "collision"), Vec::new());
    assert_eq!(
        output.status,
        0,
        "worker failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        output.stderr
    );
    assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"new"[..]));
}

#[test]
fn temporary_name_exhaustion_preserves_state_and_recovers_at_the_last_retry() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let output = common::run_piped(worker(&root.0, "exhaustion"), Vec::new());
    assert_eq!(
        output.status,
        0,
        "worker failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        output.stderr
    );
    assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"new"[..]));
}

#[test]
fn separate_processes_do_not_lose_concurrent_updates() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    let mut children = (0..PROCESS_COUNT)
        .map(|_| {
            common::Running(
                worker(&root.0, "increment")
                    .stdout(Stdio::null())
                    .spawn()
                    .unwrap(),
            )
        })
        .collect::<Vec<_>>();
    for child in &mut children {
        assert!(child.wait().success());
    }
    assert_eq!(
        store.read("subst").unwrap().as_deref().map(value),
        Some((PROCESS_COUNT * WRITES_PER_PROCESS) as u64)
    );
}

#[test]
fn killed_lock_holder_leaves_state_readable_and_unlocks() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let mut child = common::Running(
        worker(&root.0, "hold")
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + WORKER_TIMEOUT;
    while !root.0.join("ready").exists() {
        assert!(
            child.0.try_wait().unwrap().is_none(),
            "worker exited before locking"
        );
        assert!(Instant::now() < deadline, "worker did not acquire the lock");
        thread::sleep(POLL_INTERVAL);
    }
    child.0.kill().unwrap();
    assert_eq!(child.wait().signal(), Some(libc::SIGKILL));

    let output = common::run_piped(worker(&root.0, "verify"), Vec::new());
    assert_eq!(
        output.status,
        0,
        "worker failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        output.stderr
    );
    assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"new"[..]));
}

#[cfg(target_os = "linux")]
#[test]
fn interrupted_temporary_write_preserves_committed_state_and_releases_lock() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let mut child = common::Running(
        worker(&root.0, "interrupt-write")
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let child_id = child.0.id();
    assert_eq!(child.wait().signal(), Some(libc::SIGXFSZ));

    let prefix = format!(".tmp-{child_id}-");
    let partial = fs::read_dir(store.path())
        .unwrap()
        .map(|entry| entry.unwrap())
        .find(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
        .expect("interrupted writer left no temporary file");
    assert_eq!(partial.metadata().unwrap().len(), INTERRUPTED_FILE_LIMIT);

    let output = common::run_piped(worker(&root.0, "verify"), Vec::new());
    assert_eq!(
        output.status,
        0,
        "worker failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        output.stderr
    );
    assert_eq!(store.read("subst").unwrap().as_deref(), Some(&b"new"[..]));
    assert_eq!(partial.metadata().unwrap().len(), INTERRUPTED_FILE_LIMIT);
}

#[test]
fn a_new_boot_ignores_old_boot_scoped_state() {
    let root = TestDirectory::new();
    let first = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    first.write("subst", b"old").unwrap();

    let second = StateStore::open(&root.0, "linux-host", "boot-b").unwrap();
    assert_eq!(second.read("subst").unwrap(), None);
}

#[test]
fn a_new_boot_preserves_old_state_and_unrelated_files() {
    let root = TestDirectory::new();
    let first = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    first.write("subst", b"old").unwrap();
    let old_state = first.path().join("subst");
    let original = fs::read(&old_state).unwrap();
    let unrelated = first.path().join("unrelated");
    fs::write(&unrelated, b"keep this").unwrap();

    let second = StateStore::open(&root.0, "linux-host", "boot-b").unwrap();
    assert_eq!(second.read("subst").unwrap(), None);
    assert_eq!(
        fs::read(&old_state).expect("old state was deleted"),
        original
    );
    assert_eq!(
        fs::read(&unrelated).expect("unrelated file was deleted"),
        b"keep this"
    );
}

#[test]
fn a_hard_linked_lock_does_not_change_another_file() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    let lock = store.path().join("lock");
    fs::write(&lock, b"unrelated content").unwrap();
    let other = root.0.join("other");
    fs::hard_link(&lock, &other).unwrap();
    fs::set_permissions(&other, fs::Permissions::from_mode(0o700)).unwrap();

    let result = StateStore::open(&root.0, "linux-host", "boot-a");
    assert_eq!(fs::metadata(&other).unwrap().mode() & 0o777, 0o700);
    assert_eq!(fs::read(&other).unwrap(), b"unrelated content");
    assert!(result
        .err()
        .expect("hard-linked lock must be rejected")
        .contains("hard link"));
    assert!(store.read("subst").is_err());
    assert!(store.write("subst", b"new").is_err());
}

#[test]
fn a_single_link_lock_is_still_restricted_and_usable() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    let lock = store.path().join("lock");
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o700)).unwrap();

    StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    assert_eq!(fs::metadata(lock).unwrap().mode() & 0o777, 0o600);
    store.write("subst", b"new").unwrap();
}

#[test]
fn an_existing_directory_is_made_private() {
    let root = TestDirectory::new();
    let bat = root.0.join(".bat");
    fs::create_dir(&bat).unwrap();
    fs::set_permissions(&bat, fs::Permissions::from_mode(0o755)).unwrap();

    StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    assert_eq!(fs::metadata(bat).unwrap().mode() & 0o777, 0o700);
}

#[test]
fn an_owned_directory_without_read_permission_is_made_private() {
    let root = TestDirectory::new();
    let bat = root.0.join(".bat");
    fs::create_dir(&bat).unwrap();
    fs::set_permissions(&bat, fs::Permissions::from_mode(0o000)).unwrap();

    let result = StateStore::open(&root.0, "linux-host", "boot-a");
    let mode = fs::metadata(&bat).unwrap().mode() & 0o777;
    if result.is_err() {
        fs::set_permissions(&bat, fs::Permissions::from_mode(0o700)).unwrap();
    }
    assert!(
        result.is_ok(),
        "cannot repair owned directory: {:?}",
        result.err()
    );
    assert_eq!(mode, 0o700);
}

#[cfg(target_os = "linux")]
fn verify_directory_permission_race(initial_mode: u32) {
    let root = TestDirectory::new();
    let bat = root.0.join(".bat");
    let outside = root.0.join("outside");
    fs::create_dir(&bat).unwrap();
    fs::create_dir(&outside).unwrap();
    fs::set_permissions(&bat, fs::Permissions::from_mode(initial_mode)).unwrap();
    fs::set_permissions(&outside, fs::Permissions::from_mode(0o755)).unwrap();
    let library = root.0.join("directory-race.so");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/directory_permission_race.c");
    let mut compiler = Command::new("cc");
    compiler
        .args(["-shared", "-fPIC", "-Wall", "-Wextra", "-Werror"])
        .arg(format!("-DWORKER_HOME_ENV=\"{WORKER_HOME}\""))
        .arg(&fixture)
        .args(["-o"])
        .arg(&library)
        .arg("-ldl");
    let build = common::run_piped(compiler, Vec::new());
    assert_eq!(
        build.status, 0,
        "interposer compilation failed: {}",
        build.stderr
    );

    let mut command = worker(&root.0, "directory-permission-race");
    command.env("LD_PRELOAD", &library);
    let output = common::run_piped(command, Vec::new());
    let moved = root.0.join("moved-bat");
    let moved_mode = fs::symlink_metadata(&moved)
        .ok()
        .map(|metadata| metadata.mode() & 0o777);
    if moved_mode == Some(0) {
        fs::set_permissions(&moved, fs::Permissions::from_mode(0o700)).unwrap();
    }
    assert_eq!(
        output.status,
        0,
        "worker failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        output.stderr
    );
    assert_eq!(fs::read(root.0.join("swap-complete")).unwrap(), b"swapped");
    assert_eq!(fs::read_link(&bat).unwrap(), outside);
    assert_eq!(fs::metadata(&outside).unwrap().mode() & 0o777, 0o755);
    assert_eq!(moved_mode, Some(0o700));
}

#[cfg(target_os = "linux")]
#[test]
fn directory_replaced_during_permission_change_does_not_change_other_directory() {
    verify_directory_permission_race(0o755);
}

#[cfg(target_os = "linux")]
#[test]
fn inaccessible_directory_replaced_during_permission_repair_preserves_other_directory() {
    verify_directory_permission_race(0o000);
}

#[test]
fn an_existing_store_does_not_recreate_a_missing_lock() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let lock = store.path().join("lock");
    fs::remove_file(&lock).unwrap();

    assert!(store.read("subst").is_err());
    assert!(store.write("subst", b"new").is_err());
    assert!(store.update("subst", counter).is_err());
    assert!(!lock.exists(), "an existing store recreated the lock");
    assert_eq!(fs::read(store.path().join("subst")).unwrap(), b"BAT1old");
}

#[test]
fn an_existing_store_rejects_a_replaced_lock_without_changing_it() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let lock = store.path().join("lock");
    fs::remove_file(&lock).unwrap();
    fs::write(&lock, b"replacement").unwrap();
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o700)).unwrap();

    let result = store.read("subst");
    assert_eq!(fs::metadata(&lock).unwrap().mode() & 0o777, 0o700);
    assert!(result.unwrap_err().contains("lock"));
    assert!(store.write("subst", b"new").is_err());
    assert!(store.update("subst", counter).is_err());
    assert_eq!(fs::read(&lock).unwrap(), b"replacement");
    assert_eq!(fs::read(store.path().join("subst")).unwrap(), b"BAT1old");
}

#[test]
fn an_existing_store_rejects_a_symlinked_boot_directory() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let moved = root.0.join("moved");
    fs::rename(store.path(), &moved).unwrap();
    std::os::unix::fs::symlink(&moved, store.path()).unwrap();

    assert!(store.read("subst").unwrap_err().contains("directory"));
    assert!(store
        .write("subst", b"new")
        .unwrap_err()
        .contains("directory"));
    assert!(store
        .update("subst", counter)
        .unwrap_err()
        .contains("directory"));
    assert_eq!(fs::read(moved.join("subst")).unwrap(), b"BAT1old");
    assert_eq!(fs::read_link(store.path()).unwrap(), moved);
}

fn replace_directory_with_original_lock(
    root: &TestDirectory,
    store: &StateStore,
) -> (PathBuf, PathBuf) {
    let moved = root.0.join("moved");
    fs::rename(store.path(), &moved).unwrap();
    fs::create_dir(store.path()).unwrap();
    fs::set_permissions(store.path(), fs::Permissions::from_mode(0o700)).unwrap();
    fs::rename(moved.join("lock"), store.path().join("lock")).unwrap();
    let replacement = store.path().join("subst");
    fs::write(&replacement, b"BAT1other").unwrap();
    fs::set_permissions(&replacement, fs::Permissions::from_mode(0o600)).unwrap();
    (moved, replacement)
}

#[test]
fn an_existing_store_rejects_a_replaced_boot_directory_with_its_original_lock() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let (moved, replacement) = replace_directory_with_original_lock(&root, &store);
    let lock = store.path().join("lock");
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o700)).unwrap();

    assert!(store
        .write("subst", b"new")
        .unwrap_err()
        .contains("directory"));
    assert!(store.read("subst").unwrap_err().contains("directory"));
    assert!(store
        .update("subst", counter)
        .unwrap_err()
        .contains("directory"));
    assert_eq!(fs::read(&replacement).unwrap(), b"BAT1other");
    assert_eq!(fs::read(moved.join("subst")).unwrap(), b"BAT1old");
    assert_eq!(fs::metadata(lock).unwrap().mode() & 0o777, 0o700);
}

#[cfg(target_os = "linux")]
fn wait_until_lock_is_blocked(child: &mut common::Running) {
    let deadline = Instant::now() + WORKER_TIMEOUT;
    let pid = child.0.id().to_string();
    loop {
        let locks = fs::read_to_string("/proc/locks").expect("read Linux lock waiters");
        if locks.lines().any(|line| {
            let fields = line.split_whitespace().collect::<Vec<_>>();
            fields.get(1) == Some(&"->")
                && fields.get(2) == Some(&"FLOCK")
                && fields.get(5) == Some(&pid.as_str())
        }) {
            return;
        }
        assert!(child.0.try_wait().unwrap().is_none(), "writer exited early");
        assert!(
            Instant::now() < deadline,
            "writer never blocked on the lock"
        );
        thread::sleep(POLL_INTERVAL);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn writer_waiting_on_a_replaced_lock_does_not_change_state() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let lock_path = store.path().join("lock");
    let mut lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock_path)
        .unwrap();
    bat::platform::lock_exclusive(&mut lock).unwrap();
    let mut child = common::Running(
        worker(&root.0, "waiting-write")
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    wait_until_lock_is_blocked(&mut child);

    fs::rename(&lock_path, store.path().join("old-lock")).unwrap();
    fs::write(&lock_path, b"replacement").unwrap();
    bat::platform::unlock(&mut lock).unwrap();
    assert!(child.wait().success());
    let result = fs::read_to_string(root.0.join("waiting-result")).unwrap();
    assert!(result.contains("lock"), "unexpected result: {result}");
    assert_eq!(fs::read(store.path().join("subst")).unwrap(), b"BAT1old");
    assert_eq!(fs::read(lock_path).unwrap(), b"replacement");
}

#[cfg(target_os = "linux")]
#[test]
fn writer_waiting_does_not_follow_a_replaced_boot_directory() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    store.write("subst", b"old").unwrap();
    let mut lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(store.path().join("lock"))
        .unwrap();
    bat::platform::lock_exclusive(&mut lock).unwrap();
    let mut child = common::Running(
        worker(&root.0, "waiting-write")
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    wait_until_lock_is_blocked(&mut child);

    let (moved, replacement) = replace_directory_with_original_lock(&root, &store);
    bat::platform::unlock(&mut lock).unwrap();

    assert!(child.wait().success());
    let result = fs::read_to_string(root.0.join("waiting-result")).unwrap();
    assert!(result.contains("directory"), "unexpected result: {result}");
    assert_eq!(fs::read(&replacement).unwrap(), b"BAT1other");
    assert_eq!(fs::read(moved.join("subst")).unwrap(), b"BAT1old");
}

#[test]
fn reserved_state_names_cannot_replace_the_lock_or_temporary_files() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    fs::write(store.path().join("lock"), b"BAT1").unwrap();
    for name in ["lock", ".tmp-user"] {
        assert!(store.write(name, b"content").is_err(), "accepted {name}");
        assert!(store.read(name).is_err(), "accepted {name}");
        assert!(store.update(name, counter).is_err(), "accepted {name}");
    }
}

#[test]
fn legacy_state_is_not_silently_discarded_or_overwritten() {
    let root = TestDirectory::new();
    let host = root.0.join(".bat/run/linux-host");
    fs::create_dir_all(&host).unwrap();
    for path in [root.0.join(".bat"), root.0.join(".bat/run"), host.clone()] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let marker = host.join("boot");
    let old_state = host.join("subst");
    fs::write(&marker, b"BAT1boot-a").unwrap();
    fs::set_permissions(&marker, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(&old_state, b"BAT1old").unwrap();
    fs::set_permissions(&old_state, fs::Permissions::from_mode(0o600)).unwrap();

    assert!(StateStore::open(&root.0, "linux-host", "boot-a").is_err());
    assert_eq!(fs::read(marker).unwrap(), b"BAT1boot-a");
    assert_eq!(fs::read(old_state).unwrap(), b"BAT1old");
}

#[test]
fn unknown_format_is_reported_without_replacing_the_file() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    let path = store.path().join("subst");
    let unknown = b"BAT2future";
    fs::write(&path, unknown).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

    assert!(store.read("subst").unwrap_err().contains("unknown format"));
    assert!(store
        .write("subst", b"new")
        .unwrap_err()
        .contains("unknown format"));
    assert_eq!(fs::read(path).unwrap(), unknown);
}

#[test]
fn writes_do_not_replace_dangling_symlinks() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    let target = root.0.join("missing");
    let path = store.path().join("subst");
    std::os::unix::fs::symlink(&target, &path).unwrap();

    assert!(store.write("subst", b"new").is_err());
    assert_eq!(fs::read_link(path).unwrap(), target);
}

#[test]
fn boot_identifier_cannot_escape_the_state_directory() {
    let root = TestDirectory::new();
    assert!(StateStore::open(&root.0, "linux-host", "../outside").is_err());
}

#[cfg(target_os = "linux")]
#[test]
fn the_current_host_and_boot_identity_are_available() {
    let root = TestDirectory::new();
    let store = StateStore::open_current(&root.0).unwrap();
    assert!(store.path().is_dir());
}

#[test]
fn unknown_formats_and_symlinked_host_directories_are_rejected() {
    let root = TestDirectory::new();
    let store = StateStore::open(&root.0, "linux-host", "boot-a").unwrap();
    let state = store.path().join("subst");
    fs::write(state, b"not-a-bat-state-file").unwrap();
    assert!(store.read("subst").is_err());

    let outside = root.0.join("outside");
    fs::create_dir(&outside).unwrap();
    let run = root.0.join(".bat/run");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, run.join("linked-host")).unwrap();
    let result = StateStore::open(&root.0, "linked-host", "boot-a");
    assert!(result.is_err());
}
