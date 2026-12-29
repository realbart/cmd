@echo off
rem Source: wine 10.0. Not yet verified on Windows.
echo 1 [%nope%]
echo 2 [%%]
echo 3 [50%]
echo 4 [%nope:a=b%]
set "v=abcdef"
echo 5 [%v:~1,2%] [%v:~-2%] [%v:~0,-2%] [%v:~,3%]
rem Line 12: wine prints [f]. We expect cmd.exe to print []; check on Windows.
echo 12 [%v:~9%]
echo 6 [%V:CD=x%] [%v:*cd=x%] [%v:b=%]
echo 7 [%v:~x%]
rem There is no line 8: an empty search string crashes wine 10.0.
rem Line 10 is expanded as a command line by the inner cmd.
cmd /c "echo 10 [%%nope%%] [%%%%] [%%nope%%v%%] [%%1]"
echo 11 [50%] [%%] [%%v%%]
call :args a "b c",d
goto :eof
:args
echo 9 [%1][%2][%~2][%3][%*][%9]
