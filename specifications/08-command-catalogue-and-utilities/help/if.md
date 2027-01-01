# IF

**Priority:** DOS 6.22 subset; default target: modern Windows. **Status:**
Partially implemented. The Windows 95 help screen has been observed; the
remaining behavior is not yet independently verified.

Conditionally execute a command. DOS-era forms test file existence, string
equality or the current error level; `NOT` reverses a test.

```text
IF [NOT] EXIST name command
IF [NOT] text1==text2 command
IF [NOT] ERRORLEVEL number command
```

The modern reference defines `ERRORLEVEL n` as at least `n`, rather than
exactly `n`. Verify this and string case, quoting, missing operands and
parsing against modern Windows; use Windows 95 to establish historical
availability and differences. Modern `ELSE`, `DEFINED`, comparison
operators and `/I` must not be assumed to have existed in DOS.

Sources: [DOS-era IF](https://www.easydos.com/if.html),
[modern IF](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/if),
[Windows 95 observations](../windows-95-reference-observations.md).

Implementation currently covers `left==right` with a required parenthesised
command block, optional parenthesised `ELSE`, multiline blocks, the `/I`
modifier, `NOT` inversion, `ERRORLEVEL n` with the modern `status >= n` rule
and `EXIST` for an ordinary quoted or unquoted path through virtual-drive
lookup. `DEFINED name` uses the session's case-insensitive variable lookup,
including dynamic and imported empty values. `LSS`, `LEQ`, `EQU`, `NEQ`, `GTR` and `GEQ` compare
unquoted decimal or hexadecimal operands numerically when both parse, and
otherwise compare their byte strings. `CMDEXTVERSION n` compares its threshold
with the interpreter's fixed command-extension version 2. Wildcards, device
rules and extension toggling remain unsupported.

Runtime `IF /?` uses command-owned text in `interpreter/if.rs`; `HELP IF` and
`HELP.EXE IF` produce the same bytes. The text explains every accepted
condition and parameter (`NOT`, `EXIST`, `ERRORLEVEL`, `DEFINED`,
`CMDEXTVERSION`, `/I`, comparison operators, parenthesised bodies and `ELSE`)
and labels unsupported syntax.

## Still open

- Operator ownership for malformed and nested unparenthesised bodies beyond the
  initial supported plain command form.
- Exact malformed-syntax and `IF /?` stream/error-level behavior.
- `EXIST` accepts one `*`/`?` filename pattern and is true when any visible
  entry matches. Device/path rules beyond mapped paths remain open.
- Values outside i128 are not numeric operands and therefore use byte-string
  comparison; no 32-bit wrap is invented.
- Extension enable/disable integration; the current extension version is fixed.
- Reference-backed tests for every implemented condition and profile difference.

**Acceptance:** Bounded batch tests cover each condition, `NOT`, true and
false branches, error-level thresholds, missing files and malformed syntax.

## Observed on Windows 11 (10.0.26200.10251)

Recorded with `tests/windows/open-questions-2.cmd` (group 3); each line was run
as `cmd /d /c "..."`. Output is shown between brackets.

- `==` compares strings and is case sensitive: `if "a"=="A"` is false;
  `if /i "a"=="A"` is true. `if "" == ""` is true.
- Comparison operators `equ lss` and so on compare numerically when both sides
  are numbers (`2 lss 10` true, `10 lss 9` false, `0x10 equ 16` true), and as
  strings otherwise (`a lss b` true). **Quoted numbers compare as strings**:
  `"2" lss "10"` is false.
- `exist d`, `not exist`, `defined PATH`, `defined nopevar`, `cmdextversion 2`
  work as expected. `if errorlevel 3` is true when the level is 3 or more, and
  `if errorlevel 4` is false after a level of 3.
- `if 1==1 echo a else echo b` is not an else: it prints `a else echo b `.
  `if 1==1 (echo a) else (echo b)` prints `a`, and with `1==2` prints `b`.
- `if %nopevar%==x echo y` (empty expansion) prints nothing and is not an
  error at the command line.
- `if 1==1 echo a& echo b` prints `a` and `b `, and `if 1==2 echo a& echo b`
  prints nothing: the `& echo b` belongs to the IF body and is skipped when
  the condition is false.
- Errors, all with error level 1: `if` and `if 1==1` print `The syntax of the
  command is incorrect.`; `if ==1 echo x` prints `echo was unexpected at this
  time.`.
- Nesting works: `if 1==1 if 2==2 echo nested`; `if not 1==2 echo not`.
