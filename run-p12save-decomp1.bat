@echo off
set JAVA_HOME=C:\Program Files\Java\jdk-21
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -readOnly -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript DecompileList.java "A:\Project\openfo3-re\notes\p12save-decompile-1.txt" 004553f0 00455410 0048c4b0 0048c520 006d13c0 006d1490 00436420 00437650 006d1a30 006d1e80 0078da50 007916d0 007a7a50 007a8900 0061a210 0061a350 006d1ae0 006d1870 0057aeb0 0057e480 005a1d10 005a2080 006c13c0 006c2ed0 006bd7b0 006bd7d0 0078c030 006d1320 > "A:\Project\openfo3-re\staging\p12save-decomp1.log" 2>&1
echo GHIDRA_EXIT=%ERRORLEVEL% >> "A:\Project\openfo3-re\staging\p12save-decomp1.log"
