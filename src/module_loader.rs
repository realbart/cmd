//! Loading an already recognized native command module on Unix.

use crate::interpreter::help;
use crate::interpreter::session::Session;
use crate::module_file;
use crate::module_interface::{
    ModuleArguments, ModuleContext, ModuleDoskey, ModuleFilesystem, ARGUMENTS_INTERFACE_VERSION,
    ARGUMENT_FLAG, ARGUMENT_HELP, ARGUMENT_POSITIONAL, ARGUMENT_UNKNOWN, CMD_EXECUTE_SYMBOL,
    DOSKEY_EXECUTE_SYMBOL, DOSKEY_INTERFACE_VERSION, ENTRY_DIRECTORY, ENTRY_DIRECTORY_SYMLINK,
    ENTRY_FILE, ENTRY_HIDDEN, ENTRY_OTHER, ENTRY_SYMLINK, FILESYSTEM_INTERFACE_VERSION,
    HELP_EXECUTE_SYMBOL, INTERFACE_VERSION, TREE_EXECUTE_SYMBOL, XCOPY_EXECUTE_SYMBOL,
};
use std::ffi::CString;
use std::fs;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

type Execute = unsafe extern "C" fn(*const ModuleContext) -> i32;

pub fn load_and_run(path: &Path) -> io::Result<i32> {
    let context = ModuleContext {
        interface_version: INTERFACE_VERSION,
        argument_count: 0,
        arguments: std::ptr::null(),
        state: std::ptr::null_mut(),
        render_help: None,
        filesystem: std::ptr::null(),
        argument_service: std::ptr::null(),
        write_stdout: None,
        doskey: std::ptr::null(),
        confirm: None,
        wait: None,
    };
    load(path, module_file::is_cmd, CMD_EXECUTE_SYMBOL, &context)
}

pub(crate) fn load_help_and_run(
    path: &Path,
    session: &mut Session,
    arguments: &[Vec<u8>],
) -> io::Result<i32> {
    if !is_loadable_help(path)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a loadable HELP module", path.display()),
        ));
    }
    let raw_arguments = arguments.to_vec();
    let arguments = arguments
        .iter()
        .map(|argument| CString::new(argument.as_slice()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "module argument contains NUL"))?;
    let argument_pointers = arguments
        .iter()
        .map(|argument| argument.as_ptr())
        .collect::<Vec<_>>();
    let filesystem = ModuleFilesystem {
        interface_version: FILESYSTEM_INTERFACE_VERSION,
        enumerate_directory: Some(enumerate_directory),
        read_file: Some(read_file),
        create_directory: None,
        copy_file: None,
        resolve_path: Some(resolve_path),
    };
    let argument_service = ModuleArguments {
        interface_version: ARGUMENTS_INTERFACE_VERSION,
        parse: Some(parse_arguments),
    };
    let context = ModuleContext {
        interface_version: INTERFACE_VERSION,
        argument_count: argument_pointers.len(),
        arguments: argument_pointers.as_ptr(),
        state: (session as *mut Session).cast(),
        render_help: Some(render_help),
        filesystem: &filesystem,
        argument_service: &argument_service,
        write_stdout: Some(write_stdout),
        doskey: std::ptr::null(),
        confirm: Some(confirm_prompt),
        wait: Some(wait_for_input),
    };
    session.set_module_arguments(&raw_arguments);
    let result = load(path, module_file::is_help, HELP_EXECUTE_SYMBOL, &context);
    session.clear_module_arguments();
    result
}

pub(crate) fn load_tree_and_run(
    path: &Path,
    session: &mut Session,
    arguments: &[Vec<u8>],
) -> io::Result<i32> {
    if !is_loadable_tree(path)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a loadable TREE module", path.display()),
        ));
    }
    let raw_arguments = arguments.to_vec();
    let arguments = arguments
        .iter()
        .map(|argument| CString::new(argument.as_slice()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "module argument contains NUL"))?;
    let argument_pointers = arguments
        .iter()
        .map(|argument| argument.as_ptr())
        .collect::<Vec<_>>();
    let filesystem = ModuleFilesystem {
        interface_version: FILESYSTEM_INTERFACE_VERSION,
        enumerate_directory: Some(enumerate_directory),
        read_file: Some(read_file),
        create_directory: None,
        copy_file: None,
        resolve_path: Some(resolve_path),
    };
    let argument_service = ModuleArguments {
        interface_version: ARGUMENTS_INTERFACE_VERSION,
        parse: Some(parse_arguments),
    };
    let context = ModuleContext {
        interface_version: INTERFACE_VERSION,
        argument_count: argument_pointers.len(),
        arguments: argument_pointers.as_ptr(),
        state: (session as *mut Session).cast(),
        render_help: None,
        filesystem: &filesystem,
        argument_service: &argument_service,
        write_stdout: Some(write_stdout),
        doskey: std::ptr::null(),
        confirm: Some(confirm_prompt),
        wait: Some(wait_for_input),
    };
    session.set_module_arguments(&raw_arguments);
    let result = load(path, module_file::is_tree, TREE_EXECUTE_SYMBOL, &context);
    session.clear_module_arguments();
    result
}

pub(crate) fn load_doskey_and_run(
    path: &Path,
    session: &mut Session,
    arguments: &[Vec<u8>],
) -> io::Result<i32> {
    if !is_loadable_doskey(path)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a loadable DOSKEY module", path.display()),
        ));
    }

    let arguments = arguments
        .iter()
        .map(|argument| CString::new(argument.as_slice()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "module argument contains NUL"))?;
    let argument_pointers = arguments
        .iter()
        .map(|argument| argument.as_ptr())
        .collect::<Vec<_>>();
    let doskey = ModuleDoskey {
        interface_version: DOSKEY_INTERFACE_VERSION,
        execute: Some(execute_doskey),
    };
    let context = ModuleContext {
        interface_version: INTERFACE_VERSION,
        argument_count: argument_pointers.len(),
        arguments: argument_pointers.as_ptr(),
        state: (session as *mut Session).cast(),
        render_help: None,
        filesystem: std::ptr::null(),
        argument_service: std::ptr::null(),
        write_stdout: Some(write_stdout),
        doskey: &doskey,
        confirm: None,
        wait: None,
    };
    load(
        path,
        module_file::is_doskey,
        DOSKEY_EXECUTE_SYMBOL,
        &context,
    )
}

pub(crate) fn load_xcopy_and_run(
    path: &Path,
    session: &mut Session,
    arguments: &[Vec<u8>],
) -> io::Result<i32> {
    if !is_loadable_xcopy(path)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a loadable XCOPY module", path.display()),
        ));
    }
    let raw_arguments = arguments.to_vec();
    let arguments = arguments
        .iter()
        .map(|argument| CString::new(argument.as_slice()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "module argument contains NUL"))?;
    let argument_pointers = arguments
        .iter()
        .map(|argument| argument.as_ptr())
        .collect::<Vec<_>>();
    let filesystem = ModuleFilesystem {
        interface_version: FILESYSTEM_INTERFACE_VERSION,
        enumerate_directory: Some(enumerate_directory),
        read_file: None,
        create_directory: Some(create_directory),
        copy_file: Some(copy_file),
        resolve_path: Some(resolve_path),
    };
    let argument_service = ModuleArguments {
        interface_version: ARGUMENTS_INTERFACE_VERSION,
        parse: Some(parse_arguments),
    };
    let context = ModuleContext {
        interface_version: INTERFACE_VERSION,
        argument_count: argument_pointers.len(),
        arguments: argument_pointers.as_ptr(),
        state: (session as *mut Session).cast(),
        render_help: None,
        filesystem: &filesystem,
        argument_service: &argument_service,
        write_stdout: Some(write_stdout),
        doskey: std::ptr::null(),
        confirm: Some(confirm_prompt),
        wait: Some(wait_for_input),
    };
    session.set_module_arguments(&raw_arguments);
    let result = load(path, module_file::is_xcopy, XCOPY_EXECUTE_SYMBOL, &context);
    session.clear_module_arguments();
    result
}

pub fn is_loadable_help(path: &Path) -> io::Result<bool> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o111 != 0 {
        return Ok(false);
    }

    Ok(module_file::is_help(&fs::read(path)?))
}

pub fn is_loadable_tree(path: &Path) -> io::Result<bool> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o111 != 0 {
        return Ok(false);
    }

    Ok(module_file::is_tree(&fs::read(path)?))
}

pub fn is_loadable_doskey(path: &Path) -> io::Result<bool> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o111 != 0 {
        return Ok(false);
    }

    Ok(module_file::is_doskey(&fs::read(path)?))
}

pub fn is_loadable_xcopy(path: &Path) -> io::Result<bool> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o111 != 0 {
        return Ok(false);
    }
    Ok(module_file::is_xcopy(&fs::read(path)?))
}

unsafe extern "C" fn execute_doskey(
    state: *mut std::ffi::c_void,
    arguments: *const u8,
    argument_length: usize,
) -> i32 {
    if state.is_null() || (arguments.is_null() && argument_length != 0) {
        return 1;
    }
    let session = &mut *state.cast::<Session>();
    let arguments = std::slice::from_raw_parts(arguments, argument_length);
    match crate::interpreter::doskey::run(session, arguments) {
        Ok(()) if session.command_succeeded() => 0,
        Ok(()) => 1,
        Err(error) => {
            session.fail(&error.to_string());
            1
        }
    }
}

fn load(
    path: &Path,
    recognizes: fn(&[u8]) -> bool,
    execute_symbol: &str,
    context: &ModuleContext,
) -> io::Result<i32> {
    let contents = fs::read(path)?;
    if !recognizes(&contents) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a recognized command module", path.display()),
        ));
    }
    let path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "module path contains NUL"))?;
    let handle = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if handle.is_null() {
        return Err(io::Error::other(dynamic_error()));
    }
    let module = OpenModule(handle);
    let symbol = CString::new(execute_symbol).expect("static symbol has no NUL");
    unsafe {
        let _ = libc::dlerror();
        let address = libc::dlsym(module.0, symbol.as_ptr());
        let error = libc::dlerror();
        if !error.is_null() {
            return Err(io::Error::other(dynamic_message(error)));
        }
        if address.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "module has no execute symbol",
            ));
        }
        let execute: Execute = std::mem::transmute(address);
        Ok(execute(context))
    }
}

unsafe extern "C" fn render_help(
    state: *mut std::ffi::c_void,
    command: *const u8,
    command_length: usize,
) -> i32 {
    if state.is_null() || (command.is_null() && command_length != 0) {
        return 1;
    }

    let session = &mut *state.cast::<Session>();
    let command = if command_length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(command, command_length)
    };
    match help::show_or_list(session, command) {
        Ok(()) if session.command_succeeded() => 0,
        Ok(()) => 1,
        Err(error) => {
            session.fail(&error.to_string());
            1
        }
    }
}

unsafe extern "C" fn enumerate_directory(
    state: *mut std::ffi::c_void,
    path: *const u8,
    path_length: usize,
    visit: Option<crate::module_interface::VisitDirectoryEntry>,
    visit_state: *mut std::ffi::c_void,
) -> i32 {
    if state.is_null() || (path.is_null() && path_length != 0) {
        return 1;
    }
    let Some(visit) = visit else {
        return 1;
    };
    let session = &mut *state.cast::<Session>();
    let bytes = if path_length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(path, path_length)
    };
    let path = match std::str::from_utf8(bytes) {
        Ok(path) => path,
        Err(_) => {
            session.fail("Module directory path is not UTF-8.");
            return 1;
        }
    };
    let entries = match session.entries(path) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error.to_string());
            return 1;
        }
    };
    for entry in entries {
        let mut kind = if entry.file_type.is_file() {
            ENTRY_FILE
        } else if entry.file_type.is_dir() {
            ENTRY_DIRECTORY
        } else if entry.file_type.is_symlink() {
            if fs::metadata(&entry.path).is_ok_and(|metadata| metadata.is_dir()) {
                ENTRY_DIRECTORY_SYMLINK
            } else {
                ENTRY_SYMLINK
            }
        } else {
            ENTRY_OTHER
        };
        if entry.hidden {
            kind |= ENTRY_HIDDEN;
        }
        if visit(visit_state, entry.name.as_ptr(), entry.name.len(), kind) != 0 {
            return 1;
        }
    }
    0
}

unsafe extern "C" fn read_file(
    state: *mut std::ffi::c_void,
    path: *const u8,
    path_length: usize,
    visit: Option<crate::module_interface::VisitFileChunk>,
    visit_state: *mut std::ffi::c_void,
) -> i32 {
    if state.is_null() || (path.is_null() && path_length != 0) {
        return 1;
    }

    let Some(visit) = visit else {
        return 1;
    };
    let session = &mut *state.cast::<Session>();
    let bytes = if path_length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(path, path_length)
    };
    let path = match std::str::from_utf8(bytes) {
        Ok(path) => path,
        Err(_) => {
            session.fail("Module file path is not UTF-8.");
            return 1;
        }
    };
    let native = match session.drives.native(path) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&error.to_string());
            return 1;
        }
    };
    let metadata = match fs::symlink_metadata(&native) {
        Ok(metadata) => metadata,
        Err(error) => {
            session.fail(&error.to_string());
            return 1;
        }
    };
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        session.fail("The system cannot find the path specified.");
        return 1;
    }
    let mut file = match fs::File::open(native) {
        Ok(file) => file,
        Err(error) => {
            session.fail(&error.to_string());
            return 1;
        }
    };
    let mut buffer = [0; 16 * 1024];
    loop {
        let length = match file.read(&mut buffer) {
            Ok(0) => return 0,
            Ok(length) => length,
            Err(error) => {
                session.fail(&error.to_string());
                return 1;
            }
        };
        if visit(visit_state, buffer.as_ptr(), length) != 0 {
            return 1;
        }
    }
}

unsafe extern "C" fn parse_arguments(
    state: *mut std::ffi::c_void,
    allowed_flags: *const u8,
    allowed_flag_count: usize,
    visit: Option<crate::module_interface::VisitArgument>,
    visit_state: *mut std::ffi::c_void,
) -> i32 {
    if state.is_null() || (allowed_flags.is_null() && allowed_flag_count != 0) {
        return 1;
    }
    let Some(visit) = visit else {
        return 1;
    };
    let session = &*state.cast::<Session>();
    let allowed = if allowed_flag_count == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(allowed_flags, allowed_flag_count)
    };
    for argument in session.module_arguments() {
        let kind = if argument.eq_ignore_ascii_case(b"/?") {
            ARGUMENT_HELP
        } else if argument.starts_with(b"/") && argument.len() == 2 {
            if allowed.contains(&argument[1].to_ascii_uppercase()) {
                ARGUMENT_FLAG
            } else {
                ARGUMENT_UNKNOWN
            }
        } else {
            ARGUMENT_POSITIONAL
        };
        if visit(visit_state, argument.as_ptr(), argument.len(), kind) != 0 {
            return 1;
        }
    }
    0
}

unsafe extern "C" fn resolve_path(
    state: *mut std::ffi::c_void,
    path: *const u8,
    path_length: usize,
    visit: Option<crate::module_interface::VisitPath>,
    visit_state: *mut std::ffi::c_void,
) -> i32 {
    if state.is_null() || (path.is_null() && path_length != 0) {
        return 1;
    }

    let Some(visit) = visit else {
        return 1;
    };
    let session = &*state.cast::<Session>();
    let bytes = if path_length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(path, path_length)
    };
    let path = match std::str::from_utf8(bytes) {
        Ok(path) => path,
        Err(_) => return 1,
    };
    let shown = match session.drives.shown(path) {
        Ok(shown) => shown,
        Err(_) => return 1,
    };
    visit(visit_state, shown.as_ptr(), shown.len())
}

unsafe extern "C" fn create_directory(
    state: *mut std::ffi::c_void,
    path: *const u8,
    path_length: usize,
) -> i32 {
    if state.is_null() || (path.is_null() && path_length != 0) {
        return 1;
    }
    let session = &mut *state.cast::<Session>();
    let bytes = std::slice::from_raw_parts(path, path_length);
    let path = match std::str::from_utf8(bytes) {
        Ok(path) => path,
        Err(_) => return 1,
    };
    let native = match session.drives.native(path) {
        Ok(native) => native,
        Err(error) => {
            session.fail(&error.to_string());
            return 1;
        }
    };
    match fs::create_dir_all(native) {
        Ok(()) => 0,
        Err(error) => {
            session.fail(&error.to_string());
            1
        }
    }
}

unsafe extern "C" fn copy_file(
    state: *mut std::ffi::c_void,
    source: *const u8,
    source_length: usize,
    target: *const u8,
    target_length: usize,
    text_mode: i32,
    verify: i32,
) -> i32 {
    if state.is_null()
        || (source.is_null() && source_length != 0)
        || (target.is_null() && target_length != 0)
    {
        return 1;
    }
    let session = &mut *state.cast::<Session>();
    let source = match std::str::from_utf8(std::slice::from_raw_parts(source, source_length)) {
        Ok(source) => source,
        Err(_) => return 1,
    };
    let target = match std::str::from_utf8(std::slice::from_raw_parts(target, target_length)) {
        Ok(target) => target,
        Err(_) => return 1,
    };
    let source = match session.drives.native(source) {
        Ok(source) => source,
        Err(error) => {
            session.fail(&error.to_string());
            return 1;
        }
    };
    let target = match session.drives.native(target) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&error.to_string());
            return 1;
        }
    };
    i32::from(!crate::interpreter::copy::copy_one(
        session,
        &source,
        &target,
        text_mode != 0,
        verify != 0,
        false,
    ))
}

unsafe extern "C" fn write_stdout(
    state: *mut std::ffi::c_void,
    bytes: *const u8,
    byte_length: usize,
) -> i32 {
    if state.is_null() || (bytes.is_null() && byte_length != 0) {
        return 1;
    }

    let session = &*state.cast::<Session>();
    let bytes = if byte_length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(bytes, byte_length)
    };
    i32::from(session.print(bytes).is_err())
}

unsafe extern "C" fn confirm_prompt(
    state: *mut std::ffi::c_void,
    bytes: *const u8,
    byte_length: usize,
) -> i32 {
    if state.is_null() || (bytes.is_null() && byte_length != 0) {
        return -1;
    }

    let session = &*state.cast::<Session>();
    let prompt = if byte_length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(bytes, byte_length)
    };
    match crate::interpreter::input::confirm(session, prompt) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

unsafe extern "C" fn wait_for_input(
    state: *mut std::ffi::c_void,
    bytes: *const u8,
    byte_length: usize,
) -> i32 {
    if state.is_null() || (bytes.is_null() && byte_length != 0) {
        return 1;
    }
    let session = &*state.cast::<Session>();
    let prompt = std::slice::from_raw_parts(bytes, byte_length);
    i32::from(crate::interpreter::input::wait(session, prompt).is_err())
}

struct OpenModule(*mut libc::c_void);

impl Drop for OpenModule {
    fn drop(&mut self) {
        unsafe {
            let _ = libc::dlclose(self.0);
        }
    }
}

fn dynamic_error() -> String {
    unsafe {
        let error = libc::dlerror();
        if error.is_null() {
            "dynamic loader failed without a diagnostic".to_owned()
        } else {
            dynamic_message(error)
        }
    }
}

unsafe fn dynamic_message(error: *const libc::c_char) -> String {
    std::ffi::CStr::from_ptr(error)
        .to_string_lossy()
        .into_owned()
}
