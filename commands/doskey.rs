//! The external DOSKEY.EXE command module.

#[macro_use]
#[path = "../src/module_interface.rs"]
#[allow(dead_code)]
mod module_interface;

use module_interface::{ModuleContext, DOSKEY_INTERFACE_VERSION, DOSKEY_MARKER, INTERFACE_VERSION};
use std::ffi::{c_void, CStr};

#[export_name = doskey_marker_symbol!()]
pub static MODULE_MARKER: [u8; DOSKEY_MARKER.len()] = DOSKEY_MARKER;

const HELP: &[u8] = br#"Edits command lines, recalls Windows commands, and creates macros.

DOSKEY [/REINSTALL] [/LISTSIZE=size] [/MACROS[:ALL | :exename]]
       [/HISTORY] [/INSERT | /OVERSTRIKE] [/EXENAME=exename]
       [/MACROFILE=filename] [macroname=[text]]

  /REINSTALL          Installs a new copy of Doskey.
  /LISTSIZE=size      Sets size of command history buffer.
  /MACROS             Displays all Doskey macros.
  /MACROS:ALL         Displays all Doskey macros for all executables.
  /MACROS:exename     Displays all Doskey macros for the given executable.
  /HISTORY            Displays all commands stored in memory.
  /INSERT             Specifies that new text is inserted.
  /OVERSTRIKE         Specifies that new text overwrites.
  /EXENAME=exename    Specifies the executable.
  /MACROFILE=filename Specifies a file of macros to install.
  macroname           Specifies a name for a macro.
  text                Specifies commands to record.

UP and DOWN ARROWS recall commands. LEFT and RIGHT ARROWS move the cursor.
ESC clears the command line. Page Up and Page Down select history endpoints.

Macro substitutions: $T command separator, $1-$9 parameters, $*, $G, $L,
$B, and $$.
"#;

unsafe extern "C" fn write_stdout(context: &ModuleContext, bytes: &[u8]) -> i32 {
    context
        .write_stdout
        .map_or(1, |write| write(context.state, bytes.as_ptr(), bytes.len()))
}

unsafe extern "C" fn execute(context: *const ModuleContext) -> i32 {
    let Some(context) = context.as_ref() else {
        return 1;
    };
    if context.interface_version != INTERFACE_VERSION {
        return 1;
    }
    if context.argument_count == 0 {
        return 0;
    }
    if context.argument_count == 1 {
        let pointer = *context.arguments;
        if pointer.is_null() {
            return 1;
        }
        let argument = CStr::from_ptr(pointer).to_bytes();
        if argument.eq_ignore_ascii_case(b"/?") {
            return write_stdout(context, HELP);
        }
    }
    let Some(service) = context.doskey.as_ref() else {
        return 1;
    };
    if service.interface_version != DOSKEY_INTERFACE_VERSION {
        return 1;
    }
    let Some(run) = service.execute else {
        return 1;
    };
    let mut arguments = Vec::new();
    let pointers = std::slice::from_raw_parts(context.arguments, context.argument_count);
    for (index, pointer) in pointers.iter().enumerate() {
        if index != 0 {
            arguments.push(b' ');
        }
        if pointer.is_null() {
            return 1;
        }
        arguments.extend_from_slice(CStr::from_ptr(*pointer).to_bytes());
    }
    run(context.state, arguments.as_ptr(), arguments.len())
}

#[export_name = doskey_execute_symbol!()]
pub unsafe extern "C" fn doskey(context: *const ModuleContext) -> i32 {
    execute(context)
}
