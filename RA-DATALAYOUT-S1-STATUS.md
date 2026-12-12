# RA-DATALAYOUT-S1 — independent re-audit STATUS (READ-ONLY) — FINAL

Lane: RA-DATALAYOUT-S1 (VM only, PC untouched — owner gaming ban respected).
Target: S2-DATALAYOUT-S1-DRAFT commits dc216cc + 1fa1266, branch `datalayout-s1-draft`,
worktree ~/workspace/openfallout3/step2-scratch-datalayout-s1-draft/work.
Canon exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe — MD5 verified by this lane:
`cca1519163124089e768cfe336c416a5` ✓ (all 5 exe copies on disk share this MD5).
Scratch: ~/workspace/openfallout3/ra-datalayout-s1/ (own extractor `my_extract.py`,
`my_census.json`, `attributed2.json`, `s028_mine.json`, mutation clone `mutclone/`).
No code/ledger/draft files were modified by this lane.

## Headline verdict

**The port landing is correct; the draft's census headline is wrong.**
Independently re-derived from the binary (whole-.text E8 call-site scan +
backward decode — a different method from the draft's per-function forward
scan), the true DL-INI census is **343 elements (S025 140 + S028 17 + G036
186), not 345 (142+17+186)**. Against that true census the committed port
data diffs **19 before → 0 after**, exactly as claimed numerically — but the
S025 count is the ledger's original **140 (83/11/46)**, and the draft's
"census correction" to 142 is an artefact of its own extractor overrunning
two thunk bodies into neighbouring twin-file functions (see Claim 2).

## Per-row verdicts (19 rows)

| Row | Item | Verdict | Evidence (independently reproduced from the binary) |
|---|---|---|---|
| S028:529 | sIntroMovie:General | PASS | func 0xcf3f20, 1 registration, default "" — port corrected from "Fallout INTRO Vsk.bik" ✓ |
| S028:530 | iDebugTextTopBottomOffset:Display | PASS | func 0xcf4e90, default 10 — port corrected from "20" ✓ |
| S028:531 | sUnessentialFileCacheList:General | PASS | func 0xcf4620, default "Data\Fallout - Meshes.bsa, Data\Fallout - Textures.bsa" — port corrected from the 8-entry list ✓ |
| S028:532 | uTerrainTextureFadeTime:TerrainManager | PASS | func 0xce61f0, default 1000 — was missing in port, added ✓ |
| S028:533 | iConsoleLineSpacing:Menu | PASS | func 0xce6f50, default 35 — added ✓ |
| S028:534 | sCharGenQuest:General | PASS | func 0xce9bb0, default "00014E85" — port corrected from "0001f388" ✓ |
| S028:535 | sSaveGameSafeMarkerID:SaveGame | PASS | func 0xcf3280, default "32D4" — added ✓ |
| S028:536 | sMainMenuMovieIntro:General | PASS | func 0xcf3f00, default "" — already correct in BASE, unchanged ✓ |
| S028:537 | sStartingWorld:General | PASS | func 0xcf47e0, default "" — already correct ✓ |
| S028:538 | sStartingCellX:General | PASS | func 0xcf4800, default "" — already correct ✓ |
| S028:539 | sDirectoryName:CameraPath | PASS | func 0xcf4980, default "TestCameraPath" — already correct ✓ |
| S028:540 | sCopyProtectionMessage:CopyProtectionStrings | PASS | func 0xcf4ce0, default "Unable to find a CD-ROM/DVD drive on this computer." — already correct ✓ |
| S028:541 | sDebugText:Display | PASS | func 0xcf4e50, default "VATS" — added ✓ |
| S028:542 | iActorsDismemberedPerFrame:GamePlay | PASS | func 0xcf8b60, default 2 — added ✓ |
| S028:543 | sTrackProgressPath:GamePlay | PASS | func 0xcf8be0, default "\\vault2\Fallout\LevelData\" — added ✓ |
| S028:544 | iJoystickLookUpDown:Controls | PASS | func 0xcf8e10, default 6 — added ✓ |
| S028:545 | iXenonMenuStickDeadZone:Controls | PASS | func 0xce69e0, default 20000 — name + default both added ✓ |
| S025:820 | 140 named registrations of f3blk_00c80000_o2.cpp | **FAIL (draft claim)** | True census is **140 (ctor_a 83 / ctor_b 11 / ctor_c 46)** — the ledger was right. The draft's 142 adds 2 registrations that do not belong to this file/row (exact elements + binary evidence under Claim 2). All 140 true elements were independently reproduced and the port matches them 0-diff after the draft; the 1 before-diff (uExterior Cell Buffer 36→1) is real. FAIL is for the draft's census claim and its generated census test pinning 159 (=142+17) registrations instead of 157. |
| G036:407 | 186 extern (object, char-data) strings of f006_0.cpp | PASS | My 186 strings, read at the ledger-listed char VAs, are byte-identical (ordered) to the draft's canon_g036_strings.txt and all 186 are present in the prior audit extraction (audit/rdata-f006_0-strings.txt). Port after draft contains all 186 names; the 5 previously missing (bCreate Maps Enable:General, iLocation X:Display, iLocation Y:Display, bDynamicWindowReflections:Display, bBackground Mouse:Controls) confirmed missing in BASE and present after ✓ |

## Claim-by-claim verdicts

### Claim 1 (345 elements, diffs 19 → 0) — FAIL on the count, PASS on the diffs
- My independent extraction found **338** call sites to the three ctors
  (0x43b7f0 ×271, 0x491570 ×21, 0x5752c0 ×46) in the whole `.text`, zero
  anomalies. Attributing each call to its *true* containing function
  (boundaries from the CRT initializer table + the canon decomp function
  sets of all files) gives S025 = **140**, not 142.
- Element diff of my true census (140+17+186 = **343**) vs the port:
  BASE (da77641) = **19 problems**, element-for-element identical to the
  draft's before-list; after the draft commits = **0 problems**.
- So "19 → 0" is real, but "345 elements" and "S025 142" are not.

### Claim 2 (census correction; ledger rows mislabelled as thunks) — FAIL, inverted
The ledger rows are **correctly** labelled; no ledger repair is needed for
them. Binary evidence:
- `0x00c8be40` body is exactly `mov ecx, 0x106ea04; jmp 0x8a8440` (10 bytes,
  int3-padded) — a thunk, as ledger-S025.tsv:302 states
  (`?FUN_00c8be40@Thunk_00c8be40@@YAXXZ`, trace `CALL
  DAT_0106ea04.FUN_008a8440()`). The uGridsToLoad:General registration
  (push 5; push name@0xdc0b80; mov ecx, 0x106e9c8; call 0x43b7f0) lives in
  the **next** function, **FUN_00c8be50**, defined in
  `src/f3twins/small_11060551_00.cpp:322` — not in f3blk_00c80000_o2.cpp.
- `0x00c8c520` body is exactly `mov ecx, 0x106f625; jmp 0x8a8440` — a thunk,
  as ledger-S025.tsv:305 states. The iAdapter:Display registration
  (push 0; push name@0xdc182c; mov ecx, 0x106f8b0; call 0x491570) lives in
  **FUN_00c8c530**, a function of `src/f3twins/f006_0.cpp` (defined there;
  itself rowed at **ledger-G036.tsv:233**).
- Mechanism: the draft extractor scanned each ledger function forward to
  its first `ret`, bounded only by the next *ledger* VA. Thunk bodies have
  no `ret`, so the scan overran into the neighbouring twin-file init
  function and harvested its registration under the thunk's name — the
  exact failure mode the draft STATUS itself describes for unbounded
  scans, one step removed.
- **Ledger coordinates asked for by the brief** (for repair round 9):
  there are **no mislabelled ledger rows to repair**. The two rows the
  draft impugned are `audit/chunks/ledger-S025.tsv:302` (key
  uGridsToLoad:General, func 0x00c8be40) and
  `audit/chunks/ledger-S025.tsv:305` (key iAdapter:Display, func
  0x00c8c520); both are accurate. The repair belongs on the draft side:
  its extractor census, the generated census test (159 pins), and the
  STATUS's census-correction paragraph. Both phantom elements are
  nevertheless *correct values* (uGridsToLoad default 5, iAdapter default
  0 — both present and correct in the port), so no port data is harmed;
  they are simply owned by other files/rows (G036 family), not S025:820.

### Claim 3 (computed default uExterior Cell Buffer = 1) — PASS on value & order, with a provenance correction
- Formula verified from the binary at func 0x00c85c80:
  `mov eax, [0x106e9cc]; lea ecx, [eax+2]; imul ecx, eax; add ecx, 1;
  push ecx; push 0xdb901c ("uExterior Cell Buffer:General");
  mov ecx, 0x106cb6c; call 0x43b7f0` → default = (v+2)·v+1 over the
  uGridsToLoad value field 0x106e9cc (= object 0x106e9c8 + 4) ✓.
- Slot 0xd9ba28 in `.rdata` contains 0x00c85c80 (this initializer) ✓.
- The value field 0x106e9cc is in `.data` at delta 0x1289cc ≥ raw size
  0x126800 → zero-fill BSS ✓, so v = 0 unless the uGridsToLoad initializer
  ran first.
- Correction: slot **0xd9c50c contains 0x00c8be40 — the thunk**, not the
  registration function. The actual uGridsToLoad initializer
  FUN_00c8be50's slot is **0xd9c510**. Either way it runs *after*
  0xd9ba28, so v = 0 and the registered default is **1** ✓ (the draft's
  conclusion is right; its slot citation is off by one slot because it
  mistook the thunk for the initializer).

### Claim 4 (5 corrected + 8 added defaults, 6 added names) — PASS, all 19 items
Every item was reproduced from the binary by my own extraction and the
before/after port states were re-diffed independently (BASE da77641 vs
after 1fa1266): the 19 before-problems are exactly the draft's list —
5 corrected defaults (sCharGenQuest "0001f388"→"00014E85",
sUnessentialFileCacheList 8-entry list→"Data\Fallout - Meshes.bsa,
Data\Fallout - Textures.bsa", uExterior Cell Buffer "36"→"1", sIntroMovie
"Fallout INTRO Vsk.bik"→"", iDebugTextTopBottomOffset "20"→"10"),
8 added defaults (uTerrainTextureFadeTime 1000, iConsoleLineSpacing 35,
sSaveGameSafeMarkerID "32D4", sDebugText "VATS",
iActorsDismemberedPerFrame 2, sTrackProgressPath
"\\vault2\Fallout\LevelData\", iJoystickLookUpDown 6,
iXenonMenuStickDeadZone 20000), 6 added registry names (bCreate Maps
Enable:General; bDynamicWindowReflections:Display, iLocation X:Display,
iLocation Y:Display; bBackground Mouse:Controls,
iXenonMenuStickDeadZone:Controls). After-state: 0 diffs.

### Claim 5 (reproducibility) — PASS
Re-ran the committed extract_ini.py (only OUT_DIR redirected to my
scratch; no other change): all five outputs (canon_s025_registrations.tsv,
canon_s028_registrations.tsv, canon_g036_strings.txt, canon_census.json,
extraction_anomalies.txt) are **byte-identical** to the committed copies.
(Reproducibility holds; it reproduces the census flaw of Claim 2 as well.)

### Claim 6 (census-test independence) — PASS with a coverage caveat
- gen_census_test.py builds the test literals from canon_census.json (the
  extractor's binary-derived census), not from ini_registry.rs; the test
  checks them through the crate's own `referenced_by_binary` /
  `default_value` lookups plus an exact-pair `INI_REGISTRY.contains`.
- Mutation proof (in my own local clone, draft untouched): changing one
  port default ("00014E85"→"0001DEAD" for sCharGenQuest) makes
  `registered_defaults_match_canon_census` FAIL (2 passed, 1 failed);
  unmutated it passes 3/3. The test genuinely catches a wrong default.
- Caveat: the pinned census is the draft's 159 registrations (142+17), so
  the test also pins the 2 phantom twin-file registrations. Their values
  are correct, so the test is sound but its S025 provenance/count is
  wrong (should be 157 pins for the 19 rows' true scope).
- Also re-run in my clone: `cargo test -p fo3_ui --lib` = **450 passed,
  0 failed**, matching the draft's verification claim.

## Bottom line for the parent
- 18 of 19 rows PASS outright. S025:820 FAILS as *claimed* (142) but its
  true 140 elements are all correctly landed in the port (0 diffs).
- Nothing in the port data needs changing. What needs fixing in a repair
  round: the draft lane's census narrative (345→343, 142→140), the
  extractor's thunk-overrun (bound scans by true function boundaries —
  e.g. stop at a `jmp` out of a thunk / at the next XCU-or-decomp
  function start, not the next ledger VA), the generated census test's
  pin count (159→157), and the Claim-3 slot citation (0xd9c50c→0xd9c510).
- No ledger repair is owed for ledger-S025.tsv:302 / :305 — both thunk
  labels are correct.
