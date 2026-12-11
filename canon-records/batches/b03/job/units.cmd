@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00540000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00540000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00560000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00560000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_005a0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_005a0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00600000_o2_2.cpp"
echo MIRROR_src_f3staging_f3blk_00600000_o2_2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_006c0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_006c0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_007a0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_007a0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00a40000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00a40000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_29.cpp"
echo MIRROR_src_f3twins_small_11060551_29_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_44.cpp"
echo MIRROR_src_f3twins_small_11060552_44_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_45.cpp"
echo MIRROR_src_f3twins_small_11060552_45_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_50.cpp"
echo MIRROR_src_f3twins_small_11060552_50_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nianimation\nibsplinefloatinterpolator.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nianimation_nibsplinefloatinterpolator_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nimain\nicullingproperty.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nimain_nicullingproperty_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\common\base\memory\system\hkmemorysystem.cpp"
echo MIRROR_src_havok_common_base_memory_system_hkmemorysystem_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\constraint\bilateral\pointtoplane\hkppointtoplaneconstraintdata.cpp"
echo MIRROR_src_havok_physics_dynamics_constraint_bilateral_pointtoplane_hkppointtoplaneconstraintdata_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\constraint\pulley\hkppulleyconstraintdata.cpp"
echo MIRROR_src_havok_physics_dynamics_constraint_pulley_hkppulleyconstraintdata_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00a40000_o2.cpp"
echo MIRROR_src_staging_blk_00a40000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00ba0000_o2.cpp"
echo MIRROR_src_staging_blk_00ba0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00c80000_o2.cpp"
echo MIRROR_src_staging_blk_00c80000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00e40000_o2.cpp"
echo MIRROR_src_staging_blk_00e40000_o2_cpp=%ERRORLEVEL%
if not exist obj mkdir obj
echo COMPILE src_f3staging_f3blk_00540000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00540000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00540000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00540000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00560000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00560000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00560000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00560000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_005a0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_005a0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_005a0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_005a0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00600000_o2_2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00600000_o2_2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00600000_o2_2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00600000_o2_2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_006c0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_006c0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_006c0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_006c0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_007a0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_007a0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_007a0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_007a0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00a40000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00a40000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00a40000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00a40000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_29_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_29.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_29_cpp.obj"
echo EXIT_src_f3twins_small_11060551_29_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_44_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_44.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_44_cpp.obj"
echo EXIT_src_f3twins_small_11060552_44_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_45_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_45.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_45_cpp.obj"
echo EXIT_src_f3twins_small_11060552_45_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_50_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_50.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_50_cpp.obj"
echo EXIT_src_f3twins_small_11060552_50_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nianimation_nibsplinefloatinterpolator_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nianimation\nibsplinefloatinterpolator.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nianimation_nibsplinefloatinterpolator_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nianimation_nibsplinefloatinterpolator_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nimain_nicullingproperty_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nimain\nicullingproperty.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nimain_nicullingproperty_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nimain_nicullingproperty_cpp=%ERRORLEVEL%
echo COMPILE src_havok_common_base_memory_system_hkmemorysystem_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\common\base\memory\system\hkmemorysystem.cpp" /Fo"%JOB%\obj\src_havok_common_base_memory_system_hkmemorysystem_cpp.obj"
echo EXIT_src_havok_common_base_memory_system_hkmemorysystem_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_constraint_bilateral_pointtoplane_hkppointtoplaneconstraintdata_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\constraint\bilateral\pointtoplane\hkppointtoplaneconstraintdata.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_constraint_bilateral_pointtoplane_hkppointtoplaneconstraintdata_cpp.obj"
echo EXIT_src_havok_physics_dynamics_constraint_bilateral_pointtoplane_hkppointtoplaneconstraintdata_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_constraint_pulley_hkppulleyconstraintdata_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\constraint\pulley\hkppulleyconstraintdata.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_constraint_pulley_hkppulleyconstraintdata_cpp.obj"
echo EXIT_src_havok_physics_dynamics_constraint_pulley_hkppulleyconstraintdata_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00a40000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00a40000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00a40000_o2_cpp.obj"
echo EXIT_src_staging_blk_00a40000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00ba0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00ba0000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00ba0000_o2_cpp.obj"
echo EXIT_src_staging_blk_00ba0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00c80000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00c80000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00c80000_o2_cpp.obj"
echo EXIT_src_staging_blk_00c80000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00e40000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00e40000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00e40000_o2_cpp.obj"
echo EXIT_src_staging_blk_00e40000_o2_cpp=%ERRORLEVEL%
exit /b 0
