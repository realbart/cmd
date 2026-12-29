@echo off
rem Run on Windows: compares every case in this directory with the real cmd.exe.
setlocal
set "failed=0"
set "checked="
pushd "%~dp0"
for %%f in (*.bat) do call :verify "%%f" "%%~nf.out"
popd
if not defined checked set "failed=1" & echo No cases found.
if "%failed%"=="0" (echo All cases match.) else echo Some cases differ or are missing.
exit /b %failed%

:verify
set "checked=yes"
echo == %~1
cmd /d /c "%~1" >"%TEMP%\bat-reference.txt" 2>&1
fc "%~2" "%TEMP%\bat-reference.txt"
if errorlevel 1 set "failed=1"
del "%TEMP%\bat-reference.txt"
goto :eof
