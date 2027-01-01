@rem Source: Windows 11 10.0.26200.10251, user's q02 measurement; verified on Windows.
@rem The reference runner has not itself been run on Windows here.
@echo off
prompt $G
>q02.bat echo echo hi
>>q02.bat echo @echo hidden
>>q02.bat echo rem remark
>>q02.bat echo echo off
>>q02.bat echo echo quiet
echo on
@call q02.bat
