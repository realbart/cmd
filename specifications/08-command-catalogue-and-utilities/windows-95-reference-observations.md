# Windows 95 reference observations

## Context and limitations

On 2026-12-28, the user shared the
[PCjs first-retail Windows 95 machine](https://www.pcjs.org/software/pcx86/sys/windows/win95/4.00.950/).
The page describes a compact installation; `VER` reported 4.00.950 in the
user-opened DOS-mode prompt. Individual keyboard events were sent to the
guest, and PCjs's text-mode copy event was used to inspect the visible
screen. This is not a recorded or replayable test harness. Locale, code page,
PATH and installed optional components were not independently pinned.

The observations below describe **help screens or command lookup only**.
They do not prove complete command behavior, internal/external classification,
rejection of unlisted switches, or availability on other Windows 95 editions.
The screen has limited rows: absence from an incomplete screen is not evidence
of absence. `/` options are transcribed as individual facts, not as the
original help text.

## Completed help screens

The command echo and returned prompt were visible for these observations:

| Commands | Observed help-screen facts |
|---|---|
| `COPY` | Lists `/A`, `/B`, `/V`, `/Y`, `/-Y`; discusses `COPYCMD` and joining files. |
| `DEL` | Lists `/P`. |
| `REN`, `CD`, `MD`, `RD` | Help was shown; switch semantics need separate checks. |
| `ATTRIB` | Lists `R`, `A`, `S`, `H` attributes and `/S`. |
| `XCOPY` | Lists `/A`, `/M`, `/D`, `/P`, `/S`, `/E`, `/V`, `/W`. |
| `FIND` | Lists `/V`, `/C`, `/N`, `/I`. |
| `CHOICE` | Lists `/C`, `/N`, `/S`, `/T`; describes case sensitivity and a comma-separated timer argument. |
| `SUBST` | Lists `/D`. |
| `FC` | Lists `/A`, `/B`, `/C`, `/L`, `/LB` with a value, `/N`, `/T`, `/W`, and a numeric option. |
| `SORT` | Lists `/R`; column syntax remains to be checked on the actual reference. |
| `COMMAND` | Lists `/E`, `/L`, `/U`, `/P`, `/MSG`, `/LOW`, `/Y`, `/C`, `/K`. A simple `/C` echo executed and returned. See [COMMAND and CMD](help/command.md). |
| `CHCP`, `CALL`, `FOR`, `IF`, `GOTO`, `SHIFT`, `MORE`, `TYPE`, `VERIFY`, `VOL`, `ECHO`, `BREAK` | Help or a response returned to the prompt; exact grammar and behavioral implications remain to be checked. |

`MOVE /?` and `DIR /?` returned to the prompt, but the beginning of their
screens had already scrolled away; their complete help has not been
captured. `DOSKEY /?` paused between pages and returned after a key press;
its full multi-page output has not been captured. These are not completeness
claims.

`TREE /?` and `REPLACE /?` produced command-not-found responses using the
current session's command lookup. This does **not** show whether the files
exist elsewhere, are optional, or ship with other Windows 95 installations.
Do not treat their absence from this compact setup as removal from the
prioritized DOS 6.22 subset.

`CMD /?` likewise produced a command-not-found response in this session;
it does not establish absence from other installations or directories.

For interpretation and behavior, compare the
[original help drafts](help/README.md), the MS-DOS 6.22 historical research
sources and modern Microsoft documentation. A feature is reference-verified
only after a separate behavior test; option names in help are insufficient.
