@echo off
set JAVA_HOME=C:\Program Files\Java\jdk-21
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -readOnly -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript VtableDump.java 00de5318 64 > "A:\Project\openfo3-re\staging\p12save-vt1.log" 2>&1
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -readOnly -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript VtableDump.java 00de5364 64 > "A:\Project\openfo3-re\staging\p12save-vt2.log" 2>&1
echo DONE_ALL >> "A:\Project\openfo3-re\staging\p12save-vt2.log"
