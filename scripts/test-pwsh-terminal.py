#!/usr/bin/env python3
"""Run the real pwsh in an emulated terminal, directly and through bat (BUG-2).

Usage: cargo build && python3 scripts/test-pwsh-terminal.py

The script plays the terminal: it answers cursor position queries (ESC[6n)
without a newline. Exit status 0 means pwsh is usable directly and through bat.
"""
import os
import pty
import select
import shutil
import signal
import sys
import tempfile
import termios
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BAT = os.path.join(ROOT, "target", "debug", "bat")
PWSH = ["pwsh", "-NoProfile"]
DEADLINE = 30


def run(name, argv, typed=()):
    with tempfile.TemporaryDirectory() as home:
        env = dict(os.environ, HOME=home, BAT_RUNTIME_DIR=os.path.join(home, "run"),
                   BAT_IDLE_TIMEOUT_SECS="1", TERM="xterm-256color",
                   POWERSHELL_UPDATECHECK="Off", POWERSHELL_TELEMETRY_OPTOUT="1")
        pid, master = pty.fork()
        if pid == 0:
            termios.tcsetwinsize(0, (40, 120))  # PSReadLine crashes on a 0x0 terminal
            os.execvpe(argv[0], argv, env)

        output = bytearray()
        answered = 0
        sent_command = sent_exit = False
        mode = None
        times = {}
        pending = list(typed)  # lines typed into shells before pwsh starts
        exits = len(typed)  # shells to leave after pwsh
        next_line = 1.0
        start = time.monotonic()
        status = None
        while time.monotonic() - start < DEADLINE:
            if select.select([master], [], [], 0.1)[0]:
                try:
                    chunk = os.read(master, 4096)
                except OSError:
                    chunk = b""
                if not chunk:
                    status = os.waitpid(pid, 0)[1]
                    break
                output += chunk
            while output.count(b"\x1b[6n") > answered:
                os.write(master, b"\x1b[1;1R")
                answered += 1
            elapsed = time.monotonic() - start
            if pending and elapsed >= next_line:
                os.write(master, pending.pop(0))
                next_line = elapsed + 1
            if sent_exit and exits and elapsed >= next_line:
                os.write(master, b"exit\r")
                exits -= 1
                next_line = elapsed + 1
            if not sent_command and b"PS " in output:
                times["prompt"] = time.monotonic() - start
                lflag = termios.tcgetattr(master)[3]
                mode = "canonical=%s echo=%s" % (bool(lflag & termios.ICANON), bool(lflag & termios.ECHO))
                time.sleep(1)
                os.write(master, b"Write-Output ('ok'+'123')\r")
                sent_command = True
            if sent_command and not sent_exit and b"ok123" in output:
                times["result"] = time.monotonic() - start
                os.write(master, b"exit\r")
                sent_exit = True
                next_line = time.monotonic() - start + 1
        if status is None:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
        os.close(master)
        time.sleep(1.5)  # let the isolated daemon reach its idle timeout

        ok = sent_exit and status == 0
        print("%-24s %s queries=%d terminal[%s] %s" % (
            name, "PASS" if ok else "FAIL", answered, mode,
            " ".join("%s=%.1fs" % item for item in times.items())))
        if not ok:
            print("  last output: %r" % bytes(output[-300:]))
        return ok


def main():
    if not shutil.which("pwsh"):
        print("SKIP: pwsh is not installed")
        return 0
    if not os.access(BAT, os.X_OK):
        print("Missing %s; run cargo build first" % BAT)
        return 1
    direct = run("pwsh direct", PWSH)
    through_bat = run("bat pwsh", [BAT] + PWSH)
    nested = run("bat > bash > pwsh", [BAT], [b"bash --norc\r", b"pwsh -NoProfile\r"])
    # Diagnostic only: shows whether a raw outer terminal is the missing piece.
    run("stty raw; bat pwsh", ["sh", "-c", 'stty raw -echo; exec "$0" "$@"', BAT] + PWSH)
    return 0 if direct and through_bat and nested else 1


if __name__ == "__main__":
    sys.exit(main())
