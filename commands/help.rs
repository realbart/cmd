//! The external HELP.EXE command module.

#[macro_use]
#[path = "../src/module_interface.rs"]
#[allow(dead_code)]
mod module_interface;

use module_interface::{
    ModuleContext, ARGUMENTS_INTERFACE_VERSION, ARGUMENT_HELP, ARGUMENT_POSITIONAL,
    ARGUMENT_UNKNOWN, FILESYSTEM_INTERFACE_VERSION, HELP_MARKER, INTERFACE_VERSION,
};

#[export_name = help_marker_symbol!()]
pub static MODULE_MARKER: [u8; HELP_MARKER.len()] = HELP_MARKER;

const FAILED: i32 = 1;

#[derive(Default)]
struct ParsedHelp {
    command: *const u8,
    command_length: usize,
    invalid: bool,
}

unsafe extern "C" fn visit_help_argument(
    state: *mut std::ffi::c_void,
    bytes: *const u8,
    byte_length: usize,
    kind: u32,
) -> i32 {
    let Some(parsed) = state.cast::<ParsedHelp>().as_mut() else {
        return 1;
    };
    match kind {
        ARGUMENT_POSITIONAL | ARGUMENT_UNKNOWN if parsed.command.is_null() => {
            parsed.command = bytes;
            parsed.command_length = byte_length;
            0
        }
        ARGUMENT_HELP => {
            parsed.command = std::ptr::null();
            parsed.command_length = 0;
            0
        }
        ARGUMENT_POSITIONAL | ARGUMENT_UNKNOWN => 0,
        _ => {
            parsed.invalid = true;
            1
        }
    }
}

#[export_name = help_execute_symbol!()]
pub unsafe extern "C" fn execute(context: *const ModuleContext) -> i32 {
    let Some(context) = context.as_ref() else {
        return FAILED;
    };
    if context.interface_version != INTERFACE_VERSION {
        return FAILED;
    }
    let Some(filesystem) = context.filesystem.as_ref() else {
        return FAILED;
    };
    if filesystem.interface_version != FILESYSTEM_INTERFACE_VERSION {
        return FAILED;
    }
    if filesystem.enumerate_directory.is_none() || filesystem.read_file.is_none() {
        return FAILED;
    }
    let Some(arguments) = context.argument_service.as_ref() else {
        return FAILED;
    };
    if arguments.interface_version != ARGUMENTS_INTERFACE_VERSION {
        return FAILED;
    }
    let mut parsed = ParsedHelp::default();
    let Some(parse) = arguments.parse else {
        return FAILED;
    };
    if parse(
        context.state,
        std::ptr::null(),
        0,
        Some(visit_help_argument),
        (&mut parsed as *mut ParsedHelp).cast(),
    ) != 0
        || parsed.invalid
    {
        return FAILED;
    }
    match context.render_help {
        Some(render_help) => render_help(context.state, parsed.command, parsed.command_length),
        None => FAILED,
    }
}
