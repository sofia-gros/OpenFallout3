@echo off
set JAVA_HOME=C:\Program Files\Java\jdk-21
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -readOnly -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript DecompileList.java "A:\Project\openfo3-re\notes\p12save-decompile-2.txt" 0055d4a0 0055d690 0055c790 00423be0 006c7fc0 005a1c50 005a1f60 007ea260 007ea710 006c1230 006c1800 007a0e40 > "A:\Project\openfo3-re\staging\p12save-decomp2.log" 2>&1
echo GHIDRA_EXIT=%ERRORLEVEL% >> "A:\Project\openfo3-re\staging\p12save-decomp2.log"
