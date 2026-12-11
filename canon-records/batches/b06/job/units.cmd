@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00420000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00420000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00460000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00460000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_004c0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_004c0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00760000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00760000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_008c0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_008c0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_008e0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_008e0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00a80000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00a80000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00ce0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00ce0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f000_1.cpp"
echo MIRROR_src_f3twins_f000_1_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_00.cpp"
echo MIRROR_src_f3twins_small_11060551_00_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_20.cpp"
echo MIRROR_src_f3twins_small_11060551_20_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_35.cpp"
echo MIRROR_src_f3twins_small_11060552_35_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_36.cpp"
echo MIRROR_src_f3twins_small_11060552_36_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\fallout_shared\distant terrain system\bgsdistanttreeblock_o2_variant.cpp"
echo MIRROR_src_fallout_shared_distant_terrain_system_bgsdistanttreeblock_o2_variant_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nicollision\niobbleaf.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nicollision_niobbleaf_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nimain\nishadeproperty.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nimain_nishadeproperty_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\collide\shape\heightfield\trisampledheightfield\hkptrisampledheightfieldcollection.cpp"
echo MIRROR_src_havok_physics_collide_shape_heightfield_trisampledheightfield_hkptrisampledheightfieldcollection_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\constraint\chain\powered\hkppoweredchaindata.cpp"
echo MIRROR_src_havok_physics_dynamics_constraint_chain_powered_hkppoweredchaindata_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\phantom\hkpcachingshapephantom.cpp"
echo MIRROR_src_havok_physics_dynamics_phantom_hkpcachingshapephantom_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00b80000_o2.cpp"
echo MIRROR_src_staging_blk_00b80000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00e00000_o2.cpp"
echo MIRROR_src_staging_blk_00e00000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00e20000_o2.cpp"
echo MIRROR_src_staging_blk_00e20000_o2_cpp=%ERRORLEVEL%
if not exist obj mkdir obj
echo COMPILE src_f3staging_f3blk_00420000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00420000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00420000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00420000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00460000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00460000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00460000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00460000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_004c0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_004c0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_004c0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_004c0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00760000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00760000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00760000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00760000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_008c0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_008c0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_008c0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_008c0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_008e0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_008e0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_008e0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_008e0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00a80000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00a80000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00a80000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00a80000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00ce0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00ce0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00ce0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00ce0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f000_1_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f000_1.cpp" /Fo"%JOB%\obj\src_f3twins_f000_1_cpp.obj"
echo EXIT_src_f3twins_f000_1_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_00_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_00.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_00_cpp.obj"
echo EXIT_src_f3twins_small_11060551_00_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_20_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_20.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_20_cpp.obj"
echo EXIT_src_f3twins_small_11060551_20_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_35_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_35.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_35_cpp.obj"
echo EXIT_src_f3twins_small_11060552_35_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_36_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_36.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_36_cpp.obj"
echo EXIT_src_f3twins_small_11060552_36_cpp=%ERRORLEVEL%
echo COMPILE src_fallout_shared_distant_terrain_system_bgsdistanttreeblock_o2_variant_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\fallout_shared\distant terrain system\bgsdistanttreeblock_o2_variant.cpp" /Fo"%JOB%\obj\src_fallout_shared_distant_terrain_system_bgsdistanttreeblock_o2_variant_cpp.obj"
echo EXIT_src_fallout_shared_distant_terrain_system_bgsdistanttreeblock_o2_variant_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nicollision_niobbleaf_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nicollision\niobbleaf.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nicollision_niobbleaf_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nicollision_niobbleaf_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nimain_nishadeproperty_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nimain\nishadeproperty.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nimain_nishadeproperty_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nimain_nishadeproperty_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_collide_shape_heightfield_trisampledheightfield_hkptrisampledheightfieldcollection_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\collide\shape\heightfield\trisampledheightfield\hkptrisampledheightfieldcollection.cpp" /Fo"%JOB%\obj\src_havok_physics_collide_shape_heightfield_trisampledheightfield_hkptrisampledheightfieldcollection_cpp.obj"
echo EXIT_src_havok_physics_collide_shape_heightfield_trisampledheightfield_hkptrisampledheightfieldcollection_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_constraint_chain_powered_hkppoweredchaindata_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\constraint\chain\powered\hkppoweredchaindata.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_constraint_chain_powered_hkppoweredchaindata_cpp.obj"
echo EXIT_src_havok_physics_dynamics_constraint_chain_powered_hkppoweredchaindata_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_phantom_hkpcachingshapephantom_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\phantom\hkpcachingshapephantom.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_phantom_hkpcachingshapephantom_cpp.obj"
echo EXIT_src_havok_physics_dynamics_phantom_hkpcachingshapephantom_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00b80000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00b80000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00b80000_o2_cpp.obj"
echo EXIT_src_staging_blk_00b80000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00e00000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00e00000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00e00000_o2_cpp.obj"
echo EXIT_src_staging_blk_00e00000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00e20000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00e20000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00e20000_o2_cpp.obj"
echo EXIT_src_staging_blk_00e20000_o2_cpp=%ERRORLEVEL%
exit /b 0
