// What `bat` and the `cmd` module share. Included by both builds, so it only holds
// what needs nothing else.

/// The exported data that marks a file as `cmd`; its last byte is the interface version.
macro_rules! marker_symbol {
    () => {
        "bat_cmd_module"
    };
}

/// The exported function that runs `cmd`.
macro_rules! execute_symbol {
    () => {
        "bat_cmd_execute"
    };
}

pub const MARKER_SYMBOL: &str = marker_symbol!();
pub const EXECUTE_SYMBOL: &str = execute_symbol!();
/// The contents of the marker for interface version 1.
pub const MARKER: [u8; 16] = *b"BAT cmd module\0\x01";
