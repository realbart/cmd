//! The external TREE.EXE command module.

#[macro_use]
#[path = "../src/module_interface.rs"]
#[allow(dead_code)]
mod module_interface;

use module_interface::{
    ModuleContext, ENTRY_DIRECTORY, ENTRY_DIRECTORY_SYMLINK, ENTRY_HIDDEN,
    FILESYSTEM_INTERFACE_VERSION, INTERFACE_VERSION, TREE_MARKER,
};
use std::ffi::{c_void, CStr};

#[export_name = tree_marker_symbol!()]
pub static MODULE_MARKER: [u8; TREE_MARKER.len()] = TREE_MARKER;

const HELP: &[u8] = b"TREE [drive:][path] [/A] [/F] [/E]\n\
\n\
  /A  Use ASCII branch characters.\n\
  /F  Include regular files.\n\
  /E  Prefix roots, directories and files with emoji.\n\
\n\
Directories are sorted by name. Symlink directories are listed but not traversed.\n";

struct Tree {
    ascii: bool,
    files: bool,
    emoji: bool,
}

struct Entry {
    name: String,
    kind: u32,
    hidden: bool,
}

struct Style {
    branch_last: &'static str,
    branch_middle: &'static str,
    child_last: &'static str,
    child_middle: &'static str,
    pipe: &'static str,
    file_last: &'static str,
    file_middle: &'static str,
    folder_prefix: &'static str,
    file_prefix: &'static str,
}

fn style(tree: &Tree) -> Style {
    match (tree.emoji, tree.ascii) {
        (false, false) => Style {
            branch_last: "└───",
            branch_middle: "├───",
            child_last: "    ",
            child_middle: "│   ",
            pipe: "│",
            file_last: "    ",
            file_middle: "│   ",
            folder_prefix: "",
            file_prefix: "",
        },
        (false, true) => Style {
            branch_last: "\\---",
            branch_middle: "+---",
            child_last: "    ",
            child_middle: "|   ",
            pipe: "|",
            file_last: "    ",
            file_middle: "|   ",
            folder_prefix: "",
            file_prefix: "",
        },
        (true, false) => Style {
            branch_last: "└─",
            branch_middle: "├─",
            child_last: "  ",
            child_middle: "│ ",
            pipe: "│",
            file_last: "  ",
            file_middle: "│ ",
            folder_prefix: "📁 ",
            file_prefix: "📄 ",
        },
        (true, true) => Style {
            branch_last: "`-",
            branch_middle: "+-",
            child_last: "  ",
            child_middle: ": ",
            pipe: ":",
            file_last: "  ",
            file_middle: ": ",
            folder_prefix: "📁 ",
            file_prefix: "📄 ",
        },
    }
}

unsafe extern "C" fn collect_path(state: *mut c_void, bytes: *const u8, length: usize) -> i32 {
    let Some(output) = state.cast::<String>().as_mut() else {
        return 1;
    };
    if bytes.is_null() && length != 0 {
        return 1;
    }
    let bytes = if length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(bytes, length)
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return 1;
    };
    output.push_str(text);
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
    let bytes = if length == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(bytes, length)
    };
    let Ok(name) = std::str::from_utf8(bytes) else {
        return 1;
    };
    entries.push(Entry {
        name: name.to_owned(),
        kind: kind & !ENTRY_HIDDEN,
        hidden: kind & ENTRY_HIDDEN != 0,
    });
    0
}

unsafe fn resolve(context: &ModuleContext, path: &str) -> Option<String> {
    let filesystem = context.filesystem.as_ref()?;
    let resolve = filesystem.resolve_path?;
    let mut output = String::new();
    (resolve(
        context.state,
        path.as_ptr(),
        path.len(),
        Some(collect_path),
        (&mut output as *mut String).cast(),
    ) == 0)
        .then_some(output)
}

unsafe fn print(context: &ModuleContext, text: &str) -> i32 {
    match context.write_stdout {
        Some(write) => write(context.state, text.as_ptr(), text.len()),
        None => 1,
    }
}

unsafe fn enumerate(context: &ModuleContext, path: &str) -> Option<Vec<Entry>> {
    let filesystem = context.filesystem.as_ref()?;
    let enumerate = filesystem.enumerate_directory?;
    let mut entries: Vec<Entry> = Vec::new();
    if enumerate(
        context.state,
        path.as_ptr(),
        path.len(),
        Some(collect_entry),
        (&mut entries as *mut Vec<Entry>).cast(),
    ) != 0
    {
        return None;
    }
    entries.sort_by_key(|entry| entry.name.to_ascii_lowercase());
    Some(entries)
}

unsafe fn walk(
    context: &ModuleContext,
    tree: &Tree,
    path: &str,
    prefix: &str,
    initial_prefix_length: usize,
    output: &mut String,
) -> bool {
    let Some(entries) = enumerate(context, path) else {
        return false;
    };
    let directories: Vec<_> = entries
        .iter()
        .filter(|entry| {
            matches!(entry.kind, ENTRY_DIRECTORY | ENTRY_DIRECTORY_SYMLINK) && !entry.hidden
        })
        .collect();
    let style = style(tree);
    if tree.files {
        let files: Vec<_> = entries
            .iter()
            .filter(|entry| entry.kind != ENTRY_DIRECTORY && !entry.hidden)
            .collect();
        for entry in &files {
            let file_indent = if directories.is_empty() {
                style.file_last
            } else {
                style.file_middle
            };
            output.push_str(prefix);
            output.push_str(file_indent);
            output.push_str(style.file_prefix);
            output.push_str(&entry.name);
            output.push('\n');
        }
        if !files.is_empty() {
            output.push_str(prefix);
            if !directories.is_empty() {
                output.push_str(style.pipe);
            }
            output.push('\n');
        }
    }
    for (index, entry) in directories.iter().enumerate() {
        let last = index + 1 == directories.len();
        let branch = if last {
            style.branch_last
        } else {
            style.branch_middle
        };
        let child_indent = if last {
            style.child_last
        } else {
            style.child_middle
        };
        output.push_str(prefix);
        output.push_str(branch);
        output.push_str(style.folder_prefix);
        output.push_str(&entry.name);
        output.push('\n');
        let child = if path.ends_with('\\') {
            format!("{path}{}", entry.name)
        } else {
            format!("{path}\\{}", entry.name)
        };
        let child_prefix = format!("{prefix}{child_indent}");
        if entry.kind == ENTRY_DIRECTORY_SYMLINK {
            continue;
        }
        if !walk(
            context,
            tree,
            &child,
            &child_prefix,
            initial_prefix_length,
            output,
        ) {
            return false;
        }
    }
    true
}

#[export_name = tree_execute_symbol!()]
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
        || filesystem.resolve_path.is_none()
    {
        return 1;
    }
    let mut tree = Tree {
        ascii: false,
        files: false,
        emoji: false,
    };
    let mut path = ".".to_owned();
    for index in 0..context.argument_count {
        let argument = *context.arguments.add(index);
        if argument.is_null() {
            return 1;
        }
        let argument = CStr::from_ptr(argument).to_bytes();
        if argument.eq_ignore_ascii_case(b"/?") {
            return print(context, std::str::from_utf8_unchecked(HELP));
        }
        if argument.eq_ignore_ascii_case(b"/A") {
            tree.ascii = true;
        } else if argument.eq_ignore_ascii_case(b"/F") {
            tree.files = true;
        } else if argument.eq_ignore_ascii_case(b"/E") {
            tree.emoji = true;
        } else if argument.starts_with(b"/") {
            return 1;
        } else {
            path = std::str::from_utf8_unchecked(argument).to_owned();
        }
    }
    let Some(root) = resolve(context, &path) else {
        return 1;
    };
    let mut output = String::new();
    if tree.emoji {
        output.push_str("🖥️ ");
    }
    output.push_str(&root);
    output.push('\n');
    let initial_prefix = if tree.emoji { " " } else { "" };
    if !walk(
        context,
        &tree,
        &root,
        initial_prefix,
        initial_prefix.len(),
        &mut output,
    ) {
        return 1;
    }
    print(context, &output)
}
