@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00400000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00400000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00600000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00600000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00700000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00700000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00720000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00720000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00780000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00780000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00a20000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00a20000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00ac0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00ac0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00be0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00be0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00d00000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00d00000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f002_0.cpp"
echo MIRROR_src_f3twins_f002_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f002_1.cpp"
echo MIRROR_src_f3twins_f002_1_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_30.cpp"
echo MIRROR_src_f3twins_small_11060551_30_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_46.cpp"
echo MIRROR_src_f3twins_small_11060552_46_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nianimation\nibsplinetransforminterpolator.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nianimation\nipathinterpolator.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nimain\nialphaproperty.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\niparticle\nipsysmodifier.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_niparticle_nipsysmodifier_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\constraint\chain\hingelimits\hkphingelimitsdata.cpp"
echo MIRROR_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00a80000_o2.cpp"
echo MIRROR_src_staging_blk_00a80000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00c40000_od.cpp"
echo MIRROR_src_staging_blk_00c40000_od_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00d20000_o2.cpp"
echo MIRROR_src_staging_blk_00d20000_o2_cpp=%ERRORLEVEL%
if not exist obj mkdir obj
echo COMPILE src_f3staging_f3blk_00400000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00400000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00400000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00400000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00600000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00600000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00600000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00600000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00700000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00700000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00700000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00700000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00720000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00720000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00720000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00720000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00780000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00780000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00780000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00780000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00a20000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00a20000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00a20000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00a20000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00ac0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00ac0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00ac0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00ac0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00be0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00be0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00be0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00be0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00d00000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00d00000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00d00000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00d00000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f002_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f002_0.cpp" /Fo"%JOB%\obj\src_f3twins_f002_0_cpp.obj"
echo EXIT_src_f3twins_f002_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f002_1_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f002_1.cpp" /Fo"%JOB%\obj\src_f3twins_f002_1_cpp.obj"
echo EXIT_src_f3twins_f002_1_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_30_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_30.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_30_cpp.obj"
echo EXIT_src_f3twins_small_11060551_30_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_46_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_46.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_46_cpp.obj"
echo EXIT_src_f3twins_small_11060552_46_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nianimation\nibsplinetransforminterpolator.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nianimation\nipathinterpolator.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nimain\nialphaproperty.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_niparticle_nipsysmodifier_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\niparticle\nipsysmodifier.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_niparticle_nipsysmodifier_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_niparticle_nipsysmodifier_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\constraint\chain\hingelimits\hkphingelimitsdata.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.obj"
echo EXIT_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00a80000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00a80000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00a80000_o2_cpp.obj"
echo EXIT_src_staging_blk_00a80000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00c40000_od_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00c40000_od.cpp" /Fo"%JOB%\obj\src_staging_blk_00c40000_od_cpp.obj"
echo EXIT_src_staging_blk_00c40000_od_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00d20000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00d20000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00d20000_o2_cpp.obj"
echo EXIT_src_staging_blk_00d20000_o2_cpp=%ERRORLEVEL%
exit /b 0
