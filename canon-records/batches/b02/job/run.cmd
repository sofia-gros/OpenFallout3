@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

echo RUN src_f3staging_f3blk_00440000_o2_5_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00440000_o2_5_cpp.exe" -Err "err_src_f3staging_f3blk_00440000_o2_5_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00440000_o2_5_cpp.txt cases_resolved\src_f3staging_f3blk_00440000_o2_5_cpp.cases.txt results_canon_src_f3staging_f3blk_00440000_o2_5_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00440000_o2_5_cpp.map obj\src_f3staging_f3blk_00440000_o2_5_cpp.obj"
echo REXIT_src_f3staging_f3blk_00440000_o2_5_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00500000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00500000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00500000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00500000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00500000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00500000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00500000_o2_cpp.map obj\src_f3staging_f3blk_00500000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00500000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00620000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00620000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00620000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00620000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00620000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00620000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00620000_o2_cpp.map obj\src_f3staging_f3blk_00620000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00620000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00740000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00740000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00740000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00740000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00740000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00740000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00740000_o2_cpp.map obj\src_f3staging_f3blk_00740000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00740000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00820000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00820000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00820000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00820000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00820000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00820000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00820000_o2_cpp.map obj\src_f3staging_f3blk_00820000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00820000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00d20000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00d20000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00d20000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00d20000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00d20000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00d20000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00d20000_o2_cpp.map obj\src_f3staging_f3blk_00d20000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00d20000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f001_0_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f001_0_cpp.exe" -Err "err_src_f3twins_f001_0_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f001_0_cpp.txt cases_resolved\src_f3twins_f001_0_cpp.cases.txt results_canon_src_f3twins_f001_0_cpp.txt drivers\driver2_calib_src_f3twins_f001_0_cpp.map obj\src_f3twins_f001_0_cpp.obj"
echo REXIT_src_f3twins_f001_0_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f004_0_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f004_0_cpp.exe" -Err "err_src_f3twins_f004_0_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f004_0_cpp.txt cases_resolved\src_f3twins_f004_0_cpp.cases.txt results_canon_src_f3twins_f004_0_cpp.txt drivers\driver2_calib_src_f3twins_f004_0_cpp.map obj\src_f3twins_f004_0_cpp.obj"
echo REXIT_src_f3twins_f004_0_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060551_18_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060551_18_cpp.exe" -Err "err_src_f3twins_small_11060551_18_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060551_18_cpp.txt cases_resolved\src_f3twins_small_11060551_18_cpp.cases.txt results_canon_src_f3twins_small_11060551_18_cpp.txt drivers\driver2_calib_src_f3twins_small_11060551_18_cpp.map obj\src_f3twins_small_11060551_18_cpp.obj"
echo REXIT_src_f3twins_small_11060551_18_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060551_31_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060551_31_cpp.exe" -Err "err_src_f3twins_small_11060551_31_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060551_31_cpp.txt cases_resolved\src_f3twins_small_11060551_31_cpp.cases.txt results_canon_src_f3twins_small_11060551_31_cpp.txt drivers\driver2_calib_src_f3twins_small_11060551_31_cpp.map obj\src_f3twins_small_11060551_31_cpp.obj"
echo REXIT_src_f3twins_small_11060551_31_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060552_39_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060552_39_cpp.exe" -Err "err_src_f3twins_small_11060552_39_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060552_39_cpp.txt cases_resolved\src_f3twins_small_11060552_39_cpp.cases.txt results_canon_src_f3twins_small_11060552_39_cpp.txt drivers\driver2_calib_src_f3twins_small_11060552_39_cpp.map obj\src_f3twins_small_11060552_39_cpp.obj"
echo REXIT_src_f3twins_small_11060552_39_cpp=%ERRORLEVEL%
echo RUN src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.exe" -Err "err_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.txt" -Rest "stubs\stubmap_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.txt cases_resolved\src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.cases.txt results_canon_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.txt drivers\driver2_calib_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.map obj\src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp.obj"
echo REXIT_src_gamebryo2_2_corelibs_nianimation_niboolinterpolator_cpp=%ERRORLEVEL%
echo RUN src_havok_physics_collide_shape_hkpshapecontainer_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_havok_physics_collide_shape_hkpshapecontainer_cpp.exe" -Err "err_src_havok_physics_collide_shape_hkpshapecontainer_cpp.txt" -Rest "stubs\stubmap_src_havok_physics_collide_shape_hkpshapecontainer_cpp.txt cases_resolved\src_havok_physics_collide_shape_hkpshapecontainer_cpp.cases.txt results_canon_src_havok_physics_collide_shape_hkpshapecontainer_cpp.txt drivers\driver2_calib_src_havok_physics_collide_shape_hkpshapecontainer_cpp.map obj\src_havok_physics_collide_shape_hkpshapecontainer_cpp.obj"
echo REXIT_src_havok_physics_collide_shape_hkpshapecontainer_cpp=%ERRORLEVEL%
echo RUN src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.exe" -Err "err_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.txt" -Rest "stubs\stubmap_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.txt cases_resolved\src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.cases.txt results_canon_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.txt drivers\driver2_calib_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.map obj\src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp.obj"
echo REXIT_src_havok_physics_dynamics_constraint_bilateral_pointtopath_hkppointtopathconstraintdata_cpp=%ERRORLEVEL%
echo RUN src_staging_blk_00c00000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_staging_blk_00c00000_o2_cpp.exe" -Err "err_src_staging_blk_00c00000_o2_cpp.txt" -Rest "stubs\stubmap_src_staging_blk_00c00000_o2_cpp.txt cases_resolved\src_staging_blk_00c00000_o2_cpp.cases.txt results_canon_src_staging_blk_00c00000_o2_cpp.txt drivers\driver2_calib_src_staging_blk_00c00000_o2_cpp.map obj\src_staging_blk_00c00000_o2_cpp.obj"
echo REXIT_src_staging_blk_00c00000_o2_cpp=%ERRORLEVEL%
echo RUN src_staging_blk_00cc0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_staging_blk_00cc0000_o2_cpp.exe" -Err "err_src_staging_blk_00cc0000_o2_cpp.txt" -Rest "stubs\stubmap_src_staging_blk_00cc0000_o2_cpp.txt cases_resolved\src_staging_blk_00cc0000_o2_cpp.cases.txt results_canon_src_staging_blk_00cc0000_o2_cpp.txt drivers\driver2_calib_src_staging_blk_00cc0000_o2_cpp.map obj\src_staging_blk_00cc0000_o2_cpp.obj"
echo REXIT_src_staging_blk_00cc0000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00440000_o2_2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00440000_o2_2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00440000_o2_2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00440000_o2_2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00440000_o2_2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00440000_o2_2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00440000_o2_2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00500000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00500000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00500000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00500000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00500000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00500000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00500000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00620000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00620000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00620000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00620000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00620000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00620000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00620000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00740000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00740000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00740000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00740000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00740000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00740000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00740000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3twins_small_11060551_31_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3twins_small_11060551_31_cpp.exe" -Err "err_m_src_f3twins_small_11060551_31_cpp.txt" -Rest "stubs_m\stubmap_src_f3twins_small_11060551_31_cpp.txt cases_m_resolved\src_f3twins_small_11060551_31_cpp.cases.txt results_canon_m_src_f3twins_small_11060551_31_cpp.txt"
echo REXIT_M_src_f3twins_small_11060551_31_cpp=%ERRORLEVEL%
echo RUN_M src_staging_blk_00cc0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_staging_blk_00cc0000_o2_cpp.exe" -Err "err_m_src_staging_blk_00cc0000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_staging_blk_00cc0000_o2_cpp.txt cases_m_resolved\src_staging_blk_00cc0000_o2_cpp.cases.txt results_canon_m_src_staging_blk_00cc0000_o2_cpp.txt"
echo REXIT_M_src_staging_blk_00cc0000_o2_cpp=%ERRORLEVEL%
exit /b 0
