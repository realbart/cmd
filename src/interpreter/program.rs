//! Direct native programs.

use super::session::Session;
use super::{external, Context};
use crate::platform;
use std::ffi::OsString;
use std::io;
use std::process::Command;

const CANNOT_EXECUTE: i32 = 126;

pub fn run(context: &Context) -> io::Result<i32> {
    let session = Session::new(context)?;
    let Some((program, arguments)) = context.arguments.split_first() else {
        unreachable!("a session is handled by the prompt")
    };
    let result = run_program(&session, program, arguments);
    match platform::end_requested() {
        Some(status) => Ok(status),
        None => result,
    }
}

fn run_program(session: &Session, program: &OsString, arguments: &[OsString]) -> io::Result<i32> {
    let mut command = Command::new(program);
    command.args(arguments);
    session
        .apply_environment(&mut command)
        .map_err(io::Error::other)?;
    match external::run_native(session, &mut command) {
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            eprintln!("bat: cannot run {}: {error}", program.to_string_lossy());
            Ok(CANNOT_EXECUTE)
        }
        result => result,
    }
}
