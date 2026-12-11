@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_004e0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_004e0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00860000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00860000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00900000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00900000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00aa0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00aa0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00ba0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00ba0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00d60000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00d60000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f005_0.cpp"
echo MIRROR_src_f3twins_f005_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f018_0.cpp"
echo MIRROR_src_f3twins_f018_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f025_0.cpp"
echo MIRROR_src_f3twins_f025_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f038_0.cpp"
echo MIRROR_src_f3twins_f038_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_01.cpp"
echo MIRROR_src_f3twins_small_11060551_01_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_19.cpp"
echo MIRROR_src_f3twins_small_11060551_19_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_34.cpp"
echo MIRROR_src_f3twins_small_11060552_34_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060602_00.cpp"
echo MIRROR_src_f3twins_small_11060602_00_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nicollision\nihalfspacebv.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nimain\nifogproperty.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\constraint\chain\hkpconstraintchaininstanceaction.cpp"
echo MIRROR_src_havok_physics_dynamics_constraint_chain_hkpconstraintchaininstanceaction_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\phantom\hkpsimpleshapephantom.cpp"
echo MIRROR_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00b40000_o2.cpp"
echo MIRROR_src_staging_blk_00b40000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00b60000_o2.cpp"
echo MIRROR_src_staging_blk_00b60000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00de0000_o2.cpp"
echo MIRROR_src_staging_blk_00de0000_o2_cpp=%ERRORLEVEL%
if not exist obj mkdir obj
echo COMPILE src_f3staging_f3blk_004e0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_004e0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_004e0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_004e0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00860000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00860000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00860000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00860000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00900000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00900000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00900000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00900000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00aa0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00aa0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00aa0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00aa0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00ba0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00ba0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00ba0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00ba0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00d60000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00d60000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00d60000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00d60000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f005_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f005_0.cpp" /Fo"%JOB%\obj\src_f3twins_f005_0_cpp.obj"
echo EXIT_src_f3twins_f005_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f018_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f018_0.cpp" /Fo"%JOB%\obj\src_f3twins_f018_0_cpp.obj"
echo EXIT_src_f3twins_f018_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f025_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f025_0.cpp" /Fo"%JOB%\obj\src_f3twins_f025_0_cpp.obj"
echo EXIT_src_f3twins_f025_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f038_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f038_0.cpp" /Fo"%JOB%\obj\src_f3twins_f038_0_cpp.obj"
echo EXIT_src_f3twins_f038_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_01_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_01.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_01_cpp.obj"
echo EXIT_src_f3twins_small_11060551_01_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_19_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_19.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_19_cpp.obj"
echo EXIT_src_f3twins_small_11060551_19_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_34_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_34.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_34_cpp.obj"
echo EXIT_src_f3twins_small_11060552_34_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060602_00_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060602_00.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060602_00_cpp.obj"
echo EXIT_src_f3twins_small_11060602_00_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nicollision\nihalfspacebv.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nimain\nifogproperty.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_constraint_chain_hkpconstraintchaininstanceaction_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\constraint\chain\hkpconstraintchaininstanceaction.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_constraint_chain_hkpconstraintchaininstanceaction_cpp.obj"
echo EXIT_src_havok_physics_dynamics_constraint_chain_hkpconstraintchaininstanceaction_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\phantom\hkpsimpleshapephantom.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.obj"
echo EXIT_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00b40000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00b40000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00b40000_o2_cpp.obj"
echo EXIT_src_staging_blk_00b40000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00b60000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00b60000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00b60000_o2_cpp.obj"
echo EXIT_src_staging_blk_00b60000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00de0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00de0000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00de0000_o2_cpp.obj"
echo EXIT_src_staging_blk_00de0000_o2_cpp=%ERRORLEVEL%
exit /b 0
