@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

py -3 ..\tools\mkstubs2.py --units units.tsv --libdirs "%ROOT%\vs2005\VC\lib,%ROOT%\vs2005\SDK\Lib" --decl-root "%ROOT%\f3_decomp" --outdir stubs --watch-base 0x20000000 --emit-undname-list stubs\undname_needed.txt
echo MKSTUBS1=%ERRORLEVEL%
py -3 ..\tools\demangle_synth.py --no-type-backref stubs\undname_needed.txt > stubs\undname_synth.tsv
echo DEMANGLE=%ERRORLEVEL%
py -3 ..\tools\mkstubs2.py --units units.tsv --libdirs "%ROOT%\vs2005\VC\lib,%ROOT%\vs2005\SDK\Lib" --decl-root "%ROOT%\f3_decomp" --outdir stubs --watch-base 0x20000000 --undname-file stubs\undname_synth.tsv
echo MKSTUBS2=%ERRORLEVEL%
py -3 ..\tools\mkstubs2.py --units units.tsv --libdirs "%ROOT%\vs2005\VC\lib,%ROOT%\vs2005\SDK\Lib" --decl-root "%ROOT%\f3_decomp" --outdir stubs_m --undname-file stubs\undname_synth.tsv
echo MKSTUBS2M=%ERRORLEVEL%
py -3 ..\tools\resolve_sets_tl.py .
echo RESOLVE=%ERRORLEVEL%
exit /b 0
