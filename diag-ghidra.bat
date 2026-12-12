@echo off
set JAVA_HOME=C:\Program Files\Java\jdk-21
call "A:\App\Tool\ghidra_12.1.4_PUBLIC\support\analyzeHeadless.bat" "A:\Project\openfo3-re\ghidra" fallout3 -process Fallout3.exe -noanalysis -scriptPath "A:\Project\openfo3-re\staging\scripts" -postScript FindOnGround.java "A:\Project\openfo3-re\staging\diag-onground.txt" ".?AVbhkCharacterStateOnGround@@" ".?AVbhkCharacterStateInAir@@" > "A:\Project\openfo3-re\staging\diag-ghidra.log" 2>&1
echo GHIDRA_EXIT=%ERRORLEVEL% >> "A:\Project\openfo3-re\staging\diag-ghidra.log"
