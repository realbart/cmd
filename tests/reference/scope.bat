@echo off
rem Source: Microsoft SETLOCAL/ENDLOCAL reference; wine 10.0. Not yet verified
rem on Windows. The helper batch files are written by this case.
set v=1
set gone=here
>a.bat echo @echo off
>>a.bat echo setlocal
>>a.bat echo set v=2
>>a.bat echo set new=made
>>a.bat echo set gone=
>>a.bat echo echo 1 [%%v%%] [%%new%%] [%%gone%%]
>>a.bat echo endlocal
>>a.bat echo echo 2 [%%v%%] [%%new%%] [%%gone%%]
call a.bat
echo 3 [%v%] [%new%] [%gone%]
>b.bat echo @echo off
>>b.bat echo setlocal
>>b.bat echo set v=3
>>b.bat echo setlocal
>>b.bat echo set v=4
>>b.bat echo endlocal
>>b.bat echo echo 4 [%%v%%]
>>b.bat echo endlocal
>>b.bat echo echo 5 [%%v%%]
>>b.bat echo endlocal
>>b.bat echo echo 6 [%%v%%]
call b.bat
>c.bat echo @echo off
>>c.bat echo setlocal
>>c.bat echo set v=5
>>c.bat echo exit /b 7
call c.bat
echo 7 [%v%] [%errorlevel%]
>e.bat echo @echo off
>>e.bat echo setlocal enabledelayedexpansion
>>e.bat echo set v=7
>>e.bat echo echo 8 [!v!]
>>e.bat echo endlocal
>>e.bat echo echo 9 [!v!]
call e.bat
>f.bat echo @echo off
>>f.bat echo setlocal
>>f.bat echo set v=8
>>f.bat echo call g.bat
>>f.bat echo echo 10 [%%v%%]
>g.bat echo @echo off
>>g.bat echo setlocal
>>g.bat echo set v=9
call f.bat
echo 11 [%v%]
