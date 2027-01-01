//! The interpreter and the platform services behind the `bat` program.

pub mod command_line;
mod configuration;
mod attributes;
pub mod dos_directory;
mod drives;
pub mod expansion;
pub mod interpreter;
mod lookup;
pub mod mappings;
mod module_file;
#[doc(hidden)]
#[cfg(unix)]
pub mod module_loader;
mod module_interface;
pub mod platform;
pub mod shared_state;
mod search_path;
mod text;
pub mod variables;
mod virtual_path;
