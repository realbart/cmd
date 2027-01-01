// What `bat` and command files share. Included by every native-module build, so
// it only holds definitions that need nothing else.

use std::ffi::{c_char, c_void};

macro_rules! cmd_marker_symbol {
    () => {
        "bat_cmd_module"
    };
}

macro_rules! cmd_execute_symbol {
    () => {
        "bat_cmd_execute"
    };
}

macro_rules! help_marker_symbol {
    () => {
        "bat_help_module"
    };
}

macro_rules! help_execute_symbol {
    () => {
        "bat_help_execute"
    };
}

macro_rules! tree_marker_symbol {
    () => {
        "bat_tree_module"
    };
}

macro_rules! tree_execute_symbol {
    () => {
        "bat_tree_execute"
    };
}

macro_rules! doskey_marker_symbol {
    () => {
        "bat_doskey_module"
    };
}

macro_rules! doskey_execute_symbol {
    () => {
        "bat_doskey_execute"
    };
}

macro_rules! xcopy_marker_symbol {
    () => {
        "bat_xcopy_module"
    };
}

macro_rules! xcopy_execute_symbol {
    () => {
        "bat_xcopy_execute"
    };
}

pub const CMD_MARKER_SYMBOL: &str = cmd_marker_symbol!();
pub const CMD_EXECUTE_SYMBOL: &str = cmd_execute_symbol!();
pub const CMD_MARKER: [u8; 16] = *b"BAT cmd module\0\x04";
pub const HELP_MARKER_SYMBOL: &str = help_marker_symbol!();
pub const HELP_EXECUTE_SYMBOL: &str = help_execute_symbol!();
pub const HELP_MARKER: [u8; 17] = *b"BAT help module\0\x04";
pub const TREE_MARKER_SYMBOL: &str = tree_marker_symbol!();
pub const TREE_EXECUTE_SYMBOL: &str = tree_execute_symbol!();
pub const TREE_MARKER: [u8; 17] = *b"BAT tree module\0\x04";
pub const DOSKEY_MARKER_SYMBOL: &str = doskey_marker_symbol!();
pub const DOSKEY_EXECUTE_SYMBOL: &str = doskey_execute_symbol!();
pub const DOSKEY_MARKER: [u8; 19] = *b"BAT doskey module\0\x04";
pub const XCOPY_MARKER_SYMBOL: &str = xcopy_marker_symbol!();
pub const XCOPY_EXECUTE_SYMBOL: &str = xcopy_execute_symbol!();
pub const XCOPY_MARKER: [u8; 18] = *b"BAT xcopy module\0\x04";
pub const INTERFACE_VERSION: u32 = 4;
pub const FILESYSTEM_INTERFACE_VERSION: u32 = 5;
pub const ARGUMENTS_INTERFACE_VERSION: u32 = 1;
pub const DOSKEY_INTERFACE_VERSION: u32 = 1;

pub const ENTRY_FILE: u32 = 1;
pub const ENTRY_DIRECTORY: u32 = 2;
pub const ENTRY_SYMLINK: u32 = 3;
pub const ENTRY_OTHER: u32 = 4;
pub const ENTRY_DIRECTORY_SYMLINK: u32 = 5;
pub const ENTRY_HIDDEN: u32 = 0x100;

pub type RenderHelp =
    unsafe extern "C" fn(state: *mut c_void, command: *const u8, command_length: usize) -> i32;

pub const ARGUMENT_POSITIONAL: u32 = 1;
pub const ARGUMENT_HELP: u32 = 2;
pub const ARGUMENT_FLAG: u32 = 3;
pub const ARGUMENT_UNKNOWN: u32 = 4;

pub type VisitArgument = unsafe extern "C" fn(
    state: *mut c_void,
    bytes: *const u8,
    byte_length: usize,
    kind: u32,
) -> i32;

pub type ParseArguments = unsafe extern "C" fn(
    state: *mut c_void,
    allowed_flags: *const u8,
    allowed_flag_count: usize,
    visit: Option<VisitArgument>,
    visit_state: *mut c_void,
) -> i32;

#[repr(C)]
pub struct ModuleArguments {
    pub interface_version: u32,
    pub parse: Option<ParseArguments>,
}

pub type VisitDirectoryEntry = unsafe extern "C" fn(
    state: *mut c_void,
    name: *const u8,
    name_length: usize,
    entry_kind: u32,
) -> i32;

pub type EnumerateDirectory = unsafe extern "C" fn(
    state: *mut c_void,
    path: *const u8,
    path_length: usize,
    visit: Option<VisitDirectoryEntry>,
    visit_state: *mut c_void,
) -> i32;

pub type VisitFileChunk =
    unsafe extern "C" fn(state: *mut c_void, bytes: *const u8, byte_length: usize) -> i32;

pub type ReadFile = unsafe extern "C" fn(
    state: *mut c_void,
    path: *const u8,
    path_length: usize,
    visit: Option<VisitFileChunk>,
    visit_state: *mut c_void,
) -> i32;

pub type CreateDirectory =
    unsafe extern "C" fn(state: *mut c_void, path: *const u8, path_length: usize) -> i32;

pub type CopyFile = unsafe extern "C" fn(
    state: *mut c_void,
    source: *const u8,
    source_length: usize,
    target: *const u8,
    target_length: usize,
    text_mode: i32,
    verify: i32,
) -> i32;

pub type ResolvePath = unsafe extern "C" fn(
    state: *mut c_void,
    path: *const u8,
    path_length: usize,
    visit: Option<VisitPath>,
    visit_state: *mut c_void,
) -> i32;

pub type VisitPath =
    unsafe extern "C" fn(state: *mut c_void, bytes: *const u8, byte_length: usize) -> i32;

#[repr(C)]
pub struct ModuleFilesystem {
    pub interface_version: u32,
    pub enumerate_directory: Option<EnumerateDirectory>,
    pub read_file: Option<ReadFile>,
    pub create_directory: Option<CreateDirectory>,
    pub copy_file: Option<CopyFile>,
    pub resolve_path: Option<ResolvePath>,
}

#[repr(C)]
pub struct ModuleContext {
    pub interface_version: u32,
    pub argument_count: usize,
    pub arguments: *const *const c_char,
    pub state: *mut c_void,
    pub render_help: Option<RenderHelp>,
    /// Null if no filesystem service is available to the command module.
    pub filesystem: *const ModuleFilesystem,
    /// Null if the module wants to parse raw arguments itself.
    pub argument_service: *const ModuleArguments,
    pub write_stdout: Option<WriteStdout>,
    /// Null unless the module is the DOSKEY command.
    pub doskey: *const ModuleDoskey,
    pub confirm: Option<ConfirmPrompt>,
    pub wait: Option<WaitForInput>,
}

pub type WriteStdout =
    unsafe extern "C" fn(state: *mut c_void, bytes: *const u8, byte_length: usize) -> i32;
pub type ConfirmPrompt =
    unsafe extern "C" fn(state: *mut c_void, bytes: *const u8, byte_length: usize) -> i32;
pub type WaitForInput =
    unsafe extern "C" fn(state: *mut c_void, bytes: *const u8, byte_length: usize) -> i32;

pub type ExecuteDoskey =
    unsafe extern "C" fn(state: *mut c_void, arguments: *const u8, argument_length: usize) -> i32;

#[repr(C)]
pub struct ModuleDoskey {
    pub interface_version: u32,
    pub execute: Option<ExecuteDoskey>,
}
