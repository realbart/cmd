@echo off
rem Source: Microsoft batch parameter documentation; wine 10.0. Not yet
rem verified on Windows. The helper batch files are written by this case.
>args.bat echo @echo off
>>args.bat echo echo [%%0] [%%1] [%%2] [%%3] [%%9]
>>args.bat echo echo [%%~2] [%%*]
call args.bat a "b c",d;e=f
call args.bat
call args.bat    spaced   out
>status.bat echo exit /b %%1
call status.bat 3
echo 1 [%errorlevel%]
>chain.bat echo @echo off
>>chain.bat echo exit /b 4 ^& echo not reached
>>chain.bat echo echo not reached either
call chain.bat
echo 2 [%errorlevel%]
>echoed.bat echo echo 3 shown
>>echoed.bat echo @echo 4 hidden
>>echoed.bat echo @echo off
>>echoed.bat echo echo 5 silent
call echoed.bat
>outer.bat echo @echo off
>>outer.bat echo call inner.bat
>>outer.bat echo echo 6 back in outer
>inner.bat echo @echo off
>>inner.bat echo echo 7 inner
>>inner.bat echo exit /b 2
call outer.bat
echo 8 [%errorlevel%]
>end.bat echo @echo off
>>end.bat echo set marker=set by batch
call end.bat
echo 9 [%marker%]
