@echo off
set JAVA_HOME=C:\Program Files\Java\jdk-21
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -readOnly -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript DecompileList.java "A:\Project\openfo3-re\notes\p12save-decompile-3.txt" 006e16c0 006e16e0 006e08a0 00454370 00454390 00518520 00518670 006e17e0 006e1830 006e1590 006e0920 > "A:\Project\openfo3-re\staging\p12save-decomp3.log" 2>&1
echo GHIDRA_EXIT=%ERRORLEVEL% >> "A:\Project\openfo3-re\staging\p12save-decomp3.log"
