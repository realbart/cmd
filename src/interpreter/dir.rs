//! The `DIR` command.

use super::r#for::wildcard_matches;
use super::{paths, session::Session};
use crate::text::fold;
use crate::{drives::PathError, platform};
use std::io;

const WIDE_WIDTH: usize = 80;

pub(super) const HELP_TEXT: &[u8] =
    b"Displays a list of files and subdirectories in a directory.\n\
\n\
DIR [drive:][path][pattern] [/A[:attributes]] [/B] [/C] [/D] [/L] [/N]\n\
    [/P] [/Q] [/R] [/S]\n\
    [/W] [/X] [/4]\n\
\n\
  [drive:][path][pattern]\n\
              Selects the directory and one * or ? filename pattern.\n\
\n\
  /A[H|D|L|-H|-D|-L]\n\
              Filter hidden H, directory D and reparse L attributes.\n\
              Bare /A includes H.\n\
\n\
  /B          Show bare names without a header or summary.\n\
  /C          Use thousand separators in detailed sizes.\n\
              Use /-C to disable separators.\n\
  /D          Show a wide, terminal-width column layout.\n\
  /L          Lowercase displayed names.\n\
  /N          Select detailed rows with date, type/size and long name.\n\
  /O[:order]  Sort by N/E/G/S/D; - reverses the following key.\n\
  /P          Pause between screens. Recognized; paging service is open.\n\
  /Q          Show file ownership. Recognized; ownership service is open.\n\
  /R          Show alternate data streams. Recognized; stream service is open.\n\
  /S          Recurse; /B /S prints full virtual paths.\n\
  /T[:field]  Use W last written, C created, or A accessed time.\n\
  /W          Show a terminal-width wide layout.\n\
  /X          Show generated short names. Recognized; 8.3 service is open.\n\
  /4          Select four-digit years in detailed output.\n\
\n\
Plain DIR uses the detailed layout. Current detailed rows use modified UTC\n\
time until the culture service exists, followed by file/directory counts and\n\
available bytes. Volume label/serial headers, culture-aware dates,\n\
sorting, owner/stream/short-name fields and paging remain\n\
open. Other attribute selectors, sorting options, time-field options,\n\
multiple patterns and directory-spanning patterns are not accepted.\n";

struct DirOptions {
    bare: bool,
    wide: bool,
    columns: bool,
    lowercase: bool,
    four_digit_year: bool,
    thousand_separator: bool,
    long_format: bool,
    pause: bool,
    show_owner: bool,
    show_streams: bool,
    show_short_names: bool,
    recursive: bool,
    attributes: Option<Vec<(u8, bool)>>,
    sort: Option<Vec<(u8, bool)>>,
    time_field: u8,
    target: Vec<u8>,
}

pub fn run(session: &mut Session, rest: &[u8]) -> io::Result<()> {
    let argument = rest.trim_ascii();
    if argument.eq_ignore_ascii_case(b"/?") {
        return session.print(HELP_TEXT);
    }
    let options = match parse_options(session, argument) {
        Some(options) => options,
        None => return Ok(()),
    };
    let target = match paths::without_quotes(&options.target) {
        Ok(target) => target,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(());
        }
    };
    let (directory, pattern) = match split_target(&target) {
        Some(parts) => parts,
        None => {
            session.fail("DIR path is invalid.");
            return Ok(());
        }
    };
    let shown_directory = match session.drives.shown(directory) {
        Ok(directory) => directory,
        Err(error) => {
            session.fail(&path_error(error));
            return Ok(());
        }
    };
    if options.recursive {
        let output = if options.bare {
            recursive_bare(
                session,
                directory,
                pattern,
                options.lowercase,
                options.attributes.as_deref(),
            )?
        } else {
            recursive_detailed(session, directory, pattern, &options)?
        };
        if let Some(output) = output {
            session.set_status(0);
            session.print(&output)?;
        }

        fn recursive_detailed(
            session: &mut Session,
            directory: &str,
            pattern: &str,
            options: &DirOptions,
        ) -> io::Result<Option<Vec<u8>>> {
            let shown_directory = match session.drives.shown(directory) {
                Ok(directory) => directory,
                Err(error) => {
                    session.fail(&path_error(error));
                    return Ok(None);
                }
            };
            let found = match session.entries(directory) {
                Ok(entries) => entries,
                Err(error) => {
                    session.fail(&error);
                    return Ok(None);
                }
            };
            let children = found
                .iter()
                .filter(|entry| entry.file_type.is_dir())
                .map(|entry| entry.name.clone())
                .collect::<Vec<_>>();
            let available_bytes = session.drives.available_bytes(directory).ok();
            let mut entries = found
                .into_iter()
                .filter(|entry| {
                    attributes_match(
                        options.attributes.as_deref(),
                        entry.hidden,
                        entry.file_type.is_dir(),
                        entry.file_type.is_symlink(),
                    ) && wildcard_matches(pattern, &entry.name)
                })
                .map(|entry| DisplayEntry {
                    name: if options.lowercase {
                        entry.name.to_ascii_lowercase()
                    } else {
                        entry.name
                    },
                    directory: entry.file_type.is_dir(),
                    size: entry.size,
                    modified: entry.modified,
                    created: entry.created,
                    accessed: entry.accessed,
                })
                .collect::<Vec<_>>();
            sort_entries(
                &mut entries,
                options.lowercase,
                options.sort.as_deref(),
                options.time_field,
            );
            let mut output = render_detailed(&entries, options, &shown_directory, available_bytes);
            for child in children {
                let child_path = if directory.ends_with('\\') {
                    format!("{directory}{child}")
                } else {
                    format!("{directory}\\{child}")
                };
                if let Some(child_output) =
                    recursive_detailed(session, &child_path, pattern, options)?
                {
                    output.push(b'\n');
                    output.extend_from_slice(&child_output);
                } else {
                    return Ok(None);
                }
            }
            Ok(Some(output))
        }
        return Ok(());
    }
    let found = match session.entries(directory) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error);
            return Ok(());
        }
    };
    let available_bytes = session.drives.available_bytes(directory).ok();
    let mut entries = Vec::new();
    for entry in found {
        let _ = (entry.created, entry.accessed);
        let name = entry.name;
        if attributes_match(
            options.attributes.as_deref(),
            entry.hidden,
            entry.file_type.is_dir(),
            entry.file_type.is_symlink(),
        ) && wildcard_matches(pattern, &name)
        {
            entries.push(DisplayEntry {
                name,
                directory: entry.file_type.is_dir(),
                size: entry.size,
                modified: entry.modified,
                created: entry.created,
                accessed: entry.accessed,
            });
        }
    }
    sort_entries(
        &mut entries,
        options.lowercase,
        options.sort.as_deref(),
        options.time_field,
    );
    if entries.is_empty() && pattern != "*" {
        session.fail("File Not Found");
        return Ok(());
    }
    let entries = entries
        .into_iter()
        .map(|mut entry| {
            let name = if options.lowercase {
                entry.name.to_ascii_lowercase()
            } else {
                std::mem::take(&mut entry.name)
            };
            entry.name = if entry.directory && (options.wide || options.columns) {
                format!("[{name}]")
            } else {
                name
            };
            entry
        })
        .collect::<Vec<_>>();
    let output = if options.bare {
        render_bare(&entries)
    } else if options.wide || options.columns {
        render_wide(&entries, platform::terminal_width().unwrap_or(WIDE_WIDTH))
    } else if options.long_format {
        render_detailed(&entries, &options, &shown_directory, available_bytes)
    } else {
        Vec::new()
    };
    session.set_status(0);
    print_paged(session, &output, options.pause)
}

fn print_paged(session: &Session, output: &[u8], pause: bool) -> io::Result<()> {
    let Some(rows) = pause.then(platform::terminal_height).flatten() else {
        return session.print(output);
    };
    let page_rows = rows.saturating_sub(1).max(1);
    let mut start = 0;
    while start < output.len() {
        let mut end = start;
        for _ in 0..page_rows {
            let Some(newline) = output[end..].iter().position(|byte| *byte == b'\n') else {
                end = output.len();
                break;
            };
            end += newline + 1;
            if end >= output.len() {
                break;
            }
        }
        session.print(&output[start..end])?;
        if end < output.len() {
            super::input::wait(session, b"Press any key to continue . . .")?;
            session.print(b"\n")?;
        }
        start = end;
    }
    Ok(())
}

fn parse_options(session: &mut Session, argument: &[u8]) -> Option<DirOptions> {
    let mut options = DirOptions {
        bare: false,
        wide: false,
        columns: false,
        lowercase: false,
        four_digit_year: false,
        thousand_separator: true,
        long_format: false,
        pause: false,
        show_owner: false,
        show_streams: false,
        show_short_names: false,
        recursive: false,
        attributes: None,
        sort: None,
        time_field: b'W',
        target: Vec::new(),
    };
    let mut token = Vec::new();
    let mut quoted = false;
    for byte in argument.iter().copied().chain(std::iter::once(b' ')) {
        if byte == b'"' {
            quoted = !quoted;
            token.push(byte);
            continue;
        }
        if !quoted && byte.is_ascii_whitespace() {
            if token.is_empty() {
                continue;
            }
            if token.eq_ignore_ascii_case(b"/A") {
                options.attributes = Some(Vec::new());
            } else if token.len() > 2 && token[..2].eq_ignore_ascii_case(b"/A") {
                let value = token[2..].strip_prefix(b":").unwrap_or(&token[2..]);
                let mut attributes = Vec::new();
                let mut negate = false;
                for byte in value {
                    match byte {
                        b'-' => negate = true,
                        b'h' | b'H' | b'd' | b'D' | b'l' | b'L' => {
                            attributes.push((byte.to_ascii_uppercase(), !negate));
                            negate = false;
                        }
                        _ => {
                            session.fail("DIR /A attribute is not supported yet.");
                            return None;
                        }
                    }
                }
                options.attributes = Some(attributes);
            } else if token.eq_ignore_ascii_case(b"/B") {
                options.bare = true;
            } else if token.eq_ignore_ascii_case(b"/D") {
                options.columns = true;
            } else if token.eq_ignore_ascii_case(b"/W") {
                options.wide = true;
            } else if token.eq_ignore_ascii_case(b"/L") {
                options.lowercase = true;
            } else if token == b"/4" {
                options.four_digit_year = true;
            } else if token.eq_ignore_ascii_case(b"/C") {
                options.thousand_separator = true;
            } else if token.eq_ignore_ascii_case(b"/-C") {
                options.thousand_separator = false;
            } else if token.eq_ignore_ascii_case(b"/N") {
                options.long_format = true;
            } else if token.eq_ignore_ascii_case(b"/O") {
                options.sort = Some(vec![(b'G', false), (b'N', false)]);
            } else if token.len() > 2 && token[..2].eq_ignore_ascii_case(b"/O") {
                let value = token[2..].strip_prefix(b":").unwrap_or(&token[2..]);
                let mut reverse = false;
                let mut sort = Vec::new();
                for byte in value {
                    match byte {
                        b'-' => reverse = true,
                        b'n' | b'N' | b'e' | b'E' | b'g' | b'G' | b's' | b'S' | b'd' | b'D' => {
                            sort.push((byte.to_ascii_uppercase(), reverse));
                            reverse = false;
                        }
                        _ => {
                            session.fail("DIR /O sort key is not supported.");
                            return None;
                        }
                    }
                }
                if reverse || sort.is_empty() {
                    session.fail("DIR /O sort key is not supported.");
                    return None;
                }
                options.sort = Some(sort);
            } else if token.eq_ignore_ascii_case(b"/P") {
                options.pause = true;
            } else if token.eq_ignore_ascii_case(b"/T") {
                options.time_field = b'W';
            } else if token.len() > 2 && token[..2].eq_ignore_ascii_case(b"/T") {
                let value = token[2..].strip_prefix(b":").unwrap_or(&token[2..]);
                if let [field] = value {
                    let field = field.to_ascii_uppercase();
                    if matches!(field, b'W' | b'C' | b'A') {
                        options.time_field = field;
                    } else {
                        session.fail("DIR /T time field is not supported.");
                        return None;
                    }
                } else {
                    session.fail("DIR /T time field is not supported.");
                    return None;
                }
            } else if token.eq_ignore_ascii_case(b"/Q") {
                options.show_owner = true;
            } else if token.eq_ignore_ascii_case(b"/R") {
                options.show_streams = true;
            } else if token.eq_ignore_ascii_case(b"/X") {
                options.show_short_names = true;
            } else if token.eq_ignore_ascii_case(b"/S") {
                options.recursive = true;
            } else if token.starts_with(b"/") {
                session.fail(&format!(
                    "DIR option is not supported: {}",
                    String::from_utf8_lossy(&token)
                ));
                return None;
            } else {
                if !options.target.is_empty() {
                    session.fail("DIR accepts only one path or pattern.");
                    return None;
                }
                options.target = std::mem::take(&mut token);
                continue;
            }
            token.clear();
            continue;
        }
        token.push(byte);
    }
    if !options.bare && !options.wide && !options.columns {
        options.long_format = true;
    }
    Some(options)
}

fn recursive_bare(
    session: &mut Session,
    directory: &str,
    pattern: &str,
    lowercase: bool,
    attributes: Option<&[(u8, bool)]>,
) -> io::Result<Option<Vec<u8>>> {
    let shown = match session.drives.shown(directory) {
        Ok(shown) => shown,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(None);
        }
    };
    let mut entries = match session.entries(directory) {
        Ok(entries) => entries,
        Err(error) => {
            session.fail(&error.to_string());
            return Ok(None);
        }
    };
    entries.sort_by_key(|entry| fold(entry.name.as_bytes()));
    let mut output = Vec::new();
    let mut directories = Vec::new();
    for entry in entries {
        let hidden = entry.hidden;
        if attributes_match(
            attributes,
            hidden,
            entry.file_type.is_dir(),
            entry.file_type.is_symlink(),
        ) && wildcard_matches(pattern, &entry.name)
        {
            let path = if shown.ends_with('\\') {
                format!("{shown}{}", entry.name)
            } else {
                format!("{shown}\\{}", entry.name)
            };
            output.extend_from_slice(
                if lowercase {
                    path.to_ascii_lowercase()
                } else {
                    path
                }
                .as_bytes(),
            );
            output.push(b'\n');
        }
        if entry.file_type.is_dir() {
            directories.push(entry.name);
        }
    }
    for name in directories {
        let child = if directory.ends_with('\\') {
            format!("{directory}{name}")
        } else {
            format!("{directory}\\{name}")
        };
        if let Some(child_output) = recursive_bare(session, &child, pattern, lowercase, attributes)?
        {
            output.extend_from_slice(&child_output);
        } else {
            return Ok(None);
        }
    }
    Ok(Some(output))
}

fn attributes_match(
    attributes: Option<&[(u8, bool)]>,
    hidden: bool,
    directory: bool,
    reparse: bool,
) -> bool {
    match attributes {
        None => !hidden,
        Some([]) => true,
        Some(attributes) => attributes.iter().all(|(attribute, wanted)| {
            let actual = match attribute {
                b'H' => hidden,
                b'D' => directory,
                b'L' => reparse,
                _ => false,
            };
            actual == *wanted
        }),
    }
}

struct DisplayEntry {
    name: String,
    directory: bool,
    size: u64,
    modified: Option<std::time::SystemTime>,
    created: Option<std::time::SystemTime>,
    accessed: Option<std::time::SystemTime>,
}

fn render_bare(entries: &[DisplayEntry]) -> Vec<u8> {
    let mut output = Vec::new();
    for entry in entries {
        output.extend_from_slice(entry.name.as_bytes());
        output.push(b'\n');
    }

    output
}

fn sort_entries(
    entries: &mut [DisplayEntry],
    unsorted: bool,
    sort: Option<&[(u8, bool)]>,
    time_field: u8,
) {
    if let Some(keys) = sort {
        entries.sort_by(|left, right| {
            for (key, reverse) in keys {
                let ordering = match key {
                    b'N' => fold(left.name.as_bytes()).cmp(&fold(right.name.as_bytes())),
                    b'E' => {
                        let left_extension = left.name.rsplit_once('.').map_or("", |(_, x)| x);
                        let right_extension = right.name.rsplit_once('.').map_or("", |(_, x)| x);
                        fold(left_extension.as_bytes()).cmp(&fold(right_extension.as_bytes()))
                    }
                    b'G' => right.directory.cmp(&left.directory),
                    b'S' => left.size.cmp(&right.size),
                    b'D' => selected_time(left, time_field).cmp(&selected_time(right, time_field)),
                    _ => std::cmp::Ordering::Equal,
                };
                if ordering != std::cmp::Ordering::Equal {
                    return if *reverse {
                        ordering.reverse()
                    } else {
                        ordering
                    };
                }
            }
            std::cmp::Ordering::Equal
        });
    } else if !unsorted {
        entries.sort_by_key(|entry| fold(entry.name.as_bytes()));
    }
}

fn selected_time(entry: &DisplayEntry, field: u8) -> Option<std::time::SystemTime> {
    match field {
        b'C' => entry.created,
        b'A' => entry.accessed,
        _ => entry.modified,
    }
}

fn render_wide(entries: &[DisplayEntry], terminal_width: usize) -> Vec<u8> {
    if entries.is_empty() {
        return Vec::new();
    }
    let width = entries.iter().map(|entry| entry.name.len()).max().unwrap() + 2;
    let columns = (terminal_width.max(1) / width).max(1);
    let mut output = Vec::new();
    for row in entries.chunks(columns) {
        for entry in row {
            output.extend_from_slice(entry.name.as_bytes());
            output.extend(std::iter::repeat_n(b' ', width - entry.name.len()));
        }

        output.push(b'\n');
    }
    output
}

fn render_detailed(
    entries: &[DisplayEntry],
    options: &DirOptions,
    shown_directory: &str,
    available_bytes: Option<u64>,
) -> Vec<u8> {
    let mut output = format!(" Directory of {shown_directory}\n\n").into_bytes();
    let mut files = 0;
    let mut directories = 0;
    let mut total_bytes = 0;
    for entry in entries {
        if entry.directory {
            directories += 1;
        } else {
            files += 1;
            total_bytes += entry.size;
        }
        let time = selected_time(entry, options.time_field)
            .and_then(|time| platform::format_utc_time(time, options.four_digit_year))
            .unwrap_or_else(|| "????-??-?? ??:??".to_owned());
        let size = if entry.directory {
            "<DIR>".to_owned()
        } else {
            format_integer(entry.size, options.thousand_separator)
        };
        output.extend_from_slice(
            format!("{time}  {size:>17} {name}\n", name = entry.name).as_bytes(),
        );
    }
    output.extend_from_slice(
        format!(
            "{files:>16} File(s) {:>17} bytes\n{directories:>16} Dir(s)  {}\n",
            format_integer(total_bytes, options.thousand_separator),
            available_bytes.map_or_else(String::new, |bytes| format!(
                "{} bytes free",
                format_integer(bytes, options.thousand_separator)
            ))
        )
        .as_bytes(),
    );
    output
}

fn format_integer(value: u64, grouped: bool) -> String {
    let digits = value.to_string();
    if !grouped {
        return digits;
    }
    let mut output = String::new();
    for (index, digit) in digits.bytes().rev().enumerate() {
        if index != 0 && index % 3 == 0 {
            output.push(',');
        }
        output.push(char::from(digit));
    }
    output.chars().rev().collect()
}

fn split_target(target: &str) -> Option<(&str, &str)> {
    if target.is_empty() {
        return Some((".", "*"));
    }
    let has_wildcard = target.contains(['*', '?']);
    if !has_wildcard {
        return Some((target, "*"));
    }
    let separator = target.rfind(['\\', '/']);
    let split = match separator {
        Some(index) => (index + 1, true),
        None if target.as_bytes().get(1) == Some(&b':') => (2, false),
        None => return Some((".", target)),
    };
    let (directory, pattern) = target.split_at(split.0);
    if pattern.is_empty() {
        return None;
    }
    let directory = directory.strip_suffix(['\\', '/']).unwrap_or(directory);
    Some((if directory.is_empty() { "." } else { directory }, pattern))
}

fn path_error(error: PathError) -> String {
    match error {
        PathError::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            PathError::NoSuchPath.to_string()
        }
        PathError::Io(error) if error.kind() == io::ErrorKind::NotADirectory => {
            "The directory name is invalid.".to_owned()
        }
        error => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{render_wide, sort_entries, DisplayEntry};

    #[test]
    fn wide_layout_uses_the_supplied_terminal_width() {
        let entries = [
            DisplayEntry {
                name: "alpha".to_owned(),
                directory: false,
                size: 0,
                modified: None,
                created: None,
                accessed: None,
            },
            DisplayEntry {
                name: "bravo".to_owned(),
                directory: false,
                size: 0,
                modified: None,
                created: None,
                accessed: None,
            },
        ];
        assert_eq!(render_wide(&entries, 8), b"alpha  \nbravo  \n");
        assert_eq!(render_wide(&entries, 20), b"alpha  bravo  \n");
    }

    #[test]
    fn lowercase_mode_preserves_enumeration_order() {
        let mut entries = vec![
            DisplayEntry {
                name: "zulu".to_owned(),
                directory: false,
                size: 0,
                modified: None,
                created: None,
                accessed: None,
            },
            DisplayEntry {
                name: "Alpha".to_owned(),
                directory: false,
                size: 0,
                modified: None,
                created: None,
                accessed: None,
            },
        ];
        sort_entries(&mut entries, true, None, b'W');
        assert_eq!(entries[0].name, "zulu");
    }
}
