@echo off
rem Source: wine cmd 10.0. Not yet verified on Windows.
rem Directory names are found without regard to case and keep their own case.
mkdir CaseDir
cd cASEdIR
echo 1 [%CD:~-7%]
cd ..
echo 2 first>casedir\File.txt
echo 3 second>CASEDIR\file.TXT
sort<CaseDir\FILE.txt
cd CASEDIR\..\casedir
echo 4 [%CD:~-7%]
