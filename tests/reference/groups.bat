@echo off
rem Source: wine cmd 10.0; not yet verified on Windows.
@(echo 1 basic)
@ (echo 2 spaced)
@@(echo 3 repeated)
@(echo 4 first&echo 5 second)
@(echo 6 piped|sort)
@(echo 7 redirected)>groups.txt
sort <groups.txt
@(@(echo 8 nested)&echo 9 nested)