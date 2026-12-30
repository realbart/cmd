@echo off
rem Source: Microsoft cmd reference (2025-10-22), /v:on; wine 10.0. Not yet
rem verified on Windows. bat starts delayed expansion with --delayed-expansion,
rem not with setlocal, which it lacks, so tests/reference.rs ignores this case.
setlocal enabledelayedexpansion
set v=abcdef
echo 1 [!v!] [!V!]
echo 2 [!nope!]
echo 3 [50!]
echo 4 [!!]
echo 5 [!v:c=X!] [!v:~1,2!]
set v=old& echo 6 [!v!] [%v%]
set w=%%v%%
echo 7 [!w!]
echo 8 [!v]
echo 9 !v!!v!
echo 10 [!v!x!v!]
(set z=1& echo 11 [!z!])
