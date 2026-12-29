//! The interpreter and the platform services behind the `bat` program.

pub mod command_line;
pub mod dos_directory;
pub mod expansion;
pub mod interpreter;
mod module_file;
mod module_interface;
pub mod platform;
mod text;
pub mod variables;
