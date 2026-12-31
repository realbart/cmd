//! The `cmd.exe` command file. Until `bat` can load modules it only has to be
//! recognizable; `bat` handles `cmd` itself in the meantime.

#[macro_use]
#[path = "../src/module_interface.rs"]
#[allow(dead_code)]
mod module_interface;

use module_interface::{ModuleContext, CMD_MARKER};

#[export_name = cmd_marker_symbol!()]
pub static MODULE_MARKER: [u8; CMD_MARKER.len()] = CMD_MARKER;

/// The status of a command that could not do its work.
const FAILED: i32 = 1;

#[export_name = cmd_execute_symbol!()]
pub unsafe extern "C" fn execute(_context: *const ModuleContext) -> i32 {
    FAILED
}
