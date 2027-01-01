# TREE

**Priority:** External DOS 6.22 file utility; default target: modern Windows.
**Status:** External module implemented for `/A`, `/F` and `/E`; remaining
compatibility research is listed below.

Display the directory structure below a path as a tree.

```text
TREE [drive:][path] [/A] [/F] [/E]
```

## Standard modes

- `/A` uses ASCII branch characters instead of the normal box-drawing
  characters.
- `/F` includes regular file names as well as directory names.
- Without `/F`, only directories are displayed.
- Without `/A`, normal output uses Unicode box-drawing characters when the
  output encoding supports them.

## Product emoji mode

The product additionally supports a requested non-Windows extension, `/E`.
This mode is based on the earlier implementation in
`/home/bart/RiderProjects/bat/Tree/Program.cs` and must remain independent of
Windows compatibility mode.

- `/E` prefixes the root with `🖥️ `, directories with `📁 ` and files with
  `📄 `.
- Emoji mode emits UTF-8, including when the inherited console encoding is not
  UTF-8.
- `/E /F` displays files with the file icon; `/E` without `/F` displays only
  directories.
- Emoji mode shortens the branch ornaments used by that earlier implementation:
  - normal Unicode: `└─` and `├─`, with `│ ` indentation;
  - combined with `/A`: `` `- `` and `+-`, with `: ` indentation.
- The exact C# layout is retained: files are emitted before directories, file
  rows continue the `│`/`:` branch column, an icon immediately follows a
  directory branch (`├─📁`, `└─📁`), and a C#-style separator line follows a
  non-empty file group.
- File indentation follows the C# reference exactly. `fileIndentMiddle` is
  used at root level, when the directory has child directories, or when the
  current prefix is not a last-child prefix. `fileIndentLast` is used only
  for a last-child directory with no child-directory continuation. This can
  intentionally produce multiple ancestry columns such as `│ │ 📄`; each
  column represents a real ancestor or following child-directory branch.
- The root and descendant names retain their original virtual-path/display
  spelling.
- Directories are sorted case-insensitively. Reparse/symlink directories are
  listed but are not traversed.
- A symlink to a directory is reported as a directory entry and never traversed;
  a dangling or file symlink is classified as a symlink/file entry.
- `/A /E` uses ASCII branch lines plus emoji labels; it is not “emoji off”.

## Path and output behavior

- An omitted path starts at the current drive and directory.
- The root display is printed first, followed by one indented line per entry.
- Output is line oriented and works with redirection, including when no
  terminal is attached.
- A missing or inaccessible path reports an error and sets a failure status.

## Still open

- Historical DOS/Windows 95 availability and exact standard option behavior.
- The exact modern Windows `TREE /A` and `/F` layout and all error text.
- Cycle/reparse behavior and case-collision diagnostics across platforms.
- Encoding fallback and redirected Unicode behavior on Windows.
- `/D` from the earlier C# command registration: the code did not implement
  distinct `/D` behavior, so `/D` is not accepted as product behavior until
  its semantics are specified and tested.

**Acceptance:** Tests cover normal box-drawing, `/A`, `/F`, `/E` and `/A /E`
output, quoted/drive-relative paths, directory symlink placement,
emoji UTF-8 bytes, deterministic
case-insensitive ordering, file/icon inclusion, hidden-entry policy,
symlink-directory non-recursion, redirection, missing paths and unchanged
standard output when `/E` is absent.
P