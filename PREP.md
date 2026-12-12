# OpenFallout3 — Preparation Record (PREP)

Prepared 2026-12-04 (overnight run, owner asleep; PC used windowless throughout).

## GOAL (owner's definition, 2026-12-04)

**100% complete match with the original Fallout 3 = identical behaviour at
source-code level** — the same 100%-port standard as the owner's
Horizon/Sunrise work. Not "runs the game approximately": every behaviour of
the original engine is to be reproduced faithfully, verified against the
original binary and its data.

## Roadmap (owner's procedure, 2026-12-04 02:20)

| # | Step | Status |
|---|------|--------|
| 1 | Download the necessary tools | **DONE** (this record, Part 1) |
| 2 | Create the working folder in `A:\Project\` | **DONE** (`A:\Project\openfo3-re`, Part 2) |
| 3 | Analyse Fallout3.exe (Ghidra) | **DONE** — exit 0, 49,356 functions (Part 2) |
| 4 | Find the canonical repo and bring it up to date | **DONE — identified; already at origin HEAD; local staged changeset left untouched** (Part 4) |
| 5 | Full comparison: repo code vs analysis results — what exists, what is missing, completely | NEXT PHASE |
| 6 | Summarize how to proceed | NEXT PHASE |
| 7 | Execute the complete port | NEXT PHASE |

Base facts (from SETUP-CHECK.md): game = Fallout 3 GOTY (Steam appid 22370,
buildid 14365463), `Fallout3.exe` v1.7.0.3, 32-bit, at
`A:\SteamLibrary\steamapps\common\Fallout 3 goty`. Steam originals are never
modified or analysed in place — all work uses the copies in
`A:\Project\openfo3-re\bin\`.

---

## Part 1 — Tools

Installed this run into `A:\App\Tool\<tool>\` (portable/official builds only,
matching the existing Ghidra layout). All verified present on disk after
install; versions from the binaries' version resources or the tool itself.

| Tool | Version | Path | Purpose in this project |
|------|---------|------|-------------------------|
| Ghidra (pre-existing) | 12.1.4 PUBLIC | `A:\App\Tool\ghidra_12.1.4_PUBLIC` | Main static analysis + decompilation of Fallout3.exe; project lives in `A:\Project\openfo3-re\ghidra` |
| Detect It Easy (DIE) | 4.0.0 | `A:\App\Tool\DIE\die.exe` (GUI), `diec.exe` (console) | PE triage: compiler/packer/entropy scan of the exe and its DLLs |
| PE-bear | 0.7.2 (Qt6, x64) | `A:\App\Tool\PE-bear\PE-bear.exe` | PE structure inspection/editing: imports, exports, sections, resources |
| ImHex | 1.38.1 (portable x86_64) | `A:\App\Tool\ImHex\imhex-gui.exe` / `imhex.exe` | Hex editing + pattern language for ESM/BSA/NIF binary formats and exe inspection (no version resource in the exe; version is the release tag) |
| x64dbg snapshot | snapshot 2026-05-27 (commit 9c8ca1ca) | `A:\App\Tool\x64dbg\release\x32\x32dbg.exe` (32-bit target), `release\x64\x64dbg.exe` | Interactive debugging of the original 32-bit exe — x32dbg is the one that matters here |
| Process Monitor | 4.13 | `A:\App\Tool\ProcessMonitor\Procmon64.exe` | Trace the original's file/registry access (data-load order, INI/plugin reads) |
| Process Explorer | 17.21 | `A:\App\Tool\ProcessExplorer\procexp64.exe` | Inspect the running original: loaded modules, handles, threads |
| Frida (frida-tools) | 17.30.1 | venv `A:\App\Tool\frida-venv\Scripts\frida.exe` (Python 3.13.2 venv) | Dynamic instrumentation: hook functions inside the running original to observe behaviour ground truth |
| RenderDoc | 1.47 | `A:\App\Tool\RenderDoc\RenderDoc_1.47_64\qrenderdoc.exe`, `renderdoccmd.exe` | D3D9 frame capture of the original engine — shader/material/render-state ground truth |
| xEdit (FO3Edit) | 4.1.5f | `A:\App\Tool\xEdit\xFOEdit.exe` (the FO3/FO4/NV editor in 4.1.5 naming; `xTESEdit.exe`, `xSFEdit.exe`, `BSArch.exe` also present) | ESM record-structure ground truth to cross-check the port's `fo3_esm` parser |
| NifSkope | 2.0.dev7 (build 2018-02-22, x64 — newest official GitHub release) | `A:\App\Tool\NifSkope\NifSkope_2_0_2018-02-22-x64\NifSkope.exe` | NIF visual ground truth to cross-check the port's `fo3_nif` parser/renderer |
| BSA Browser | v1.13.1-17-gcfbdd47 (portable; newest release — all releases are pre-release) | `A:\App\Tool\BSA Browser\BSA Browser Portable\BSA Browser.exe` (+ `bsab.exe` CLI) | BSA archive browsing/extraction ground truth to cross-check the port's `fo3_bsa` |

Download sources: each project's own GitHub releases (horsicq/DIE-engine,
hasherezade/pe-bear, WerWolv/ImHex, x64dbg/x64dbg, TES5Edit/TES5Edit,
niftools/nifskope, AlexxEG/BSA_Browser), Microsoft Sysinternals official
zips (ProcessMonitor.zip / ProcessExplorer.zip), renderdoc.org official
stable build (RenderDoc_1.47_64.zip), PyPI for frida-tools. Downloaded
archives are kept in `A:\Project\openfo3-re\staging\downloads\`; install log:
`A:\Project\openfo3-re\staging\install-tools.log`.

### Deferred / excluded

- **Cheat Engine — DEFERRED.** Its official GitHub releases carry **no
  binary assets** (7.5 release = source only), and the official site's
  installer is the adware-bundling web installer, which must not be run.
  Revisit only if a clean official binary route appears.
- **IDA Free / Binary Ninja — EXCLUDED by owner decision (2026-12-04).**
  Registration-required tools are not used at all in this project. Not an
  owner-action item; the plan relies on Ghidra as the decompiler.

---

## Part 2 — RE workspace and first analysis

Workspace: `A:\Project\openfo3-re\`

```
bin\      working copies (see below)
ghidra\   Ghidra project home (project "fallout3")
notes\    analysis notes (empty, ready)
staging\  logs, scripts, downloaded archives
```

`bin\` contents — copies from the game dir (Steam originals untouched);
`Fallout3.exe` copy verified byte-identical by SHA-256
`03CF5ADA02FCF789FCF4639E05127D545FF3F69363B926709B8F0C3F8AD29107`:

- `Fallout3.exe` (15,038,976 B, v1.7.0.3)
- Sibling DLLs: `atimgpud.dll`, `binkw32.dll`, `d3d9.dll` (RTX Remix
  runtime shim that sits in the game dir), `steam_api.dll`,
  `libvorbis.dll`, `libvorbisfile.dll`
- FOSE DLLs: `fose_1_0.dll` … `fose_1_7.dll`, `fose_1_7ng.dll`,
  `fose_editor_1_1.dll`, `fose_editor_1_5.dll`

### Ghidra analysis of Fallout3.exe

<!-- GHIDRA-RESULTS -->
**Status: COMPLETE — analysis succeeded, exit code 0.**
`analyzeHeadless` (Ghidra 12.1.4, JDK 21, default x86 PE loader + default
analyzer set), run detached/windowless against the working copy in
`bin\`. Started 2026-12-04 02:18:55 JST, finished ≈02:44 JST (~25 min
wall clock). Log: `A:\Project\openfo3-re\staging\ghidra-analysis.log`
("Analysis succeeded" / "Save succeeded" / "Import succeeded").

Fallout3.exe results (post-analysis script `CountFuncs.java`):

- **Functions identified: 49,356** (the script's `isExternal()` probe
  returned 0 — imported APIs are carried inside that total as thunk
  functions rather than as separate external Function entries)
- Mapped memory size: 16,156,572 bytes; image range 0x00400000–0xFFDFFFFF
  (includes the external/import address blocks)
- Language: `x86:LE:32:default`, compiler spec: `windows`
- The PDB analyzer warned that no PDB exists for this binary — expected:
  the Steam build ships no symbols, so all names are analysis-derived.
- Project `fallout3` saved in `A:\Project\openfo3-re\ghidra\`
  (`fallout3.gpr`); the whole `ghidra\` folder (both projects) is
  292,440,871 bytes.

Bonus imports into the same project (after the main run, no analysis):
`fose_1_7.dll` — import succeeded (exit 0), so the FOSE runtime sits next
to the exe in the project for cross-reference work.

Side project `launcher` (Fallout3Launcher.exe, own project so it could
run in parallel without touching the main one): **complete, exit 0 —
643 functions**, mapped memory 1,601,444 bytes, same language/compiler
specs. Log: `A:\Project\openfo3-re\staging\ghidra-launcher.log`.

#### Analysis progress trail (owner instruction 2026-12-04 02:22 — parallel, watchable)

- **02:18–02:20** — Part 1 tool installs ran in their own detached session
  (PID 8508), **in parallel** with the analysis, not serialized behind it.
- **~02:19** — Fallout3.exe headless analysis launched DETACHED
  (windowless, Win32_Process.Create; wrapper PID 34524) as soon as the
  working copy was staged and SHA-256-verified. Ghidra's decompiler task
  pool sizes itself to the CPU (Ryzen 7 2700, 8c/16t); the bulk
  auto-analysis chain is single-file sequential by Ghidra's design, so the
  run was left as launched rather than restarted (a restart would have
  discarded ~10 min of analysis for no thread-count gain).
- **~02:21** — Log shows import complete and analyzers running (PDB
  analyzer warning about the absent PDB is expected — no symbols ship with
  the Steam build; a DecompileCallback warning appears during switch
  analysis).
- **~02:26** — Side target added per the same instruction, in its OWN
  project so it cannot corrupt or lock the main one:
  `Fallout3Launcher.exe` (copied to `bin\`), project `launcher`, JVM heap
  capped at 2 GiB so it cannot starve the main run; log:
  `A:\Project\openfo3-re\staging\ghidra-launcher.log`.
- **~02:26** — Launcher side analysis COMPLETE (exit 0, 643 functions).
  Main run verified alive and working meanwhile (CPU time climbing,
  1.4→1.7 GiB working set; its log simply stays quiet during long
  analyzer phases — progress is real, not a stall).
- **≈02:44** — Main Fallout3.exe analysis COMPLETE (exit 0;
  49,356 functions — see results above). FOSE `fose_1_7.dll` then
  imported into the same project without analysis (exit 0).

#### D: drive audit (owner instruction 2026-12-04 02:23 — D: is the slow HDD)

`D:\` top level and `D:\Modding` audited for analysis tooling. **No
portable RE tool needed moving** — every analysis tool installed this run
went to `A:\App\Tool` (NVMe) directly, and Ghidra was already on A:.
D:-resident items and their dispositions:

| Item on D: | Kind | Disposition |
|------------|------|-------------|
| `D:\Microsoft Visual Studio\2022\Community` (VS 2022 17.14.19, incl. its debugger) | registry-installed | **Left in place** — blind-moving breaks the installation. Recorded as "on D:; would need a reinstall-to-A: decision" (nothing in steps 1–4 depends on it) |
| `D:\CMake` (4.2.0) | installed | Left in place (same reason; build tool, not an analysis binary) |
| `D:\7-Zip` | installed | Left in place (used from D: for this run's extractions; works fine) |
| `D:\Modding\MO2` (Mod Organizer 2 2.5.2) | portable program **with mod data/profiles inside the same folder** | **Left in place** — moving the folder would move/disturb mod archives and profiles, which are out of bounds; MO2 is a mod manager, not an analysis tool for this project |
| `D:\ninja`, `D:\zig`, `D:\cuda`, `D:\java` | build toolchains | Noted only — not RE/analysis tools, out of scope for the move rule |

No decompiler/disassembler/debugger binary lives on D: (WinDbg is on C:,
Ghidra + everything installed this run are on A:).

---

## Part 4 — Repository: canonical tree identification

Checked the remotes of every git tree in `A:\Project` related to this
project (2026-12-04):

| Folder | Git? | Remote | Branch / HEAD | Working tree |
|--------|------|--------|---------------|--------------|
| `A:\Project\OpenFallout3` | yes | **origin = https://github.com/sofia-gros/OpenFallout3.git** | `main` @ `58cfc508` (2026-09-24) | **DIRTY — staged uncommitted changeset (below)** |
| `A:\Project\openfo3-newengine` | **no `.git`** (none at top level or in any top-level subfolder) | — | — (loose C# tree: `OpenFO3.sln`, `src\`, `tests\`, scratch dirs) | n/a |
| `A:\Project\openfo3-reengine` | yes | origin = https://github.com/sofia-gros/openfo3-reengine.git (**a different repo**) | `master` @ `aa4285f3` (2026-07-02) | dirty — 69 entries |
| `A:\Project\openfo3` | no | — | — (only `.gitignore` + `analysis\` notes folder) | n/a |

**Conclusion:** the canonical clone of `sofia-gros/OpenFallout3` is
**`A:\Project\OpenFallout3`** — not `openfo3-newengine` (that folder is not a
git repository at all, so there is nothing to fetch or fast-forward there;
it is a separate C# experiment tree).

**Update status:** after a (non-destructive) `git fetch origin`,
`main` == `origin/main` == `58cfc5080c07e96887564819a1a63f4c2169377c`,
ahead/behind **0 / 0** — the clone is already at the latest origin state;
no fast-forward was needed or performed.

**Left untouched, exactly as found** (per instruction: dirty tree = do not
clobber): a fully **staged** changeset of 20 files, +772 / −113, nothing
unstaged, no untracked files in the count:

- Modified (staged): `crates/fo3_esm/src/records/npc.rs`,
  `crates/fo3_esm/src/types.rs`, `crates/fo3_render/src/mesh.rs`,
  `crates/fo3_render/src/scene/actor.rs`, `crates/fo3_script/src/ast_vm.rs`,
  `crates/fo3_script/src/conditions.rs`, `crates/fo3_script/src/opcodes.rs`,
  `crates/fo3_script/src/vm.rs`, `crates/fo3_viewer/src/action/interact.rs`,
  `crates/fo3_viewer/src/ai.rs`, `crates/fo3_viewer/src/app/handler.rs`,
  `crates/fo3_viewer/src/app/init.rs`, `crates/fo3_viewer/src/app/mod.rs`,
  `crates/fo3_viewer/src/app/state.rs`, `crates/fo3_viewer/src/app/update.rs`,
  `crates/fo3_viewer/src/audio.rs`, `crates/fo3_viewer/src/controller.rs`,
  `crates/fo3_viewer/src/main.rs`, `tests/e2e_game_test.py`
- Added (staged): `docs/development_milestones.md` (+479 lines)

Whoever owns this changeset should commit or stash it before step 5 work
starts in this tree; nothing in it was altered by this preparation run.

---

## Ready-to-start checklist

In place now:

- [x] Full RE toolset installed and verified (Part 1) — static (Ghidra, DIE,
      PE-bear, ImHex), dynamic (x32dbg, Frida, ProcMon/ProcExp), graphics
      (RenderDoc), and format ground truth (xEdit, NifSkope, BSA Browser)
- [x] RE workspace `A:\Project\openfo3-re` with verified working copies of
      the exe + all sibling/FOSE DLLs
- [x] Ghidra project `fallout3` with completed auto-analysis of
      Fallout3.exe (49,356 functions; plus the `launcher` side project
      and a no-analysis FOSE DLL import)
- [x] Canonical repo identified (`A:\Project\OpenFallout3`) and confirmed
      at latest origin commit
- [x] Roadmap steps 5–7 recorded above

Still open (not blocking step 5):

- The staged uncommitted changeset in `A:\Project\OpenFallout3` (20 files)
  needs an owner decision: commit, stash, or discard.
- Cheat Engine: deferred (no clean official binary route — see Part 1).
- IDA Free / Binary Ninja: excluded by owner decision — not used.

### Opening the Ghidra project later (GUI)

1. Launch `A:\App\Tool\ghidra_12.1.4_PUBLIC\ghidraRun.bat` (JDK 21 at
   `C:\Program Files\Java\jdk-21` is what the headless run used).
2. File → Open Project → `A:\Project\openfo3-re\ghidra\fallout3.gpr`.
3. Double-click `Fallout3.exe` in the project tree to open it in
   CodeBrowser with the completed analysis.
