@echo off
set "CARGO_BUILD_JOBS=3"
set "CARGO_TARGET_DIR=A:\tmp\s2t-snap-w05"
cd /d A:\tmp\s2snap-w05
C:\Users\metal\.cargo\bin\cargo.exe check -p fo3_ui > A:\tmp\s2-batch-ca22-check.log 2>&1
echo CHECK_EXIT=%ERRORLEVEL%
C:\Users\metal\.cargo\bin\cargo.exe test -p fo3_ui > A:\tmp\s2-batch-ca22-test.log 2>&1
echo TEST_EXIT=%ERRORLEVEL%
