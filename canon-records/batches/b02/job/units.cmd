@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00440000_o2_2.cpp"
echo MIRROR_src_f3staging_f3blk_00440000_o2_2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00440000_o2_5.cpp"
echo MIRROR_src_f3staging_f3blk_00440000_o2_5_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00500000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00500000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00620000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00620000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00740000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00740000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00820000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00820000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00d20000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00d20000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f001_0.cpp"
echo MIRROR_src_f3twins_f001_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f004_0.cpp"
echo MIRROR_src_f3twins_f004_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_18.cpp"
echo MIRROR_src_f3twins_small_11060551_18_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_31.cpp"
echo MIRROR_src_f3twins_small_11060551_31_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_39.cpp"
echo MIRROR_src_f3twins_small_11060552_39_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nianimation\niboolinterpolator.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nicollision\niunionbv.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nicollision_niunionbv_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\niparticle\nipsysemitterctlrdata.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_niparticle_nipsysemitterctlrdata_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\collide\shape\hkpshapecontainer.cpp"
echo MIRROR_src_havok_physics_collide_shape_hkpshapecontainer_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\constraint\bilateral\pointtopath\hkppointtopathconstraintdata.cpp"
echo MIRROR_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00aa0000_o2.cpp"
echo MIRROR_src_staging_blk_00aa0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00c00000_o2.cpp"
echo MIRROR_src_staging_blk_00c00000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00cc0000_o2.cpp"
echo MIRROR_src_staging_blk_00cc0000_o2_cpp=%ERRORLEVEL%
if not exist obj mkdir obj
echo COMPILE src_f3staging_f3blk_00440000_o2_2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00440000_o2_2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00440000_o2_2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00440000_o2_2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00440000_o2_5_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00440000_o2_5.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00440000_o2_5_cpp.obj"
echo EXIT_src_f3staging_f3blk_00440000_o2_5_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00500000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00500000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00500000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00500000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00620000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00620000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00620000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00620000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00740000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00740000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00740000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00740000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00820000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00820000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00820000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00820000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00d20000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00d20000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00d20000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00d20000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f001_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f001_0.cpp" /Fo"%JOB%\obj\src_f3twins_f001_0_cpp.obj"
echo EXIT_src_f3twins_f001_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f004_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f004_0.cpp" /Fo"%JOB%\obj\src_f3twins_f004_0_cpp.obj"
echo EXIT_src_f3twins_f004_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_18_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_18.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_18_cpp.obj"
echo EXIT_src_f3twins_small_11060551_18_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_31_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_31.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_31_cpp.obj"
echo EXIT_src_f3twins_small_11060551_31_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_39_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_39.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_39_cpp.obj"
echo EXIT_src_f3twins_small_11060552_39_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nianimation\niboolinterpolator.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nicollision_niunionbv_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nicollision\niunionbv.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nicollision_niunionbv_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nicollision_niunionbv_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_niparticle_nipsysemitterctlrdata_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\niparticle\nipsysemitterctlrdata.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_niparticle_nipsysemitterctlrdata_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_niparticle_nipsysemitterctlrdata_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_collide_shape_hkpshapecontainer_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\collide\shape\hkpshapecontainer.cpp" /Fo"%JOB%\obj\src_havok_physics_collide_shape_hkpshapecontainer_cpp.obj"
echo EXIT_src_havok_physics_collide_shape_hkpshapecontainer_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\constraint\bilateral\pointtopath\hkppointtopathconstraintdata.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.obj"
echo EXIT_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00aa0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00aa0000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00aa0000_o2_cpp.obj"
echo EXIT_src_staging_blk_00aa0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00c00000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00c00000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00c00000_o2_cpp.obj"
echo EXIT_src_staging_blk_00c00000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00cc0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00cc0000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00cc0000_o2_cpp.obj"
echo EXIT_src_staging_blk_00cc0000_o2_cpp=%ERRORLEVEL%
exit /b 0
