//! The `cmd.exe` command file. Until `bat` can load modules it only has to be
//! recognizable; `bat` handles `cmd` itself in the meantime.

#[macro_use]
#[path = "../src/module_interface.rs"]
#[allow(dead_code)]
mod module_interface;

use module_interface::MARKER;

#[export_name = marker_symbol!()]
pub static MODULE_MARKER: [u8; MARKER.len()] = MARKER;

/// The status of a command that could not do its work.
const FAILED: i32 = 1;

/// Will receive the context and arguments once that interface has been designed.
#[export_name = execute_symbol!()]
pub extern "C" fn execute() -> i32 {
    FAILED
}
