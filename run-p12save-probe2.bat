@echo off
set JAVA_HOME=C:\Program Files\Java\jdk-21
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -readOnly -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript FindVtable.java > "A:\Project\openfo3-re\staging\p12save-vtable.log" 2>&1
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -readOnly -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript Xrefs.java 0055cd10 0055cfa0 0055cc00 > "A:\Project\openfo3-re\staging\p12save-xrefs.log" 2>&1
echo DONE_ALL >> "A:\Project\openfo3-re\staging\p12save-xrefs.log"
