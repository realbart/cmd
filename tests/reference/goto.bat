@echo off
rem Source: Microsoft GOTO reference; wine 10.0. Not yet verified on Windows.
rem The helper batch files are written by this case.
>a.bat echo @echo off
>>a.bat echo goto skip
>>a.bat echo echo not reached
>>a.bat echo :skip
>>a.bat echo echo 1 forward
>>a.bat echo goto :later
>>a.bat echo :again
>>a.bat echo echo 2 backward
>>a.bat echo goto :eof
>>a.bat echo :later
>>a.bat echo goto AGAIN
>>a.bat echo echo not reached
call a.bat
>b.bat echo @echo off
>>b.bat echo exit /b 3
>>b.bat echo :eof
call b.bat
echo 3 [%errorlevel%]
>c.bat echo @echo off
>>c.bat echo echo 4 start
>>c.bat echo goto :eof
>>c.bat echo echo not reached
call c.bat
>d.bat echo @echo off
>>d.bat echo goto nowhere
>>d.bat echo echo not reached
call d.bat
echo 5 [%errorlevel%]
>e.bat echo @echo off
>>e.bat echo :: a comment
>>e.bat echo echo 6 comment skipped
>>e.bat echo goto indented
>>e.bat echo echo not reached
>>e.bat echo :unused
>>e.bat echo echo 7 not reached either
>>e.bat echo :indented
>>e.bat echo echo 8 found
call e.bat
>f.bat echo @echo off
>>f.bat echo echo 9 [a]^&^& goto done ^& echo not reached
>>f.bat echo echo not reached
>>f.bat echo :done
>>f.bat echo echo 10 done
call f.bat
>g.bat echo @echo off
>>g.bat echo call h.bat
>>g.bat echo echo 11 back in g
>h.bat echo @echo off
>>h.bat echo goto end
>>h.bat echo :end
>>h.bat echo echo 12 in h
call g.bat
>i.bat echo @echo off
>>i.bat echo goto twice
>>i.bat echo :twice
>>i.bat echo echo 13 first
>>i.bat echo goto :eof
>>i.bat echo :twice
>>i.bat echo echo 14 second
call i.bat
>j.bat echo @echo off
>>j.bat echo goto one two
>>j.bat echo echo not reached
>>j.bat echo :one
>>j.bat echo echo 15 label with extra word
call j.bat
