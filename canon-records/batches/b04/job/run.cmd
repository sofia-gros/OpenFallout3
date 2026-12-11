@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\..\..") do set ROOT=%%~fI
set PATH=%ROOT%\vs2005\VC\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\vs2005\VC\include;%ROOT%\vs2005\SDK\Include
if not defined LIB set LIB=%ROOT%\vs2005\VC\lib;%ROOT%\vs2005\SDK\Lib
cd /d "%JOB%"

echo RUN src_f3staging_f3blk_00400000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00400000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00400000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00400000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00400000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00400000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00400000_o2_cpp.map obj\src_f3staging_f3blk_00400000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00400000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00600000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00600000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00600000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00600000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00600000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00600000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00600000_o2_cpp.map obj\src_f3staging_f3blk_00600000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00600000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00720000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00720000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00720000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00720000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00720000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00720000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00720000_o2_cpp.map obj\src_f3staging_f3blk_00720000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00720000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00780000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00780000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00780000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00780000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00780000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00780000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00780000_o2_cpp.map obj\src_f3staging_f3blk_00780000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00780000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00a20000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00a20000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00a20000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00a20000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00a20000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00a20000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00a20000_o2_cpp.map obj\src_f3staging_f3blk_00a20000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00a20000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00ac0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00ac0000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00ac0000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00ac0000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00ac0000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00ac0000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00ac0000_o2_cpp.map obj\src_f3staging_f3blk_00ac0000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00ac0000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00be0000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00be0000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00be0000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00be0000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00be0000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00be0000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00be0000_o2_cpp.map obj\src_f3staging_f3blk_00be0000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00be0000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3staging_f3blk_00d00000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3staging_f3blk_00d00000_o2_cpp.exe" -Err "err_src_f3staging_f3blk_00d00000_o2_cpp.txt" -Rest "stubs\stubmap_src_f3staging_f3blk_00d00000_o2_cpp.txt cases_resolved\src_f3staging_f3blk_00d00000_o2_cpp.cases.txt results_canon_src_f3staging_f3blk_00d00000_o2_cpp.txt drivers\driver2_calib_src_f3staging_f3blk_00d00000_o2_cpp.map obj\src_f3staging_f3blk_00d00000_o2_cpp.obj"
echo REXIT_src_f3staging_f3blk_00d00000_o2_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f002_0_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f002_0_cpp.exe" -Err "err_src_f3twins_f002_0_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f002_0_cpp.txt cases_resolved\src_f3twins_f002_0_cpp.cases.txt results_canon_src_f3twins_f002_0_cpp.txt drivers\driver2_calib_src_f3twins_f002_0_cpp.map obj\src_f3twins_f002_0_cpp.obj"
echo REXIT_src_f3twins_f002_0_cpp=%ERRORLEVEL%
echo RUN src_f3twins_f002_1_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_f002_1_cpp.exe" -Err "err_src_f3twins_f002_1_cpp.txt" -Rest "stubs\stubmap_src_f3twins_f002_1_cpp.txt cases_resolved\src_f3twins_f002_1_cpp.cases.txt results_canon_src_f3twins_f002_1_cpp.txt drivers\driver2_calib_src_f3twins_f002_1_cpp.map obj\src_f3twins_f002_1_cpp.obj"
echo REXIT_src_f3twins_f002_1_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060551_30_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060551_30_cpp.exe" -Err "err_src_f3twins_small_11060551_30_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060551_30_cpp.txt cases_resolved\src_f3twins_small_11060551_30_cpp.cases.txt results_canon_src_f3twins_small_11060551_30_cpp.txt drivers\driver2_calib_src_f3twins_small_11060551_30_cpp.map obj\src_f3twins_small_11060551_30_cpp.obj"
echo REXIT_src_f3twins_small_11060551_30_cpp=%ERRORLEVEL%
echo RUN src_f3twins_small_11060552_46_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_f3twins_small_11060552_46_cpp.exe" -Err "err_src_f3twins_small_11060552_46_cpp.txt" -Rest "stubs\stubmap_src_f3twins_small_11060552_46_cpp.txt cases_resolved\src_f3twins_small_11060552_46_cpp.cases.txt results_canon_src_f3twins_small_11060552_46_cpp.txt drivers\driver2_calib_src_f3twins_small_11060552_46_cpp.map obj\src_f3twins_small_11060552_46_cpp.obj"
echo REXIT_src_f3twins_small_11060552_46_cpp=%ERRORLEVEL%
echo RUN src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.exe" -Err "err_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.txt" -Rest "stubs\stubmap_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.txt cases_resolved\src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.cases.txt results_canon_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.txt drivers\driver2_calib_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.map obj\src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp.obj"
echo REXIT_src_gamebryo2_2_corelibs_nianimation_nibsplinetransforminterpolator_cpp=%ERRORLEVEL%
echo RUN src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.exe" -Err "err_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.txt" -Rest "stubs\stubmap_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.txt cases_resolved\src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.cases.txt results_canon_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.txt drivers\driver2_calib_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.map obj\src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp.obj"
echo REXIT_src_gamebryo2_2_corelibs_nianimation_nipathinterpolator_cpp=%ERRORLEVEL%
echo RUN src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.exe" -Err "err_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.txt" -Rest "stubs\stubmap_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.txt cases_resolved\src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.cases.txt results_canon_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.txt drivers\driver2_calib_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.map obj\src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp.obj"
echo REXIT_src_gamebryo2_2_corelibs_nimain_nialphaproperty_cpp=%ERRORLEVEL%
echo RUN src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.exe" -Err "err_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.txt" -Rest "stubs\stubmap_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.txt cases_resolved\src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.cases.txt results_canon_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.txt drivers\driver2_calib_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.map obj\src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp.obj"
echo REXIT_src_havok_physics_dynamics_constraint_chain_hingelimits_hkphingelimitsdata_cpp=%ERRORLEVEL%
echo RUN src_staging_blk_00a80000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_staging_blk_00a80000_o2_cpp.exe" -Err "err_src_staging_blk_00a80000_o2_cpp.txt" -Rest "stubs\stubmap_src_staging_blk_00a80000_o2_cpp.txt cases_resolved\src_staging_blk_00a80000_o2_cpp.cases.txt results_canon_src_staging_blk_00a80000_o2_cpp.txt drivers\driver2_calib_src_staging_blk_00a80000_o2_cpp.map obj\src_staging_blk_00a80000_o2_cpp.obj"
echo REXIT_src_staging_blk_00a80000_o2_cpp=%ERRORLEVEL%
echo RUN src_staging_blk_00d20000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers\driver2_calib_src_staging_blk_00d20000_o2_cpp.exe" -Err "err_src_staging_blk_00d20000_o2_cpp.txt" -Rest "stubs\stubmap_src_staging_blk_00d20000_o2_cpp.txt cases_resolved\src_staging_blk_00d20000_o2_cpp.cases.txt results_canon_src_staging_blk_00d20000_o2_cpp.txt drivers\driver2_calib_src_staging_blk_00d20000_o2_cpp.map obj\src_staging_blk_00d20000_o2_cpp.obj"
echo REXIT_src_staging_blk_00d20000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00600000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00600000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00600000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00600000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00600000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00600000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00600000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00700000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00700000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00700000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00700000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00700000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00700000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00700000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00720000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00720000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00720000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00720000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00720000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00720000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00720000_o2_cpp=%ERRORLEVEL%
echo RUN_M src_f3staging_f3blk_00780000_o2_cpp
powershell -NoProfile -ExecutionPolicy Bypass -File "..\tools\run_guard.ps1" -Exe "drivers_m\driver_m_src_f3staging_f3blk_00780000_o2_cpp.exe" -Err "err_m_src_f3staging_f3blk_00780000_o2_cpp.txt" -Rest "stubs_m\stubmap_src_f3staging_f3blk_00780000_o2_cpp.txt cases_m_resolved\src_f3staging_f3blk_00780000_o2_cpp.cases.txt results_canon_m_src_f3staging_f3blk_00780000_o2_cpp.txt"
echo REXIT_M_src_f3staging_f3blk_00780000_o2_cpp=%ERRORLEVEL%
exit /b 0
