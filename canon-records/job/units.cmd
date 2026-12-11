@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" src\f3staging\f3blk_00460000_o2.cpp
echo MIRROR=%ERRORLEVEL%
if not exist obj mkdir obj
echo COMPILE src_f3staging_f3blk_00460000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00460000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00460000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00460000_o2_cpp=%ERRORLEVEL%
