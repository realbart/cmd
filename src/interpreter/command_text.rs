//! Composes the command text passed to `-c` and `-k`.

use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStrExt;

const METACHARACTERS: &[u8] = b"&|<>()^*?[]";

pub fn compose(arguments: &[OsString]) -> io::Result<Vec<u8>> {
    let Some((command, parameters)) = arguments.split_first() else {
        return Ok(Vec::new());
    };
    let mut text = command.as_os_str().as_bytes().to_vec();
    for parameter in parameters {
        let bytes = parameter.as_os_str().as_bytes();
        if bytes
            .iter()
            .any(|&byte| matches!(byte, b'"' | b'\r' | b'\n'))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "an extra argument contains a quote or line break and cannot be represented safely",
            ));
        }
        text.push(b' ');
        if bytes.is_empty()
            || bytes
                .iter()
                .any(|byte| byte.is_ascii_whitespace() || METACHARACTERS.contains(byte))
        {
            text.push(b'"');
            text.extend_from_slice(bytes);
            text.push(b'"');
        } else {
            text.extend_from_slice(bytes);
        }
    }
    Ok(text)
}
