# Parser and expansion

**Result:** Specify and implement parsing, quoting, escaping, separators,
groups, variables and expansion timing by compatibility profile. Include
`%VAR%`, batch `%0` through `%9`, `%*`, `%%` and FOR variables; modern
extensions such as `!VAR!` and `%~` modifiers must be identified separately.
Retain sufficient raw syntax to reproduce argument and echo behavior.
Parsed commands retain their input syntax before caret removal, excluding
redirections and carriage returns. Execution still uses the existing
caret-processed text; the retained syntax is not yet used for native argument
translation.
At a command start, one or more `@` prefixes followed by optional blanks and `(`
introduce a group, just as `(` does without the prefixes. The prefixes are not
part of the parsed group; `@` elsewhere remains command text.

**Acceptance:** Documentation-based tests cover quoted metacharacters,
empty and undefined variables, expansion inside blocks, delayed expansion,
nested FOR and malformed input. Differential reference-system testing is
deferred. Do not assume the old plan's uniform pre-parse expansion rule is
correct for every context.

## Observed on Windows 11 (10.0.26200.10251)

Run with `tests/windows/open-questions.cmd` on a real cmd.exe, inside a batch
file with delayed expansion enabled and `v` set to `val`:

```
@echo off
setlocal enabledelayedexpansion
set v=val
set name=q07out
echo 1 [^!v^!]
echo 2 [^^!v^^!]
echo 3 ["!v!"]
echo 4 [!v:x]
echo 5 [!v:~1]
echo data^>!name!.txt
```

Output:

```
1 [val]
2 [!v!]
3 ["val"]
4 [v:x]
5 [v:~1]
```

and the file `q07out.txt` exists, so `!name!` is expanded in a redirection
target. A caret in front of `!` is removed before delayed expansion sees it, so
`^!v^!` is still expanded and `^^!v^^!` is not. An incomplete `!v:x` loses its
`!`.

### Round 2 additions (`tests/windows/open-questions-2.cmd`)

Details in [11-windows-11-observations-round-2.md](11-windows-11-observations-round-2.md).

- At the command line a caret escapes the next character: `echo a^&b` prints
  `a&b `, `a^^b` prints `a^b `, `a^<b^>c` prints `a<b>c `, `a ^| b` prints
  `a | b `. Inside quotes the caret stays (`"a^&b"`). `echo 100%` prints
  `100% ` outside a batch file, and `%nope%` stays as typed.
- `&&` and `||`: `exit 0 || echo X && echo Y` prints nothing,
  `exit 1 && echo X || echo Y` prints `Y`, `exit 1 || echo 2 || echo 3 &&
  echo 4` prints only `2`.
- `echo text& echo b` writes `text` without trailing blank; the text of the
  last command keeps its trailing blank (`b `).
- `if cond cmd & cmd2`: the whole rest of the line is the body of the `if`.
- `for` bodies also include the `&` part.
- `set a=  b  ` keeps the blanks in the value; `set a==b`
  stores `=b`; `set "a=b"c` ignores the text after the closing quote; `set =x`
  is a syntax error; names may start with a digit or contain blanks.
- `set /a` evaluates `+ - * / % << >> ( ) , +=` with hexadecimal input
  (`0xff` is 255); its result is printed without a line break; unknown
  names count as 0; `5.5` and `1 2` give `Missing operator.`.
