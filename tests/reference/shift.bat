@echo off
rem Source: Microsoft SHIFT reference; wine 10.0. Not yet verified on Windows.
rem The helper batch files are written by this case.
>a.bat echo @echo off
>>a.bat echo echo 1 [%%0] [%%1] [%%2] [%%*]
>>a.bat echo shift
>>a.bat echo echo 2 [%%0] [%%1] [%%2] [%%*]
>>a.bat echo shift
>>a.bat echo echo 3 [%%0] [%%1] [%%2] [%%*]
call a.bat p q r
>b.bat echo @echo off
>>b.bat echo shift /1
>>b.bat echo echo 4 [%%0] [%%1] [%%2] [%%*]
>>b.bat echo shift /2
>>b.bat echo echo 5 [%%0] [%%1] [%%2] [%%3]
call b.bat p q r s t
>c.bat echo @echo off
>>c.bat echo shift
>>c.bat echo shift
>>c.bat echo shift
>>c.bat echo shift
>>c.bat echo echo 6 [%%0] [%%1] [%%2] [%%errorlevel%%]
call c.bat p
>d.bat echo @echo off
>>d.bat echo shift /0
>>d.bat echo echo 7 [%%0] [%%1] [%%2]
call d.bat p q
>e.bat echo @echo off
>>e.bat echo call f.bat x y
>>e.bat echo echo 8 [%%1] [%%2]
>f.bat echo @echo off
>>f.bat echo shift
call e.bat 1 2
shift
echo 9 [%errorlevel%]
