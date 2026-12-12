@echo off
set JAVA_HOME=C:\Program Files\Java\jdk-21
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript DumpVtable.java "A:\Project\openfo3-re\staging\diag-vtbl-onground.txt" e7c724 24 "8,9,10,11,12,13,14,15" > "A:\Project\openfo3-re\staging\diag-ghidra2.log" 2>&1
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript DumpVtable.java "A:\Project\openfo3-re\staging\diag-vtbl-inair.txt" e7c6a4 24 "" >> "A:\Project\openfo3-re\staging\diag-ghidra2.log" 2>&1
echo DONE >> "A:\Project\openfo3-re\staging\diag-ghidra2.log"
