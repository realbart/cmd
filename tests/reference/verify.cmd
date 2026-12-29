@echo off
rem Run on Windows: compares every case in this directory with the real cmd.exe.
setlocal
set "failed=0"
set "checked="
rem Only a directory created by this run may be removed.
set "scratch="
if not defined TEMP (
    echo TEMP is not set.
    exit /b 1
)
if not exist "%TEMP%\." (
    echo TEMP is not a directory.
    exit /b 1
)
for /l %%n in (1,1,100) do if not defined scratch call :make_scratch %%n
if not defined scratch (
    echo Cannot create a scratch directory.
    exit /b 1
)
pushd "%~dp0"
if errorlevel 1 (
    echo Cannot access the reference directory.
    rmdir /s /q "%scratch%"
    exit /b 1
)
for %%f in (*.bat) do call :verify "%%~ff" "%%~dpnf.out"
popd
rmdir /s /q "%scratch%"
if errorlevel 1 set "failed=1"
if not defined checked (
    set "failed=1"
    echo No cases found.
)
if "%failed%"=="0" (echo All cases match.) else echo Some cases differ or are missing.
exit /b %failed%

:make_scratch
mkdir "%TEMP%\bat-reference-%~1" 2>nul
if not errorlevel 1 set "scratch=%TEMP%\bat-reference-%~1"
exit /b 0

:verify
set "checked=yes"
echo == %~nx1
pushd "%scratch%"
if errorlevel 1 (
    echo Cannot access the scratch directory.
    set "failed=1"
    exit /b 1
)
cmd /d /c "%~1" >output.txt 2>&1
fc "%~2" output.txt
if errorlevel 1 set "failed=1"
popd
goto :eof
