@echo off
rem Source: Microsoft cmd reference (2025-10-22): "/q Turns echo off"; wine 10.0.
rem Not yet verified on Windows. bat cannot start a nested cmd yet, so
rem tests/reference.rs ignores this case until it can.
rem wine words the status of echo differently, so only its last word is shown.
for /f "tokens=3 delims=. " %%a in ('cmd /q /c echo') do if /i "%%a"=="off" echo 1 off
for /f "tokens=3 delims=. " %%a in ('cmd /c echo') do if /i "%%a"=="on" echo 2 on
for /f "tokens=3 delims=. " %%a in ('cmd /q /c "echo on&echo"') do if /i "%%a"=="on" echo 3 on
