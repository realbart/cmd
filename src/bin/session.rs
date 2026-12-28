use bat::{
    read_frame, write_frame, Frame, TerminalSize, FRAME_KIND_DATA, FRAME_KIND_CONTROL,
    posix_openpt, grantpt, unlockpt, ptsname, O_RDWR, O_NOCTTY, TIOCSCTTY, set_terminal_size,
    is_debug_enabled
};
use std::io;
use std::os::unix::io::AsRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn setsid() -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
    #[link_name = "write"]
    fn libc_write(fd: i32, buf: *const u8, count: usize) -> isize;
    #[link_name = "read"]
    fn libc_read(fd: i32, buf: *mut u8, count: usize) -> isize;
    #[link_name = "close"]
    fn libc_close(fd: i32) -> i32;
}

fn main() {
    let debug = is_debug_enabled();
    if debug {
        eprintln!("[DEBUG] Session started, PID={}", std::process::id());
    }
    println!("SESSION_READY");
    let mut stdin = std::io::stdin();
    let stdout_shared = Arc::new(Mutex::new(std::io::stdout()));
    let mut current_size: Option<TerminalSize> = None;
    let pty_master = Arc::new(Mutex::new(None::<i32>));
    let active_process_group = Arc::new(Mutex::new(None::<i32>));

    loop {
        match read_frame(&mut stdin) {
            Ok(frame) => {
                if debug {
                    eprintln!("[DEBUG] Recv frame: kind={}, size={}", frame.kind, frame.payload.len());
                }
                if frame.kind == FRAME_KIND_CONTROL {
                    let msg = String::from_utf8_lossy(&frame.payload);
                    if msg.starts_with("GET_PID") {
                        let response = format!("PID={}", std::process::id());
                        let mut out = stdout_shared.lock().unwrap();
                        let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, response.into_bytes()));
                    } else if msg.starts_with("SET_ENV") {
                        let parts: Vec<&str> = msg.splitn(2, ' ').collect();
                        if parts.len() == 2 {
                            let kv: Vec<&str> = parts[1].splitn(2, '=').collect();
                            if kv.len() == 2 {
                                std::env::set_var(kv[0], kv[1]);
                                let mut out = stdout_shared.lock().unwrap();
                                let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, b"OK".to_vec()));
                            }
                        }
                    } else if msg.starts_with("GET_ENV") {
                        let parts: Vec<&str> = msg.splitn(2, ' ').collect();
                        if parts.len() == 2 {
                            let val = std::env::var(parts[1]).unwrap_or_else(|_| "NOT_SET".to_string());
                            let mut out = stdout_shared.lock().unwrap();
                            let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, val.into_bytes()));
                        }
                    } else if msg.starts_with("WINCH ") {
                        let parts: Vec<&str> = msg.split_whitespace().collect();
                        if parts.len() == 5 {
                            let rows: u16 = parts[1].parse().unwrap_or(0);
                            let cols: u16 = parts[2].parse().unwrap_or(0);
                            let xpixel: u16 = parts[3].parse().unwrap_or(0);
                            let ypixel: u16 = parts[4].parse().unwrap_or(0);
                            let size = TerminalSize { rows, cols, xpixel, ypixel };
                            current_size = Some(size);
                            if let Some(fd) = *pty_master.lock().unwrap() {
                                let _ = set_terminal_size(fd, &size);
                            }
                            eprintln!("SESSION_WINCH {}x{} {}x{}", size.rows, size.cols, size.xpixel, size.ypixel);
                        }
                    } else if msg.starts_with("INVOKE") {
                        if debug {
                            eprintln!("[DEBUG] INVOKE received");
                        }
                        let payload = &frame.payload;
                        let mut current_pos = 0;
                        
                        // Find "INVOKE\0"
                        for i in 0..payload.len() {
                            if payload[i] == 0 {
                                current_pos = i + 1;
                                break;
                            }
                        }
                        
                        // 1. CWD
                        let mut end_cwd = current_pos;
                        while end_cwd < payload.len() && payload[end_cwd] != 0 {
                            end_cwd += 1;
                        }
                        let cwd = String::from_utf8_lossy(&payload[current_pos..end_cwd]).to_string();
                        current_pos = end_cwd + 1;
                        
                        // 2. Argv Section
                        if current_pos + 4 > payload.len() { break; }
                        let argc = u32::from_le_bytes(payload[current_pos..current_pos+4].try_into().unwrap()) as usize;
                        current_pos += 4;
                        
                        let mut argv = Vec::new();
                        for _ in 0..argc {
                            let mut end = current_pos;
                            while end < payload.len() && payload[end] != 0 {
                                end += 1;
                            }
                            argv.push(String::from_utf8_lossy(&payload[current_pos..end]).to_string());
                            current_pos = end + 1;
                        }
                        
                        // 3. Env Section
                        if current_pos + 4 > payload.len() { break; }
                        let envc = u32::from_le_bytes(payload[current_pos..current_pos+4].try_into().unwrap()) as usize;
                        current_pos += 4;
                        
                        let mut env_vars = Vec::new();
                        for _ in 0..envc {
                            let mut end = current_pos;
                            while end < payload.len() && payload[end] != 0 {
                                end += 1;
                            }
                            env_vars.push(String::from_utf8_lossy(&payload[current_pos..end]).to_string());
                            current_pos = end + 1;
                        }
                        
                        eprintln!("SESSION_INVOKE cwd='{}' argv={:?} env_count={}", cwd, argv, env_vars.len());
                        
                        if !cwd.is_empty() {
                            let _ = std::env::set_current_dir(&cwd);
                        }
                        for var in env_vars {
                            let kv: Vec<&str> = var.splitn(2, '=').collect();
                            if kv.len() == 2 {
                                std::env::set_var(kv[0], kv[1]);
                            }
                        }

                        if argv.is_empty() {
                            if debug {
                                eprintln!("[DEBUG] Starting interactive shell");
                            }
                            if let Ok((child, output_done)) = spawn_and_proxy(
                                &["sh".to_string(), "-i".to_string()], current_size, &pty_master, &active_process_group, &stdout_shared
                            ) {
                                let out = Arc::clone(&stdout_shared);
                                thread::spawn(move || {
                                    report_completion(child, output_done, &out);
                                    if is_debug_enabled() {
                                        eprintln!("[DEBUG] Session exiting after interactive shell");
                                    }
                                    std::process::exit(0);
                                });
                            }
                        } else {
                            if debug {
                                eprintln!("[DEBUG] Executing command: {:?}", argv);
                            }
                            let first_arg = argv[0].to_lowercase();
                            if first_arg == "-c" || first_arg == "/c" {
                                if argv.len() >= 2 {
                                    match spawn_and_proxy(&argv, current_size, &pty_master, &active_process_group, &stdout_shared) {
                                        Ok((child, output_done)) => {
                                            let out = Arc::clone(&stdout_shared);
                                            thread::spawn(move || {
                                                report_completion(child, output_done, &out);
                                                std::process::exit(0);
                                            });
                                        }
                                        Err(_) => break,
                                    }
                                }
                            } else {
                                match spawn_and_proxy(&argv, current_size, &pty_master, &active_process_group, &stdout_shared) {
                                    Ok((child, output_done)) => {
                                        let out = Arc::clone(&stdout_shared);
                                        thread::spawn(move || {
                                            report_completion(child, output_done, &out);
                                            std::process::exit(0);
                                        });
                                    }
                                    Err(_) => break,
                                }
                            }
                        }
                    } else if msg.starts_with("SET_RAW_MODE ") {
                        let on = msg.ends_with(" ON");
                        let resp = if on { "RAW_MODE ON" } else { "RAW_MODE OFF" };
                        let mut out = stdout_shared.lock().unwrap();
                        let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, resp.as_bytes().to_vec()));
                    } else if msg.starts_with("SPAWN ") {
                        let cmd_to_spawn = msg[6..].to_string();
                        let _ = spawn_and_proxy(&[cmd_to_spawn], current_size, &pty_master, &active_process_group, &stdout_shared);
                    } else if msg == "EXIT" {
                        break;
                    }
                } else if frame.kind == FRAME_KIND_DATA {
                    // For testing raw mode toggle
                    let msg = String::from_utf8_lossy(&frame.payload);
                    if msg == "TOGGLE_RAW_ON" {
                        let mut out = stdout_shared.lock().unwrap();
                        let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, b"RAW_MODE ON".to_vec()));
                    } else if msg == "TOGGLE_RAW_OFF" {
                        let mut out = stdout_shared.lock().unwrap();
                        let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, b"RAW_MODE OFF".to_vec()));
                    } else {
                        if let Some(fd) = *pty_master.lock().unwrap() {
                            let _ = unsafe { libc_write(fd, frame.payload.as_ptr(), frame.payload.len()) };
                        } else {
                            let mut out = stdout_shared.lock().unwrap();
                            let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_DATA, frame.payload));
                        }
                    }
                }
            }
            Err(_) => {
                cleanup_active_process_group(&active_process_group);
                break;
            }
        }
    }
}

fn cleanup_active_process_group(active_process_group: &Arc<Mutex<Option<i32>>>) {
    let pgid = {
        let mut active = active_process_group.lock().unwrap();
        active.take()
    };
    let Some(pgid) = pgid else {
        return;
    };

    unsafe {
        kill(-pgid, 15);
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
    while std::time::Instant::now() < deadline {
        if unsafe { kill(-pgid, 0) } != 0 {
            return;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    unsafe {
        kill(-pgid, 9);
    }
}

fn report_completion(
    mut child: Child,
    output_done: mpsc::Receiver<Result<(), String>>,
    stdout_shared: &Arc<Mutex<std::io::Stdout>>,
) {
    let outcome = child.wait()
        .map_err(|e| format!("Failed to wait for command: {}", e))
        .and_then(|status| {
            output_done.recv()
                .map_err(|e| format!("Failed to drain command output: {}", e))??;
            status.code().ok_or_else(|| "Command terminated without an exit code".to_string())
        });
    let msg = match outcome {
        Ok(status) => format!("EXIT_STATUS {}", status),
        Err(error) => format!("ERROR {}", error),
    };
    let mut out = stdout_shared.lock().unwrap();
    if let Err(error) = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, msg.into_bytes())) {
        eprintln!("Failed to report command completion: {}", error);
    }
}

fn spawn_and_proxy(
    argv: &[String],
    current_size: Option<TerminalSize>,
    pty_master: &Arc<Mutex<Option<i32>>>,
    active_process_group: &Arc<Mutex<Option<i32>>>,
    stdout_shared: &Arc<Mutex<std::io::Stdout>>
) -> Result<(Child, mpsc::Receiver<Result<(), String>>), String> {
    match spawn_shell(argv, current_size) {
        Ok((child, master_fd)) => {
            *active_process_group.lock().unwrap() = Some(child.id() as i32);
            *pty_master.lock().unwrap() = Some(master_fd);
            let pty_master_clone = Arc::clone(pty_master);
            let out_clone = Arc::clone(stdout_shared);
            let (done_tx, done_rx) = mpsc::channel();
            
            thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let mut result = loop {
                    let n = unsafe { libc_read(master_fd, buf.as_mut_ptr(), buf.len()) };
                    if n == 0 { break Ok(()); }
                    if n < 0 {
                        let error = io::Error::last_os_error();
                        if error.kind() == io::ErrorKind::Interrupted {
                            continue;
                        }
                        #[cfg(target_os = "linux")]
                        if error.raw_os_error() == Some(5) {
                            break Ok(());
                        }
                        break Err(format!("Failed to read terminal output: {}", error));
                    }
                    let mut out = out_clone.lock().unwrap();
                    if let Err(error) = write_frame(&mut *out, &Frame::new(FRAME_KIND_DATA, buf[..n as usize].to_vec())) {
                        break Err(format!("Failed to forward terminal output: {}", error));
                    }
                };
                let mut p = pty_master_clone.lock().unwrap();
                if *p == Some(master_fd) {
                    *p = None;
                }
                if unsafe { libc_close(master_fd) } != 0 && result.is_ok() {
                    result = Err(format!("Failed to close terminal: {}", io::Error::last_os_error()));
                }
                if let Err(mpsc::SendError(Err(error))) = done_tx.send(result) {
                    eprintln!("{}", error);
                }
            });
            Ok((child, done_rx))
        }
        Err(e) => {
            let mut out = stdout_shared.lock().unwrap();
            let _ = write_frame(&mut *out, &Frame::new(FRAME_KIND_CONTROL, format!("ERROR {}", e).into_bytes()));
            Err(e)
        }
    }
}

fn spawn_shell(argv: &[String], initial_size: Option<TerminalSize>) -> Result<(Child, i32), String> {
    let master_fd = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
    if master_fd < 0 { return Err("posix_openpt failed".to_string()); }
    unsafe { grantpt(master_fd); unlockpt(master_fd); }
    let slave_name_ptr = unsafe { ptsname(master_fd) };
    let slave_name = unsafe { std::ffi::CStr::from_ptr(slave_name_ptr) }.to_string_lossy().into_owned();

    if let Some(size) = initial_size {
        let _ = set_terminal_size(master_fd, &size);
    }

    let slave_fd = std::fs::OpenOptions::new().read(true).write(true).open(&slave_name)
        .map_err(|e| format!("Failed to open slave {}: {}", slave_name, e))?;
    let slave_fd_raw = slave_fd.as_raw_fd();

    let mut command = Command::new("sh");
    if !argv.is_empty() {
        let first_arg = argv[0].to_lowercase();
        if first_arg == "-c" || first_arg == "/c" {
            command.arg("-c");
            if argv.len() >= 2 {
                command.arg(&argv[1]);
                // Section 04: Forward host arguments ... sh arg1 arg2
                command.arg("sh"); // $0
                for arg in &argv[2..] {
                    command.arg(arg);
                }
            }
        } else {
            // Check if first arg is a known shell option that starts with -
            // If it is, and not -c/-k, it might be better to run it via sh -c "-- cmd" 
            // but actually, just pass it to sh as a command.
            // To avoid the "Illegal option" issue for things like "--help",
            // we can use sh -c "$@" -- arg0 arg1 ...
            command.arg("-c");
            command.arg("exec \"$@\"");
            command.arg("sh"); // $0
            for arg in argv {
                command.arg(arg);
            }
        }
    }

    let child = unsafe {
        command
            .stdin(slave_fd.try_clone().unwrap())
            .stdout(slave_fd.try_clone().unwrap())
            .stderr(slave_fd.try_clone().unwrap())
            .pre_exec(move || {
                setsid();
                ioctl(slave_fd_raw, TIOCSCTTY, 0);
                Ok(())
            })
            .spawn()
    }.map_err(|e| format!("Failed to spawn shell: {}", e))?;

    // Close our copy of the slave so the master receives EOF when child exits
    drop(slave_fd);

    Ok((child, master_fd))
}
