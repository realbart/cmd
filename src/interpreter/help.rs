//! Runtime command help shared by `COMMAND /?` and `HELP COMMAND`.

use super::programs;
use super::session::Session;
use crate::text::fold;
use std::io;

pub(crate) const COMMAND_NAMES: &[&[u8]] = &[
    b"CALL",
    b"CD",
    b"CHDIR",
    b"COPY",
    b"DEL",
    b"DIR",
    b"ECHO",
    b"ENDLOCAL",
    b"ERASE",
    b"EXIT",
    b"FOR",
    b"GOTO",
    b"IF",
    b"MD",
    b"MKDIR",
    b"MKLINK",
    b"MOVE",
    b"PROMPT",
    b"RD",
    b"REM",
    b"REN",
    b"RENAME",
    b"RMDIR",
    b"SET",
    b"ATTRIB",
    b"SETLOCAL",
    b"SHIFT",
    b"TYPE",
];

const COMMANDS: &[u8] = b"CMD internal commands are:\n\
CALL       Invoke a batch file or subroutine\n\
ATTRIB     Display or change file attributes\n\
COPY       Copy one regular file\n\
CD CHDIR   Change the current directory\n\
DEL ERASE  Delete one regular file\n\
DIR        List bare directory entries with /B\n\
ECHO       Display text or control batch command echo\n\
ENDLOCAL   End localization of environment changes\n\
EXIT       End the interpreter or current batch file\n\
FOR        Run a command for each entry in a set\n\
GOTO       Continue at a label in a batch file\n\
IF         Run a command conditionally\n\
MOVE       Move one regular file\n\
MD MKDIR   Create directories\n\
MKLINK     Create a hard or symbolic link\n\
PROMPT     Change the command prompt\n\
RD RMDIR   Remove an empty directory\n\
REM        Ignore the rest of a line\n\
REN RENAME Rename one file or directory\n\
SET        Display or change environment variables\n\
SETLOCAL   Localize environment changes in a batch file\n\
SHIFT      Shift batch-file parameters\n\
TYPE       Display a file's bytes\n\
\n\
Enter HELP <command> for further information on commands with a help page.\n";

pub fn show_or_list(session: &mut Session, command: &[u8]) -> io::Result<()> {
    if command.is_empty() {
        session.print(COMMANDS)
    } else {
        show(session, command)
    }
}

pub fn show(session: &mut Session, command: &[u8]) -> io::Result<()> {
    match fold(command).as_slice() {
        b"FOR" => return session.print(super::r#for::HELP_TEXT),
        b"IF" => return session.print(super::r#if::HELP_TEXT),
        b"CD" | b"CHDIR" => return session.print(super::cd::HELP_TEXT),
        b"ECHO" => return session.print(super::echo::HELP_TEXT),
        b"SET" => return session.print(super::set::HELP_TEXT),
        b"ATTRIB" => return session.print(super::attrib::HELP_TEXT),
        b"PROMPT" => return session.print(super::prompt::HELP_TEXT),
        b"EXIT" => return session.print(super::r#exit::HELP_TEXT),
        b"CALL" => return session.print(super::call::HELP_TEXT),
        b"GOTO" => return session.print(super::goto::HELP_TEXT),
        b"SHIFT" => return session.print(super::shift::HELP_TEXT),
        b"REM" => return session.print(super::rem::HELP_TEXT),
        b"TYPE" => return session.print(super::type_::HELP_TEXT),
        b"DIR" => return session.print(super::dir::HELP_TEXT),
        b"DEL" | b"ERASE" => return session.print(super::del::HELP_TEXT),
        b"MOVE" => return session.print(super::move_::HELP_TEXT),
        b"COPY" => return session.print(super::copy::HELP_TEXT),
        b"REN" | b"RENAME" => return session.print(super::ren::HELP_TEXT),
        b"MD" | b"MKDIR" => return session.print(super::md::HELP_TEXT),
        b"RD" | b"RMDIR" => return session.print(super::rd::HELP_TEXT),
        b"MKLINK" => return session.print(super::mklink::HELP_TEXT),
        b"SETLOCAL" | b"ENDLOCAL" => return session.print(super::setlocal::HELP_TEXT),
        b"DOSKEY" => {
            #[cfg(unix)]
            {
                let file = match programs::find(session, b"doskey.exe") {
                    Ok(file) | Err(programs::Missing::NotExecutable(file)) => file,
                    Err(_) => {
                        session.fail("No help is available for this command.");
                        return Ok(());
                    }
                };
                match crate::module_loader::load_doskey_and_run(
                    file.as_path(),
                    session,
                    &[b"/?".to_vec()],
                ) {
                    Ok(0) => return Ok(()),
                    Ok(_) => return Ok(()),
                    Err(error) => {
                        session.fail(&error.to_string());
                        return Ok(());
                    }
                }
            }
            #[cfg(not(unix))]
            {
                session.fail("DOSKEY help requires command modules on this platform.");
                return Ok(());
            }
        }
        b"XCOPY" => {
            #[cfg(unix)]
            {
                let file = match programs::find(session, b"xcopy.exe") {
                    Ok(file) | Err(programs::Missing::NotExecutable(file)) => file,
                    Err(_) => {
                        session.fail("No help is available for this command.");
                        return Ok(());
                    }
                };
                match crate::module_loader::load_xcopy_and_run(
                    file.as_path(),
                    session,
                    &[b"/?".to_vec()],
                ) {
                    Ok(_) => return Ok(()),
                    Err(error) => {
                        session.fail(&error.to_string());
                        return Ok(());
                    }
                }
            }
            #[cfg(not(unix))]
            {
                session.fail("XCOPY help requires command modules on this platform.");
                return Ok(());
            }
        }
        _ => {}
    }
    session.fail("No help is available for this command.");
    Ok(())
}
