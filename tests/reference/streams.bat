@echo off
rem Source: wine 10.0. Not yet verified on Windows.
rem sort prints file contents, because it exists here and on Windows.
echo 1 written>a.txt
sort <a.txt
echo 2 replaced>a.txt
echo 3 appended>>a.txt
sort <a.txt
(echo 4 group& echo 5 group)>a.txt
sort <a.txt
echo 6 gone>nul
>a.txt echo 7 redirection first
sort <a.txt
echo 8 piped| sort
(echo 10 b& echo 9 a)| sort
rem Lines 11 and 12: cmd.exe runs each part of a pipe in a process of its own.
rem wine does not: it prints [changed], and the exit ends the whole run.
set v=before
set v=changed| sort
echo 11 [%v%]
echo x| sort >nul && echo 13 status of a pipe
rem For line 15 wine prints its message although 2>nul should hide it. It also
rem words the message for an unknown command differently.
(sort <missing.txt) 2>nul || echo 15 a failed redirection fails
(echo 16 to standard error 1>&2) 2>a.txt
sort <a.txt
no-such-command >a.txt 2>&1
sort <a.txt
no-such-command 2>&1 >a.txt
echo 17 after
sort <a.txt
echo 18 quoted>"b c.txt"
sort <"b c.txt"
rem wine stops at line 14, where cmd.exe lets the last part of the pipe decide.
no-such-command 2>nul | sort && echo 14 the last part decides
exit 1 | sort
echo 12 still running
