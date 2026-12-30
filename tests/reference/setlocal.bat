@echo off
rem Source: Microsoft SETLOCAL reference (no effect outside batch files); wine
rem 10.0. Not yet verified on Windows. bat cannot start a nested cmd yet, so
rem tests/reference.rs ignores this case until it can.
for /f "delims=" %%a in ('cmd /c "set v=1& setlocal& set v=2& endlocal& set v"') do echo 1 %%a
cmd /c "setlocal& if errorlevel 1 (echo 2 failed) else echo 2 ok"
cmd /c "endlocal& if errorlevel 1 (echo 3 failed) else echo 3 ok"
cmd /c "set v=1& setlocal enabledelayedexpansion& echo 4 [!v!]"
cmd /v:on /c "set v=1& setlocal disabledelayedexpansion& echo 5 [!v!]"
