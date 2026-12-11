@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_006a0000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_006a0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_007e0000_o2_2.cpp"
echo MIRROR_src_f3staging_f3blk_007e0000_o2_2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00c60000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00c60000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00d40000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00d40000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3staging\f3blk_00d80000_o2.cpp"
echo MIRROR_src_f3staging_f3blk_00d80000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\f000_0.cpp"
echo MIRROR_src_f3twins_f000_0_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060551_11.cpp"
echo MIRROR_src_f3twins_small_11060551_11_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_33.cpp"
echo MIRROR_src_f3twins_small_11060552_33_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\f3twins\small_11060552_38.cpp"
echo MIRROR_src_f3twins_small_11060552_38_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nianimation\nibsplinecolorinterpolator.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nianimation_nibsplinecolorinterpolator_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\nicollision\nicapsulebv.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_nicollision_nicapsulebv_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\gamebryo2.2\corelibs\niparticle\nipsysinitialrotspeedvarctlr.cpp"
echo MIRROR_src_gamebryo2_2_corelibs_niparticle_nipsysinitialrotspeedvarctlr_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\constraintsolver\jacobian\hkpjacobianchainschemas.cpp"
echo MIRROR_src_havok_physics_constraintsolver_jacobian_hkpjacobianchainschemas_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\havok\physics\dynamics\constraint\chain\stiffspring\hkpstiffspringchaindata.cpp"
echo MIRROR_src_havok_physics_dynamics_constraint_chain_stiffspring_hkpstiffspringchaindata_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00a60000_o2.cpp"
echo MIRROR_src_staging_blk_00a60000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00d40000_o2.cpp"
echo MIRROR_src_staging_blk_00d40000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00da0000_o2.cpp"
echo MIRROR_src_staging_blk_00da0000_o2_cpp=%ERRORLEVEL%
py -3 ..\tools\mirror.py "%ROOT%\f3_decomp" "%JOB%\mirror" "src\staging\blk_00e60000_o2.cpp"
echo MIRROR_src_staging_blk_00e60000_o2_cpp=%ERRORLEVEL%
if not exist obj mkdir obj
echo COMPILE src_f3staging_f3blk_006a0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_006a0000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_006a0000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_006a0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_007e0000_o2_2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_007e0000_o2_2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_007e0000_o2_2_cpp.obj"
echo EXIT_src_f3staging_f3blk_007e0000_o2_2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00c60000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00c60000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00c60000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00c60000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00d40000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00d40000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00d40000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00d40000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3staging_f3blk_00d80000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3staging\f3blk_00d80000_o2.cpp" /Fo"%JOB%\obj\src_f3staging_f3blk_00d80000_o2_cpp.obj"
echo EXIT_src_f3staging_f3blk_00d80000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_f000_0_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\f000_0.cpp" /Fo"%JOB%\obj\src_f3twins_f000_0_cpp.obj"
echo EXIT_src_f3twins_f000_0_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060551_11_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060551_11.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060551_11_cpp.obj"
echo EXIT_src_f3twins_small_11060551_11_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_33_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_33.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_33_cpp.obj"
echo EXIT_src_f3twins_small_11060552_33_cpp=%ERRORLEVEL%
echo COMPILE src_f3twins_small_11060552_38_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\f3twins\small_11060552_38.cpp" /Fo"%JOB%\obj\src_f3twins_small_11060552_38_cpp.obj"
echo EXIT_src_f3twins_small_11060552_38_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nianimation_nibsplinecolorinterpolator_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nianimation\nibsplinecolorinterpolator.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nianimation_nibsplinecolorinterpolator_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nianimation_nibsplinecolorinterpolator_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_nicollision_nicapsulebv_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\nicollision\nicapsulebv.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_nicollision_nicapsulebv_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_nicollision_nicapsulebv_cpp=%ERRORLEVEL%
echo COMPILE src_gamebryo2_2_corelibs_niparticle_nipsysinitialrotspeedvarctlr_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\gamebryo2.2\corelibs\niparticle\nipsysinitialrotspeedvarctlr.cpp" /Fo"%JOB%\obj\src_gamebryo2_2_corelibs_niparticle_nipsysinitialrotspeedvarctlr_cpp.obj"
echo EXIT_src_gamebryo2_2_corelibs_niparticle_nipsysinitialrotspeedvarctlr_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_constraintsolver_jacobian_hkpjacobianchainschemas_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\constraintsolver\jacobian\hkpjacobianchainschemas.cpp" /Fo"%JOB%\obj\src_havok_physics_constraintsolver_jacobian_hkpjacobianchainschemas_cpp.obj"
echo EXIT_src_havok_physics_constraintsolver_jacobian_hkpjacobianchainschemas_cpp=%ERRORLEVEL%
echo COMPILE src_havok_physics_dynamics_constraint_chain_stiffspring_hkpstiffspringchaindata_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\havok\physics\dynamics\constraint\chain\stiffspring\hkpstiffspringchaindata.cpp" /Fo"%JOB%\obj\src_havok_physics_dynamics_constraint_chain_stiffspring_hkpstiffspringchaindata_cpp.obj"
echo EXIT_src_havok_physics_dynamics_constraint_chain_stiffspring_hkpstiffspringchaindata_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00a60000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00a60000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00a60000_o2_cpp.obj"
echo EXIT_src_staging_blk_00a60000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00d40000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00d40000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00d40000_o2_cpp.obj"
echo EXIT_src_staging_blk_00d40000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00da0000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00da0000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00da0000_o2_cpp.obj"
echo EXIT_src_staging_blk_00da0000_o2_cpp=%ERRORLEVEL%
echo COMPILE src_staging_blk_00e60000_o2_cpp
cl /nologo /c /MT /O2 /GS /EHsc /Gy /I"%ROOT%\f3_decomp\include" "%JOB%\mirror\src\staging\blk_00e60000_o2.cpp" /Fo"%JOB%\obj\src_staging_blk_00e60000_o2_cpp.obj"
echo EXIT_src_staging_blk_00e60000_o2_cpp=%ERRORLEVEL%
exit /b 0
