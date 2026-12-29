@echo off
rem Source: wine cmd 10.0; not yet verified on Windows.
echo 1 any case|SoRt
set "PATH=C:\no-such-directory"
sort<nul 2>nul || echo 2 not found
