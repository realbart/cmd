@echo off
rem Measures how cmd.exe handles file names that contain the replacement
rem characters from the Unicode private use block (U+F0xx) that WSL uses for
rem characters Windows forbids (: * ? < > | " \), and names Win32 refuses
rem (trailing dot or blank, CON, AUX, NUL, COM1).
rem Run from a cmd prompt as: forbidden-names.cmd /nopause
rem Needs forbidden-names.ps1 in the same folder. The screen is cleared at the
rem end and the report is shown for copying; it is also in
rem %TEMP%\bat-forbidden-names-result.txt (non-ASCII characters show as ?).
setlocal
set "ps=%~dp0forbidden-names.ps1"
set "report=%TEMP%\bat-forbidden-names-result.txt"
set "work=%TEMP%\bat-forbidden-names"
call :main < nul > "%report%" 2>&1
cls
type "%report%"
echo.
echo The output is also in %report%
if /i "%~1"=="/nopause" exit /b 0
pause
exit /b 0

:main
ver
echo Run on %DATE% %TIME%
chcp
powershell -NoProfile -ExecutionPolicy Bypass -File "%ps%" "%work%" clean 2>nul
rmdir /s /q "%work%" 2>nul
mkdir "%work%"
cd /d "%work%"

echo.
echo == 1. Files created (code points of every name, as PowerShell sees them)
powershell -NoProfile -ExecutionPolicy Bypass -File "%ps%" "%work%" create

echo.
echo == 2. DIR as cmd shows it
dir
echo error level [%errorlevel%]

echo.
echo == 3. DIR /B written to a file, bytes in hex
dir /b > names.out
powershell -NoProfile -ExecutionPolicy Bypass -File "%ps%" "%work%\names.out" hex
del names.out

echo.
echo == 4. What the wildcard * finds, per file: exists, type, copy, findstr
for %%f in (*) do call :each "%%f"

echo.
echo == 5. DIR with a pattern that contains one of the characters
dir /b p?q.txt
echo error level [%errorlevel%]
dir /b p*.txt
echo error level [%errorlevel%]
dir /b trail.
echo error level [%errorlevel%]
dir /b con
echo error level [%errorlevel%]
dir /b aux.txt
echo error level [%errorlevel%]
dir /b nul
echo error level [%errorlevel%]

echo.
echo == 6. Creating names with characters that are forbidden
echo x> "a:b.txt"
echo error level [%errorlevel%]
echo x> "a*b.txt"
echo error level [%errorlevel%]
echo x> "a?b.txt"
echo error level [%errorlevel%]
echo x> trail.
echo error level [%errorlevel%]
echo x> "trailsp "
echo error level [%errorlevel%]
echo x> con
echo error level [%errorlevel%]
echo x> aux.txt
echo error level [%errorlevel%]
mkdir "a:b"
echo error level [%errorlevel%]
mkdir con
echo error level [%errorlevel%]
mkdir "dir."
echo error level [%errorlevel%]
echo files now:
powershell -NoProfile -ExecutionPolicy Bypass -File "%ps%" "%work%" list

echo.
echo == 7. Deleting: del with wildcards, then what is left
del p*q.txt
echo error level [%errorlevel%]
del trail.
echo error level [%errorlevel%]
del "trailsp "
echo error level [%errorlevel%]
del con
echo error level [%errorlevel%]
del aux.txt
echo error level [%errorlevel%]
del com1.txt
echo error level [%errorlevel%]
del plain.txt
echo error level [%errorlevel%]
powershell -NoProfile -ExecutionPolicy Bypass -File "%ps%" "%work%" list

echo.
echo == Done
cd /d "%TEMP%"
powershell -NoProfile -ExecutionPolicy Bypass -File "%ps%" "%work%" clean
rmdir /s /q "%work%" 2>nul
exit /b 0

:each
echo ---- name shown as [%~1]
if exist "%~1" (echo   exist: yes) else echo   exist: no
if /i "%~1"=="con" (echo   other tests skipped: device name& exit /b 0)
if /i "%~1"=="nul" (echo   other tests skipped: device name& exit /b 0)
type "%~1" < nul
echo   type: error level [%errorlevel%]
copy "%~1" copied.tmp > nul
echo   copy: error level [%errorlevel%]
if exist copied.tmp del copied.tmp
findstr /m content "%~1"
echo   findstr: error level [%errorlevel%]
exit /b 0
