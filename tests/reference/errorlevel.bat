@echo off
echo initial=%ERRORLEVEL%
bat-errorlevel-probe-that-does-not-exist
echo first-digit=%ERRORLEVEL:~0,1%
echo after-missing=%ERRORLEVEL%
echo echo-preserves=%ERRORLEVEL%
set BAT_ERRORLEVEL_PROBE=value
echo set-preserves=%ERRORLEVEL%
echo expanded-before-line=%ERRORLEVEL%&bat-errorlevel-probe-that-does-not-exist&echo still-expanded=%ERRORLEVEL%
echo success-gates-and&&echo and-ran||echo and-wrong
bat-errorlevel-probe-that-does-not-exist&&echo failure-wrong||echo failure-gates-or
echo after-branch=%ERRORLEVEL%
cd .
echo cd-resets=%ERRORLEVEL%