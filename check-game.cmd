@echo off
setlocal
cd /d A:\Project\open-fallout3-rust
for /f "delims=" %%F in ('powershell -NoProfile -Command "Get-ChildItem -Recurse target\.subrosa -Filter fo3_game.exe | Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName"') do set EXE=%%F
if not defined EXE (
  echo fo3_game.exe was not found. The build may not have run yet.
  pause
  exit /b 1
)
echo Launching: %EXE%
"%EXE%" newgame "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
echo.
echo === exited (code %ERRORLEVEL%) ===
pause
