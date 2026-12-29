#!/usr/bin/env python3
"""Check the Windows reference runner inside an isolated Wine prefix."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor


ROOT = Path(__file__).resolve().parent.parent
RUNNER = ROOT / "tests" / "reference" / "verify.cmd"
TIMEOUT = 150


def windows_path(path):
    return "Z:" + str(path).replace("/", "\\")


def run_runner(wine, fixture, env):
    return subprocess.run(
        [wine, "cmd", "/d", "/c", "run-test.cmd"],
        cwd=fixture,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=TIMEOUT,
        check=False,
    )


def write_wrapper(fixture, temp):
    (fixture / "run-test.cmd").write_bytes(
        (f'@echo off\r\nset "TEMP={windows_path(temp)}"\r\n'
         f'set "TMP={windows_path(temp)}"\r\n'
         'call verify.cmd\r\nexit /b %errorlevel%\r\n').encode()
    )


def check(wine, root):
    fixture = root / "reference cases"
    temp = root / "windows temp"
    fixture.mkdir()
    temp.mkdir()
    shutil.copyfile(RUNNER, fixture / "verify.cmd")
    write_wrapper(fixture, temp)
    (fixture / "example.bat").write_bytes(b"@echo off\r\necho example\r\n")
    (fixture / "example.out").write_bytes(b"example\r\n")

    for name in ("bat-reference", "bat-reference-1"):
        directory = temp / name
        directory.mkdir()
        (directory / "output.txt").write_bytes(b"do not touch")
        (directory / "sentinel").write_bytes(b"keep")

    env = dict(os.environ, WINEPREFIX=str(root / "prefix"), WINEDEBUG="-all",
               DISPLAY="", WAYLAND_DISPLAY="", TEMP=windows_path(temp), TMP=windows_path(temp))
    server = shutil.which("wineserver") or "/usr/lib/x86_64-linux-gnu/wine/wineserver"
    try:
        result = run_runner(wine, fixture, env)
        for name in ("bat-reference", "bat-reference-1"):
            directory = temp / name
            assert (directory / "sentinel").is_file(), f"{name} was removed"
            assert (directory / "output.txt").read_bytes() == b"do not touch", name
        assert result.returncode == 0, result.stdout.decode(errors="replace")
        assert sorted(path.name for path in temp.iterdir()) == [
            "bat-reference", "bat-reference-1"
        ], "runner left its scratch directory behind"

        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(lambda _: run_runner(wine, fixture, env), range(2)))
        for result in results:
            assert result.returncode == 0, result.stdout.decode(errors="replace")
        assert sorted(path.name for path in temp.iterdir()) == [
            "bat-reference", "bat-reference-1"
        ], "concurrent runners left a scratch directory behind"

        (fixture / "example.out").write_bytes(b"wrong\r\n")
        (fixture / "z-after.bat").write_bytes(b"@echo off\r\necho after\r\n")
        (fixture / "z-after.out").write_bytes(b"after\r\n")
        result = run_runner(wine, fixture, env)
        assert result.returncode != 0, "a mismatching reference was accepted"
        assert b"z-after.bat" in result.stdout.lower(), "a failure stopped later cases"
        assert (temp / "bat-reference-1" / "sentinel").is_file()

        for number in range(2, 101):
            (temp / f"bat-reference-{number}").mkdir()
        result = run_runner(wine, fixture, env)
        assert result.returncode != 0, "exhausted scratch directory names were accepted"
        assert len(list(temp.iterdir())) == 101, "an existing directory was removed"
        assert (temp / "bat-reference-1" / "sentinel").is_file()

        missing = root / "missing temp"
        write_wrapper(fixture, missing)
        result = run_runner(wine, fixture, env)
        assert result.returncode != 0, "a missing TEMP was accepted"
        assert not missing.exists(), "a missing TEMP was created"
    finally:
        # A server that has already stopped has nothing left to clean up.
        subprocess.run([server, "-k"], env=env, timeout=TIMEOUT, check=False)
        subprocess.run([server, "-w"], env=env, timeout=TIMEOUT, check=True)


def main():
    wine = shutil.which("wine")
    if wine is None:
        print("SKIP: wine is not installed")
        return
    with tempfile.TemporaryDirectory(prefix="bat-reference-test-") as directory:
        check(wine, Path(directory))
    print("PASS isolated Windows reference runner")


if __name__ == "__main__":
    main()
