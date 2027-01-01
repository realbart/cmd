//! The external XCOPY.EXE command module.

#[macro_use]
#[path = "../src/module_interface.rs"]
#[allow(dead_code)]
mod module_interface;

use module_interface::{
    ModuleContext, ENTRY_DIRECTORY, ENTRY_FILE, ENTRY_HIDDEN, FILESYSTEM_INTERFACE_VERSION,
    INTERFACE_VERSION, XCOPY_MARKER,
};
use std::collections::BTreeSet;
use std::ffi::{c_void, CStr};

#[export_name = xcopy_marker_symbol!()]
pub static MODULE_MARKER: [u8; XCOPY_MARKER.len()] = XCOPY_MARKER;

const HELP: &[u8] =
    b"XCOPY source [target] [/S] [/E] [/V] [/Y | /-Y] [/Q] [/C] [/I] [/F] [/L] [/H] [/T] [/P] [/W]\n\
\n\
  /S  Copy subdirectories that contain files.\n\
  /E  Copy subdirectories, including empty ones.\n\
  /Y  Accept the non-interactive overwrite policy.\n\
  /-Y Prompt before replacing an existing target file.\n\
  /V  Verify each copied file.\n\
  /Q  Suppress per-file output; still print the copied-file summary.\n\
  /C  Continue copying after a per-file error.\n\
  /I  Assume the target is a directory.\n\
  /F  Display full source and target file names.\n\
  /L  List selected files without copying them.\n\
  /H  Include hidden files and directories.\n\
  /T  Copy directory structure only.\n\
  /P  Prompt before each file is copied.\n\
  /W  Wait once before copying begins.\n\
\n\
Source must currently be a directory. XCOPY uses the shared virtual filesystem\n\
and COPY primitive; symlinks are not traversed.\n";

struct Options {
    recursive: bool,
    empty: bool,
    quiet: bool,
    verify: bool,
    continue_on_error: bool,
    list_only: bool,
    hidden: bool,
    tree_only: bool,
    prompt: bool,
    wait: bool,
    confirm_overwrite: bool,
    assume_directory: bool,
}

struct Entry {
    name: String,
    kind: u32,
    hidden: bool,
}

unsafe extern "C" fn collect_text(state: *mut c_void, bytes: *const u8, length: usize) -> i32 {
    let Some(output) = state.cast::<String>().as_mut() else {
        return 1;
    };
    if bytes.is_null() && length != 0 {
        return 1;
    }
    output.push_str(std::str::from_utf8(std::slice::from_raw_parts(bytes, length)).unwrap());
    0
}

unsafe extern "C" fn collect_entry(
    state: *mut c_void,
    bytes: *const u8,
    length: usize,
    kind: u32,
) -> i32 {
    let Some(entries) = state.cast::<Vec<Entry>>().as_mut() else {
        return 1;
    };
    if bytes.is_null() && length != 0 {
        return 1;
    }
    let Ok(name) = std::str::from_utf8(std::slice::from_raw_parts(bytes, length)) else {
        return 1;
    };
    entries.push(Entry {
        name: name.to_owned(),
        kind: kind & !ENTRY_HIDDEN,
        hidden: kind & ENTRY_HIDDEN != 0,
    });
    0
}

unsafe fn enumerate(context: &ModuleContext, path: &str) -> Option<Vec<Entry>> {
    let filesystem = context.filesystem.as_ref()?;
    let enumerate = filesystem.enumerate_directory?;
    let mut entries = Vec::new();
    (enumerate(
        context.state,
        path.as_ptr(),
        path.len(),
        Some(collect_entry),
        (&mut entries as *mut Vec<Entry>).cast(),
    ) == 0)
        .then_some(entries)
}

unsafe fn resolve(context: &ModuleContext, path: &str) -> Option<String> {
    let filesystem = context.filesystem.as_ref()?;
    let resolve = filesystem.resolve_path?;
    let mut resolved = String::new();
    (resolve(
        context.state,
        path.as_ptr(),
        path.len(),
        Some(collect_text),
        (&mut resolved as *mut String).cast(),
    ) == 0)
        .then_some(resolved)
}

unsafe fn create_directory(context: &ModuleContext, path: &str) -> bool {
    context.filesystem.as_ref().is_some_and(|filesystem| {
        filesystem
            .create_directory
            .is_some_and(|create| create(context.state, path.as_ptr(), path.len()) == 0)
    })
}

unsafe fn copy_file(context: &ModuleContext, source: &str, target: &str, verify: bool) -> bool {
    context.filesystem.as_ref().is_some_and(|filesystem| {
        filesystem.copy_file.is_some_and(|copy| {
            copy(
                context.state,
                source.as_ptr(),
                source.len(),
                target.as_ptr(),
                target.len(),
                0,
                i32::from(verify),
            ) == 0
        })
    })
}

unsafe fn confirm_file(context: &ModuleContext, target: &str) -> Option<bool> {
    let confirm = context.confirm?;
    let name = target.rsplit('\\').next().unwrap_or(target);
    let prompt = format!("Copy {name} (Y/N)? ");
    match confirm(context.state, prompt.as_ptr(), prompt.len()) {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    }
}

unsafe fn confirm_overwrite(context: &ModuleContext, target: &str) -> Option<bool> {
    let confirm = context.confirm?;
    let prompt = format!("Overwrite {target} (Y/N)? ");
    match confirm(context.state, prompt.as_ptr(), prompt.len()) {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    }
}

unsafe fn write(context: &ModuleContext, text: &str) -> bool {
    context
        .write_stdout
        .is_some_and(|write| write(context.state, text.as_ptr(), text.len()) == 0)
}

fn child(parent: &str, name: &str) -> String {
    if parent.ends_with('\\') {
        format!("{parent}{name}")
    } else {
        format!("{parent}\\{name}")
    }
}

fn wildcard_matches(pattern: &str, name: &str) -> bool {
    let pattern = pattern.as_bytes();
    let name = name.as_bytes();
    let mut table = vec![vec![false; name.len() + 1]; pattern.len() + 1];
    table[0][0] = true;
    for row in 1..=pattern.len() {
        if pattern[row - 1] == b'*' {
            table[row][0] = table[row - 1][0];
        }
        for column in 1..=name.len() {
            table[row][column] = match pattern[row - 1] {
                b'*' => table[row - 1][column] || table[row][column - 1],
                b'?' => table[row - 1][column - 1],
                literal => {
                    literal.eq_ignore_ascii_case(&name[column - 1]) && table[row - 1][column - 1]
                }
            };
        }
    }
    table[pattern.len()][name.len()]
}

unsafe fn copy_pattern(
    context: &ModuleContext,
    source: &str,
    target: &str,
    options: &Options,
    count: &mut usize,
    failures: &mut usize,
    output: &mut String,
) -> bool {
    let slash = source.rfind(['\\', '/']).unwrap_or(0);
    let (directory, pattern) = if slash == 0 {
        (".", source)
    } else {
        (&source[..slash], &source[slash + 1..])
    };
    let Some(parent) = resolve(context, directory) else {
        return false;
    };
    if !options.list_only && !create_directory(context, target) {
        return false;
    }

    let Some(mut entries) = enumerate(context, &parent) else {
        return false;
    };
    let existing = if options.confirm_overwrite {
        existing_files(context, target)
    } else {
        BTreeSet::new()
    };
    entries.sort_by_key(|entry| entry.name.to_ascii_lowercase());
    for entry in entries {
        if (!options.hidden && entry.hidden)
            || entry.kind != ENTRY_FILE
            || !wildcard_matches(pattern, &entry.name)
        {
            continue;
        }
        let source_file = child(&parent, &entry.name);
        let target_file = child(target, &entry.name);
        if options.tree_only {
            continue;
        }
        if options.prompt && confirm_file(context, &target_file) != Some(true) {
            continue;
        }
        if options.confirm_overwrite
            && existing.contains(&entry.name.to_ascii_lowercase())
            && confirm_overwrite(context, &target_file) != Some(true)
        {
            continue;
        }
        if !options.list_only && !copy_file(context, &source_file, &target_file, options.verify) {
            if options.continue_on_error {
                *failures += 1;
                continue;
            }
            return false;
        }
        if !options.list_only {
            *count += 1;
        }
        if !options.quiet {
            output.push_str(&source_file);
            output.push_str(" -> ");
            output.push_str(&target_file);
            output.push('\n');
        }
    }
    true
}

unsafe fn copy_explicit_file(
    context: &ModuleContext,
    source: &str,
    target: &str,
    options: &Options,
    count: &mut usize,
    failures: &mut usize,
    output: &mut String,
) -> bool {
    let Some(slash) = source.rfind(['\\', '/']) else {
        let parent = resolve(context, ".").expect("current directory resolves");
        return copy_explicit_file_in(
            context, &parent, source, target, options, count, failures, output,
        );
    };
    let Some(parent) = resolve(context, &source[..slash]) else {
        return false;
    };
    copy_explicit_file_in(
        context,
        &parent,
        &source[slash + 1..],
        target,
        options,
        count,
        failures,
        output,
    )
}

unsafe fn copy_explicit_file_in(
    context: &ModuleContext,
    parent: &str,
    name: &str,
    target: &str,
    options: &Options,
    count: &mut usize,
    failures: &mut usize,
    output: &mut String,
) -> bool {
    let Some(entries) = enumerate(context, parent) else {
        return false;
    };
    if !entries
        .iter()
        .any(|entry| entry.kind == ENTRY_FILE && entry.name.eq_ignore_ascii_case(name))
    {
        return false;
    }
    if !options.assume_directory || (!options.list_only && !create_directory(context, target)) {
        return false;
    }
    let source_file = child(parent, name);
    let target_file = child(target, name);
    if options.prompt && confirm_file(context, &target_file) != Some(true) {
        return true;
    }
    if !options.list_only
        && options.confirm_overwrite
        && existing_files(context, target).contains(&name.to_ascii_lowercase())
        && confirm_overwrite(context, &target_file) != Some(true)
    {
        return true;
    }
    if !options.list_only && !copy_file(context, &source_file, &target_file, options.verify) {
        if options.continue_on_error {
            *failures += 1;
            return true;
        }
        return false;
    }
    if !options.list_only {
        *count += 1;
    }
    if !options.quiet {
        output.push_str(&source_file);
        output.push_str(" -> ");
        output.push_str(&target_file);
        output.push('\n');
    }
    true
}

unsafe fn copy_tree(
    context: &ModuleContext,
    source: &str,
    target: &str,
    options: &Options,
    count: &mut usize,
    failures: &mut usize,
    output: &mut String,
) -> bool {
    let Some(mut entries) = enumerate(context, source) else {
        return false;
    };
    if !options.empty && !subtree_has_file(context, source, &entries) {
        return true;
    }
    entries.sort_by_key(|entry| entry.name.to_ascii_lowercase());
    if !options.list_only && !create_directory(context, target) {
        return false;
    }
    let existing = if options.confirm_overwrite {
        existing_files(context, target)
    } else {
        BTreeSet::new()
    };
    for entry in &entries {
        if (!options.hidden && entry.hidden) || entry.kind != ENTRY_FILE {
            continue;
        }
        let source_file = child(source, &entry.name);
        let target_file = child(target, &entry.name);
        if options.tree_only {
            continue;
        }
        if options.prompt && confirm_file(context, &target_file) != Some(true) {
            continue;
        }
        if options.confirm_overwrite
            && existing.contains(&entry.name.to_ascii_lowercase())
            && confirm_overwrite(context, &target_file) != Some(true)
        {
            continue;
        }
        if !options.list_only && !copy_file(context, &source_file, &target_file, options.verify) {
            if options.continue_on_error {
                *failures += 1;
                continue;
            }
            return false;
        }
        if !options.list_only {
            *count += 1;
        }
        if !options.quiet {
            output.push_str(&source_file);
            output.push_str(" -> ");
            output.push_str(&target_file);
            output.push('\n');
        }
    }
    if options.recursive || options.empty {
        for entry in entries {
            if (!options.hidden && entry.hidden) || entry.kind != ENTRY_DIRECTORY {
                continue;
            }
            let source_directory = child(source, &entry.name);
            let target_directory = child(target, &entry.name);
            if options.empty && !options.list_only && !create_directory(context, &target_directory)
            {
                return false;
            }
            if !copy_tree(
                context,
                &source_directory,
                &target_directory,
                options,
                count,
                failures,
                output,
            ) {
                return false;
            }
        }
    }
    true
}

unsafe fn subtree_has_file(context: &ModuleContext, source: &str, entries: &[Entry]) -> bool {
    if entries.iter().any(|entry| entry.kind == ENTRY_FILE) {
        return true;
    }

    entries
        .iter()
        .filter(|entry| entry.kind == ENTRY_DIRECTORY)
        .any(|entry| {
            let path = child(source, &entry.name);
            enumerate(context, &path)
                .is_some_and(|children| subtree_has_file(context, &path, &children))
        })
}

unsafe fn existing_files(context: &ModuleContext, target: &str) -> BTreeSet<String> {
    enumerate(context, target)
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| entry.kind == ENTRY_FILE)
        .map(|entry| entry.name.to_ascii_lowercase())
        .collect()
}

#[export_name = xcopy_execute_symbol!()]
pub unsafe extern "C" fn execute(context: *const ModuleContext) -> i32 {
    let Some(context) = context.as_ref() else {
        return 1;
    };
    if context.interface_version != INTERFACE_VERSION {
        return 1;
    }
    let Some(filesystem) = context.filesystem.as_ref() else {
        return 1;
    };
    if filesystem.interface_version != FILESYSTEM_INTERFACE_VERSION
        || filesystem.enumerate_directory.is_none()
        || filesystem.create_directory.is_none()
        || filesystem.copy_file.is_none()
        || filesystem.resolve_path.is_none()
    {
        return 1;
    }
    let mut options = Options {
        recursive: false,
        empty: false,
        quiet: false,
        verify: false,
        continue_on_error: false,
        list_only: false,
        hidden: false,
        tree_only: false,
        prompt: false,
        wait: false,
        confirm_overwrite: false,
        assume_directory: false,
    };
    let mut positional = Vec::new();
    for index in 0..context.argument_count {
        let pointer = *context.arguments.add(index);
        if pointer.is_null() {
            return 1;
        }
        let argument = CStr::from_ptr(pointer).to_bytes();
        match argument {
            b"/?" => return i32::from(!write(context, std::str::from_utf8_unchecked(HELP))),
            b"/S" | b"/s" => options.recursive = true,
            b"/E" | b"/e" => {
                options.empty = true;
                options.recursive = true;
            }
            b"/Y" | b"/y" => options.confirm_overwrite = false,
            b"/-Y" | b"/-y" => options.confirm_overwrite = true,
            b"/Q" | b"/q" => options.quiet = true,
            b"/V" | b"/v" => options.verify = true,
            b"/C" | b"/c" => options.continue_on_error = true,
            b"/I" | b"/i" => options.assume_directory = true,
            b"/F" | b"/f" => {}
            b"/L" | b"/l" => options.list_only = true,
            b"/H" | b"/h" => options.hidden = true,
            b"/T" | b"/t" => {
                options.tree_only = true;
                options.recursive = true;
            }
            b"/P" | b"/p" => options.prompt = true,
            b"/W" | b"/w" => options.wait = true,
            _ if argument.starts_with(b"/") => return 1,
            _ => {
                if let Ok(text) = std::str::from_utf8(argument) {
                    positional.push(text.to_owned());
                } else {
                    return 1;
                }
            }
        }
    }
    let (source, target) = match positional.as_slice() {
        [source] => (source, "."),
        [source, target] => (source, target.as_str()),
        _ => return 1,
    };
    if options.wait {
        let Some(wait) = context.wait else {
            return 1;
        };
        let prompt = b"Press any key to begin copying file(s) ";
        if wait(context.state, prompt.as_ptr(), prompt.len()) != 0 {
            return 1;
        }
    }
    let has_wildcard = source.contains('*') || source.contains('?');
    let Some(target) = resolve(context, target) else {
        return 1;
    };
    let mut count = 0;
    let mut failures = 0;
    let mut output = String::new();
    let copied = if has_wildcard {
        copy_pattern(
            context,
            source,
            &target,
            &options,
            &mut count,
            &mut failures,
            &mut output,
        )
    } else {
        let source_entry = source
            .rfind(['\\', '/'])
            .map_or(source.as_str(), |index| &source[index + 1..]);
        let parent = source
            .rfind(['\\', '/'])
            .map_or(".", |index| &source[..index]);
        let is_file = resolve(context, parent)
            .and_then(|parent| enumerate(context, &parent))
            .is_some_and(|entries| {
                entries.iter().any(|entry| {
                    entry.kind == ENTRY_FILE && entry.name.eq_ignore_ascii_case(source_entry)
                })
            });
        if is_file {
            copy_explicit_file(
                context,
                source,
                &target,
                &options,
                &mut count,
                &mut failures,
                &mut output,
            )
        } else {
            let Some(source) = resolve(context, source) else {
                return 1;
            };
            copy_tree(
                context,
                &source,
                &target,
                &options,
                &mut count,
                &mut failures,
                &mut output,
            )
        }
    };
    if !copied {
        return 1;
    }
    output.push_str(&format!("        {count} File(s) copied\n"));
    i32::from(!write(context, &output) || failures != 0)
}
