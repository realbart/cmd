//! The external TREE.EXE command module.

#[macro_use]
#[path = "../src/module_interface.rs"]
#[allow(dead_code)]
mod module_interface;

use module_interface::{
    ModuleContext, ENTRY_DIRECTORY, FILESYSTEM_INTERFACE_VERSION, INTERFACE_VERSION, TREE_MARKER,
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
        kind,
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
    output: &mut String,
) -> bool {
    let Some(entries) = enumerate(context, path) else {
        return false;
    };
    let directories: Vec<_> = entries
        .iter()
        .filter(|entry| entry.kind == ENTRY_DIRECTORY)
        .collect();
    if tree.files {
        for entry in entries
            .iter()
            .filter(|entry| entry.kind != ENTRY_DIRECTORY && !entry.name.starts_with('.'))
        {
            let marker = if tree.emoji { "📄 " } else { "" };
            output.push_str(prefix);
            output.push_str(if tree.emoji && tree.ascii {
                ":-"
            } else {
                "   "
            });
            output.push_str(marker);
            output.push_str(&entry.name);
            output.push('\n');
        }
    }
    for (index, entry) in directories
        .iter()
        .filter(|entry| !entry.name.starts_with('.'))
        .enumerate()
    {
        let last = index + 1 == directories.len();
        let branch = if tree.emoji && tree.ascii {
            if last {
                "`-"
            } else {
                "+-"
            }
        } else if tree.ascii {
            if last {
                "\\---"
            } else {
                "+---"
            }
        } else if tree.emoji {
            if last {
                "└─"
            } else {
                "├─"
            }
        } else {
            if last {
                "└───"
            } else {
                "├───"
            }
        };
        let child_indent = if tree.emoji {
            if last {
                "  "
            } else {
                "│ "
            }
        } else if tree.ascii {
            if last {
                "    "
            } else {
                "|   "
            }
        } else {
            if last {
                "    "
            } else {
                "│   "
            }
        };
        output.push_str(prefix);
        output.push_str(branch);
        output.push_str(if tree.emoji { " 📁 " } else { "" });
        output.push_str(&entry.name);
        output.push('\n');
        let child = if path.ends_with('\\') {
            format!("{path}{}", entry.name)
        } else {
            format!("{path}\\{}", entry.name)
        };
        let child_prefix = format!("{prefix}{child_indent}");
        if !walk(context, tree, &child, &child_prefix, output) {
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
    if !walk(
        context,
        &tree,
        &root,
        if tree.emoji { " " } else { "" },
        &mut output,
    ) {
        return 1;
    }
    print(context, &output)
}
