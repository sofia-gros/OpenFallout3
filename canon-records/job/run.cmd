@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"
set TAG=src_f3staging_f3blk_00460000_o2_cpp
echo RUN %TAG%
"drivers\driver2_calib_%TAG%.exe" stubs\stubmap_%TAG%.txt cases_resolved\%TAG%.cases.txt results_canon_%TAG%.txt drivers\driver2_calib_%TAG%.map "obj\%TAG%.obj" 2> err_%TAG%.txt
echo REXIT_%TAG%=%ERRORLEVEL%
