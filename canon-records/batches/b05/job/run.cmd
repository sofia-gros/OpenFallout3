@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

echo RUN src_f3staging_f3blk_004e0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_004e0000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_004e0000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_004e0000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_004e0000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_004e0000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_004e0000_o2_cpp.map obj\src_f3staging_f3blk_004e0000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_004e0000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00860000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00860000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00860000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00860000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00860000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00860000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00860000_o2_cpp.map obj\src_f3staging_f3blk_00860000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00860000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00aa0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00aa0000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00aa0000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00aa0000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00aa0000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00aa0000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00aa0000_o2_cpp.map obj\src_f3staging_f3blk_00aa0000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00aa0000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00ba0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00ba0000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00ba0000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00ba0000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00ba0000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00ba0000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00ba0000_o2_cpp.map obj\src_f3staging_f3blk_00ba0000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00ba0000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00d60000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00d60000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00d60000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00d60000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00d60000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00d60000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00d60000_o2_cpp.map obj\src_f3staging_f3blk_00d60000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00d60000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f005_0_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f005_0_cpp.exe" -Err "err_src_f3twins_f005_0_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f005_0_cpp.txt cases_resolved\src_f3twins_f005_0_cpp.cases.txt results_canon_src_f3twins_f005_0_cpp.txt drivers\driver2_calib_src_f3twins_f005_0_cpp.map obj\src_f3twins_f005_0_cpp.obj"
echo REXIT_src_f3twins_f005_0_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f018_0_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f018_0_cpp.exe" -Err "err_src_f3twins_f018_0_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f018_0_cpp.txt cases_resolved\src_f3twins_f018_0_cpp.cases.txt results_canon_src_f3twins_f018_0_cpp.txt drivers\driver2_calib_src_f3twins_f018_0_cpp.map obj\src_f3twins_f018_0_cpp.obj"
echo REXIT_src_f3twins_f018_0_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f025_0_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f025_0_cpp.exe" -Err "err_src_f3twins_f025_0_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f025_0_cpp.txt cases_resolved\src_f3twins_f025_0_cpp.cases.txt results_canon_src_f3twins_f025_0_cpp.txt drivers\driver2_calib_src_f3twins_f025_0_cpp.map obj\src_f3twins_f025_0_cpp.obj"
echo REXIT_src_f3twins_f025_0_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f038_0_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f038_0_cpp.exe" -Err "err_src_f3twins_f038_0_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f038_0_cpp.txt cases_resolved\src_f3twins_f038_0_cpp.cases.txt results_canon_src_f3twins_f038_0_cpp.txt drivers\driver2_calib_src_f3twins_f038_0_cpp.map obj\src_f3twins_f038_0_cpp.obj"
echo REXIT_src_f3twins_f038_0_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060551_01_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060551_01_cpp.exe" -Err "err_src_f3twins_small_11060551_01_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060551_01_cpp.txt cases_resolved\src_f3twins_small_11060551_01_cpp.cases.txt results_canon_src_f3twins_small_11060551_01_cpp.txt drivers\driver2_calib_src_f3twins_small_11060551_01_cpp.map obj\src_f3twins_small_11060551_01_cpp.obj"
echo REXIT_src_f3twins_small_11060551_01_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060551_19_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060551_19_cpp.exe" -Err "err_src_f3twins_small_11060551_19_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060551_19_cpp.txt cases_resolved\src_f3twins_small_11060551_19_cpp.cases.txt results_canon_src_f3twins_small_11060551_19_cpp.txt drivers\driver2_calib_src_f3twins_small_11060551_19_cpp.map obj\src_f3twins_small_11060551_19_cpp.obj"
echo REXIT_src_f3twins_small_11060551_19_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060552_34_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060552_34_cpp.exe" -Err "err_src_f3twins_small_11060552_34_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060552_34_cpp.txt cases_resolved\src_f3twins_small_11060552_34_cpp.cases.txt results_canon_src_f3twins_small_11060552_34_cpp.txt drivers\driver2_calib_src_f3twins_small_11060552_34_cpp.map obj\src_f3twins_small_11060552_34_cpp.obj"
echo REXIT_src_f3twins_small_11060552_34_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060602_00_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060602_00_cpp.exe" -Err "err_src_f3twins_small_11060602_00_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060602_00_cpp.txt cases_resolved\src_f3twins_small_11060602_00_cpp.cases.txt results_canon_src_f3twins_small_11060602_00_cpp.txt drivers\driver2_calib_src_f3twins_small_11060602_00_cpp.map obj\src_f3twins_small_11060602_00_cpp.obj"
echo REXIT_src_f3twins_small_11060602_00_cpp=%ERRORLEVEL%
echo RUN src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.exe" -Err "err_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.txt" -Rest "stubs\stubmap_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.txt cases_resolved\src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.cases.txt results_canon_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.txt drivers\driver2_calib_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.map obj\src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp.obj"
echo REXIT_src_gamebryo2_2_corelibs_nicollision_nihalfspacebv_cpp=%ERRORLEVEL%
echo RUN src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.exe" -Err "err_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.txt" -Rest "stubs\stubmap_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.txt cases_resolved\src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.cases.txt results_canon_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.txt drivers\driver2_calib_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.map obj\src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp.obj"
echo REXIT_src_gamebryo2_2_corelibs_nimain_nifogproperty_cpp=%ERRORLEVEL%
echo RUN src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.exe" -Err "err_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.txt" -Rest "stubs\stubmap_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.txt cases_resolved\src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.cases.txt results_canon_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.txt drivers\driver2_calib_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.map obj\src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp.obj"
echo REXIT_src_havok_physics_dynamics_phantom_hkpsimpleshapephantom_cpp=%ERRORLEVEL%
echo RUN src_staging_blk_00b40000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_staging_blk_00b40000_o2_cpp.exe" -Err "err_src_staging_blk_00b40000_o2_cpp.txt" -Rest "stubs\stubmap_src_staging_blk_00b40000_o2_cpp.txt cases_resolved\src_staging_blk_00b40000_o2_cpp.cases.txt results_canon_src_staging_blk_00b40000_o2_cpp.txt drivers\driver2_calib_src_staging_blk_00b40000_o2_cpp.map obj\src_staging_blk_00b40000_o2_cpp.obj"
echo REXIT_src_staging_blk_00b40000_o2_cpp=%ERRORLEVEL%
echo RUN src_staging_blk_00b60000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_staging_blk_00b60000_o2_cpp.exe" -Err "err_src_staging_blk_00b60000_o2_cpp.txt" -Rest "stubs\stubmap_src_staging_blk_00b60000_o2_cpp.txt cases_resolved\src_staging_blk_00b60000_o2_cpp.cases.txt results_canon_src_staging_blk_00b60000_o2_cpp.txt drivers\driver2_calib_src_staging_blk_00b60000_o2_cpp.map obj\src_staging_blk_00b60000_o2_cpp.obj"
echo REXIT_src_staging_blk_00b60000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_004e0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_004e0000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_004e0000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_004e0000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_004e0000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_004e0000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_004e0000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00860000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00860000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00860000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00860000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00860000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00860000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00860000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00900000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00900000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00900000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00900000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00900000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00900000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00900000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00aa0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00aa0000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00aa0000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00aa0000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00aa0000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00aa0000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00aa0000_o2_cpp=%ERRORLEVEL%
exit /b 0
