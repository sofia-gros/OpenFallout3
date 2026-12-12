@echo off
set "CARGO_TARGET_DIR=A:\tmp\s2t-snap-w13"
set "CARGO_BUILD_JOBS=3"
cd /d A:\tmp\s2snap-w13
C:\Users\metal\.cargo\bin\cargo.exe check -p fo3_nif > A:\tmp\s2t32fix3-check.log 2>&1
echo CHECK_EXIT=%ERRORLEVEL% > A:\tmp\s2t32fix3-done.txt
C:\Users\metal\.cargo\bin\cargo.exe test -p fo3_nif > A:\tmp\s2t32fix3-test.log 2>&1
echo TEST_EXIT=%ERRORLEVEL% >> A:\tmp\s2t32fix3-done.txt
echo ALLDONE >> A:\tmp\s2t32fix3-done.txt
