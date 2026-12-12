# OpenFallout3 — Setup Check (2026-12-04)

Read-only verification of the owner's PC (session-0 SSH, windowless, no installs/launches/writes).
Scope-addition (owner 2026-12-04 02:11): engine-level RE / decompilation tools included (section 3).

---

## 1. Fallout 3 install (Steam, A: drive)

- Steam library: `A:\SteamLibrary\steamapps` (no `A:\Steam`).
- **Fallout 3 - Game of the Year Edition** — appid **22370** (base-game appid 22300 is NOT installed separately).
  - appmanifest_22370.acf: installdir `Fallout 3 goty`, **buildid 14365463**, SizeOnDisk **9,347,718,020 bytes** (~9.35 GB), language english.
  - Install path: `A:\SteamLibrary\steamapps\common\Fallout 3 goty`
- Executables (top level of install dir):
  - `Fallout3.exe` — **version 1.7.0.3**, 15,038,976 bytes (current Steam build).
  - `Fallout3_backup.exe` — version **1.7.0.4**, 16,855,040 bytes (backup kept by the patcher set below).
  - `Fallout3Launcher.exe` — version 1.3.1.000, 1,605,624 bytes.
  - `Fallout3 - Garden of Eden Creation Kit.exe` — **GECK is present** (the editor binary shipped in the GOTY package), 8,891,219 bytes, FileVersion 11.00.28844.
  - **FOSE (Fallout Script Extender) is installed**: `fose_loader.exe` (122,880 bytes) + `fose_1_0.dll` … `fose_1_7.dll` / `fose_1_7ng.dll` runtime DLLs + `fose_editor_1_1.dll` / `fose_editor_1_5.dll`; `fose_readme.txt` identifies it as **FOSE v1.2 beta 2**.
  - Patcher set present: `Patcher.exe`, `xdelta3.exe`, `patch_steam.vcdiff`, `patch_gog.vcdiff`, `patch_update.vcdiff` (Anniversary-Patcher-style Steam/GOG exe patching was applied to this install).
  - Also present: `d3d9.dll` (863,856 bytes) plus `rtx-remix\` and `.trex\` folders — an RTX Remix runtime/mod setup sits in the game dir; `Fallout3\` and `src\` subfolders also exist (contents not inspected).
- **Data\ inventory** (no loose mod .esp files; only Music\ / Shaders\ / Video\ subfolders):
  - ESMs: `Fallout3.esm` **288,771,262**; `Anchorage.esm` 13,880,961; `BrokenSteel.esm` 11,015,915; `PointLookout.esm` 16,729,184; `ThePitt.esm` 8,728,496; `Zeta.esm` 4,950,331 — **all 5 DLC masters present**.
  - BSAs (16): `Fallout - Meshes.bsa` 748,571,387; `Fallout - Textures.bsa` 1,120,257,480; `Fallout - Sound.bsa` 855,989,612; `Fallout - Voices.bsa` 775,540,894; `Fallout - MenuVoices.bsa` 1,072,132,103; `Fallout - Misc.bsa` 1,793,843; plus Main+Sounds BSAs for Anchorage (545,219,034 / 35,012,678), BrokenSteel (528,150,080 / 35,527,337), PointLookout (578,858,213 / 33,250,919), ThePitt (647,948,003 / 24,915,213), Zeta (495,761,599 / 52,368,718).

## 2. Bethesda modding tools

Present:
- **GECK** — in the game dir (see §1).
- **FOSE v1.2 beta 2** — in the game dir (see §1).
- **Mod Organizer 2 — 2.5.2** at `D:\Modding\MO2` (ModOrganizer.exe; includes its bundled `loot` component).
- **LOOT — 0.29.1** standalone at `A:\App\Tool\LOOT` (LOOT.exe).
- **Vortex — 2.7.1** (registry; data dirs `A:\Vortex`, `A:\Vortex Staging`).
- **Fluffy Mod Manager** — folder at `A:\App\Tool\Fluffy Mod Manager` (version not read).
- **RTX Remix** toolkit/runtime traces: `D:\apps` has an "RTX Remix" shortcut; game dir carries the runtime (see §1).

Not found (registry Uninstall keys HKLM 64-bit + WOW6432Node + HKCU, and top-level folder sweep):
- FO3Edit / xEdit — not found.
- NifSkope — not found (an `A:\Project\NifTest` project folder exists, but that is a project, not the tool).
- BSA Browser / BSAopt / any BSA extractor — not found.
- FOMM (Fallout Mod Manager) — not found.
- Wrye Flash — not found.

## 3. Engine-level reverse engineering / decompilation tools

Present:
- **Ghidra 12.1.4 PUBLIC** — portable install at `A:\App\Tool\ghidra_12.1.4_PUBLIC` (`ghidraRun.bat` present; `Ghidra\Features\Decompiler` present = the standard bundled Ghidra decompiler; no third-party decompiler add-on identified).
  - Runtime requirement check: Ghidra 12.1 needs a 64-bit JDK 21 — **JDK 21 is present** (`C:\Program Files\Java\jdk-21`; also jdk-17 (17.0.9), jdk-20.0.2, jdk-15, JDK/JRE 1.8). Which JDK Ghidra is configured to use was not launched/verified (read-only pass).
- **WinDbg + cdb** (Debugging Tools for Windows) — present in Windows Kits 10: `C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\windbg.exe` and `x86\windbg.exe` (cdb.exe likewise, both arches).
- **NVIDIA Nsight Systems 2024.5.1** (24.5.1.113) — `C:\Program Files\NVIDIA Corporation\Nsight Systems 2024.5.1`. (Nsight Graphics / Nsight Compute as separate products not identified; registry also carries NVIDIA CUDA VS Integration 12.3 / 12.6, whose "Disassembler" component is nvdisasm — a CUDA tool, not a general RE disassembler.)
- **Shader compilers**: `fxc.exe` and `dxc.exe` present (x64) in all three Windows SDKs: 10.0.19041.0, 10.0.22621.0, 10.0.26100.0 (`C:\Program Files (x86)\Windows Kits\10\bin\<ver>\x64\`).
- **TaskExplorer** — at `A:\App\Tool\TaskExplorer` (third-party process-inspection tool; not Sysinternals).
- **LLVM** — folder at `A:\App\Tool\LLVM` (version not read).
- **7-Zip** — `D:\7-Zip` and via Scoop.

Not found:
- IDA (Free/Pro) — not found, so no Hex-Rays decompiler either (nothing to check for hexrays plugin files).
- Binary Ninja — not found. radare2 / rizin / Cutter — not found. RetDec — not found. Snowman — not found.
- jadx — not found. ILSpy / dnSpy — not found (for completeness; .NET tooling itself exists via VS/mise dotnet).
- x64dbg / x32dbg — not found. Cheat Engine — not found. ReClass — not found.
- Frida — not found in installed programs/folders/mise (pip-level installs were not inventoried).
- API Monitor — not found. Sysinternals Suite (Process Monitor / Process Explorer as Microsoft Sysinternals) — not found.
- PE-bear, CFF Explorer, Detect It Easy (DIE), HxD, 010 Editor, Resource Hacker, Dependencies — none found.
- RenderDoc — not found. PIX — not found. 3D Ripper-type tools — not found.
- NVIDIA Texture Tools — not found. texconv / DirectXTex (standalone) — not found.

Existing RE work products near the game:
- **None.** No `*.i64` / `*.idb` (IDA), no `*.gpr` / `*.gzf` (Ghidra) in the game install dir, and none at the top level of the Fallout-related project folders (`A:\Project\openfo3`, `openfo3-newengine`, `openfo3-reengine`, `OpenFallout3`, `Fallout3-Terminal`) or `D:\Modding`. No Ghidra project directory was found in the locations checked. (Checks were scoped/named-directory only, per the no-recursive-search rule — a project stored deeper or elsewhere would not be seen by this pass.)

## 4. General dev toolchain (one line each)

- Visual Studio Community 2022 — 17.14.19, `D:\Microsoft Visual Studio\2022\Community` (plus VS Installer; Windows SDKs 10.0.19041/22621/26100 with desktop tools + Debuggers).
- Python — 3.9.5 / 3.10.11 / 3.12.4 / 3.13.2 / 3.14.0 (system installers) + mise python + miniconda3 (`A:\App\Program\miniconda3`).
- Git — 2.41.0.3 (`C:\Program Files\Git`); GitHub Desktop 3.3.12 also present.
- CMake — 4.2.0 (`D:\CMake`); ninja folder at `D:\ninja`.
- mise installs (`C:\Users\metal\AppData\Local\mise\installs`; `mise` itself cannot run from session-0 SSH, so this is the installs dir listing): bun, deno, dotnet, gh, go, node, opencode (+ github-anomalyco-opencode), pnpm, python, **rust**, tinygo, **zig**. Scoop apps: 7zip, ffmpeg only.
- Blender — a registry entry named "Blender" exists but with no version/InstallLocation, and no blender binary was located in the standard folders checked (not in Program Files, not a Steam app in either library) — treat as **not confirmed installed**. No Blender NIF plugin could be checked as a result.

## 5. OpenFallout3 repo (light pass — sofia-gros/OpenFallout3)

- What it is (README): an open-source project to **re-implement the Fallout 3 engine (Gamebryo 2.6) from scratch in Rust**, OpenMW-style — it reads the original binary formats directly (`Fallout3.esm`, `*.bsa`, `*.nif`, `*.kf`) and rebuilds rendering (wgpu), skeletal skinning, Havok-physics behaviour, character controller etc. on modern APIs. MIT license; badges claim Rust 1.80+, wgpu, Rapier3D, "Tests 67/67 Passing".
- Stack: Rust workspace. Top level: `Cargo.toml`, `AGENTS.md`, `ARCHITECTURE.md`, `CLAUDE.md`, `README.md` / `README.en.md`, `docs\`, `knowledge\`, `tests\`, and `crates\` with 11 crates: fo3_bsa, fo3_esm, fo3_gamebryo_core, fo3_navigation, fo3_nif, fo3_physics, fo3_render, fo3_script, fo3_testbed, fo3_vfs, fo3_viewer.
- README completeness claims (claims, not verified here): ESM streaming scan with "complete deserialization" of CELL/REFR/LAND/STAT/DOOR/LIGHT/NPC_/ARMO/HAIR/LVLI records; LVLI recursive resolution; BSA v104 hash lookup + zlib streaming; NIF v20.2.0.7 "complete block parsing" for the listed Ni*/bhk* block types.
- Activity: created 2026-09-06; **last commit 2026-09-24** (`58cfc508`, "feat: implement Fallout 3 script record parsing, viewer components, and game logic systems"). **Open issues: 0.**
- Local clones also exist on the PC: `A:\Project\OpenFallout3`, plus sibling experiments `A:\Project\openfo3`, `openfo3-newengine`, `openfo3-reengine`, `Fallout3-Terminal`.

## 6. Gaps — what Fallout 3 RE work would obviously still need

1. **A debugger for a 32-bit target**: Fallout3.exe is 32-bit. WinDbg/cdb (x86 + x64) are present, so this is covered on paper — but the friendlier RE debuggers (x64dbg/x32dbg) are absent.
2. **PE inspection utilities are all absent** (PE-bear / CFF Explorer / DIE / HxD / Resource Hacker): import/export inspection, section analysis and hex editing of Fallout3.exe currently have no dedicated tool; Ghidra covers analysis but not quick PE triage/hex edits.
3. **xEdit (FO3Edit) is absent** — the standard tool for cross-checking ESM record structures against the game's data while reverse-engineering formats; GECK alone is a weaker reference. NifSkope (NIF visual reference) and a BSA extractor are likewise absent, which slows verification of the port's parsers against ground truth.
4. **No graphics-capture RE tool** (RenderDoc / PIX / Nsight Graphics): D3D9 behaviour of the original engine (shader/material semantics) can only be inferred statically; Nsight Systems covers profiling only.
5. **No dynamic-instrumentation** (Frida) and **no Sysinternals** (ProcMon for file/registry access tracing of the original exe) — both are common when tracing how the original engine loads data.
6. **Ghidra is installed but has never been run against this game** (no project/database artifacts anywhere checked) — RE starts from zero: no existing Fallout3.exe database, no prior function maps.
7. Blender's presence is unconfirmed (see §4), so the NIF art-pipeline side is currently unverifiable.
