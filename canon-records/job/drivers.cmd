@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"
set SDK=kernel32.lib user32.lib gdi32.lib advapi32.lib shell32.lib ole32.lib uuid.lib winmm.lib ws2_32.lib
set TAG=src_f3staging_f3blk_00460000_o2_cpp
echo BUILDDRV %TAG%
cl /nologo /c /MT /O2 /EHsc "drivers\driver2_calib_%TAG%.cpp" /Fo"drivers\driver2_calib_%TAG%.obj"
echo CEXIT_%TAG%=%ERRORLEVEL%
if exist "drivers\driver2_calib_%TAG%.exe" del "drivers\driver2_calib_%TAG%.exe"
if not exist "drivers\driver2_calib_%TAG%.exe" link /nologo /ENTRY:harness_entry /MAP:"drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.map" /OUT:"drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.exe" "drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.obj" "obj\src_f3staging_f3blk_00460000_o2_cpp.obj" "stubs\stubs_src_f3staging_f3blk_00460000_o2_cpp.obj" %SDK% >nul 2>&1
if not exist "drivers\driver2_calib_%TAG%.exe" link /nologo /ENTRY:harness_entry /MAP:"drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.map" /OUT:"drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.exe" "drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.obj" "obj\src_f3staging_f3blk_00460000_o2_cpp.obj" "stubs\stubs_src_f3staging_f3blk_00460000_o2_cpp.obj" %SDK% libcpmt.lib >nul 2>&1
if not exist "drivers\driver2_calib_%TAG%.exe" link /nologo /ENTRY:harness_entry /MAP:"drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.map" /OUT:"drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.exe" "drivers\driver2_calib_src_f3staging_f3blk_00460000_o2_cpp.obj" "obj\src_f3staging_f3blk_00460000_o2_cpp.obj" "stubs\stubs_src_f3staging_f3blk_00460000_o2_cpp.obj" %SDK% libcpmt.lib libcmt.lib >nul 2>&1
if not exist "drivers\driver2_calib_%TAG%.exe" link /nologo /FORCE:MULTIPLE /ENTRY:harness_entry /MAP:"drivers\driver2_calib_%TAG%.map" /OUT:"drivers\driver2_calib_%TAG%.exe" "drivers\driver2_calib_%TAG%.obj" "obj\%TAG%.obj" "stubs\stubs_%TAG%.obj" %SDK% libcpmt.lib libcmt.lib
echo LEXIT_%TAG%=%ERRORLEVEL%
