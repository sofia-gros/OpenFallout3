# S2-RA-F3BLK-CA-54 status — READ-ONLY re-audit of F3BLK-CA slice 54

- Lane: S2-RA-F3BLK-CA-54, VM-side read-only re-audit. Start 2026-12-05 14:12 JST. READ-ONLY: no code/ledger edits, no commits. Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca-54/.

## Commit / fetch proof
- PC HEAD == 6c9f9c570abc5acc474dab557e5f30393abb51af; `git log -1 --format=%P` == 1fa95135fe3e877c58d22fb0b0d47e92208b86ba (CA-53, parent CONFIRMED); tree clean (empty porcelain).
- `git diff --stat parent..commit` = exactly 2 files (crates/fo3_ui/src/lib.rs, crates/fo3_ui/src/setting_collection.rs), 300 insertions / 5 deletions — matches lane claim.
- Fetched via per-file `git show` over ssh-pc.sh, CRLF-normalized SHA-256: setting_collection.rs (54) e26254576c660201db68dba8bb9630dda7d5f5516ab05fc0dda4e9ff8f62a636 and lib.rs (54) cc0eb93b9d4418a60ee37ef77a228ea0fce41167fa7040e3fc571049d2f44337 — both equal the lane's recorded hashes. Parent files equal the CA-53 RA record (setting_collection.rs 365f1b0df31f88fcbcfadf6d4086c84ed4912c20c893c8e8d8dcd64c265f46ab, lib.rs caf1d3e52f7c951b2c22a02eeaa502ee57697796f98f00cd08a3c877c9468ba7).
- lib.rs diff = ONLY the export-list line gaining `FIFTY_FOURTH_BLOCK_SETTINGS` (direct lib53↔lib54 diff = 1 −/+ line pair). setting_collection.rs removed lines (5) = only count lines (header doc 1,325/53 blocks, export-list re-wrap, `[fn(); 1325]`, `registered_count(), 1325`) — insertions otherwise pure.

## Exe audit (independent; exe arbitrates)
- VM exe MD5 re-verified: cca1519163124089e768cfe336c416a5.
- All 25 initializers (ledger true entries 0x00cbf310…0x00cbfc10): ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; chain instruction at entry+0x20 present (chain_ok all True).
- Per row: object VA from initializer push == thunk `mov ecx` (thunk_ok all True; thunk jmp target 0x00403170); 12-byte record vtable word == 0x00db3a94 for all 25; name string read from .rdata via record @+8, byte-exact vs committed entry for all 25; value bits @+4 byte-exact for all 25. No stride-computed VAs used (push/thunk only).
- Ledger DAT labels (prose field): all 25 agree with the exe push/thunk object VAs — NO ledger-vs-exe discrepancy this slice (contrast CA-53 line 1314).
- Excluded forwarding thunk 0x00ca74f0: NOT among the 25 thunks (thunks run 0x00d8fe30…0x00d8ffb0), and zero hits in added code lines.
- Skeleton seams (RA-settled, spot re-verified only): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register), 0x00402ba0]; destructor 0x00403170 gate instruction at 0x004031ce = `cmp byte ptr [esi], 0x53` present.
- Frontier spot-check (not implemented, for CA-55): ledger line 1353 true entry 0x00cbfc70, fDiffMultXPVE, object 0x00f623b4, bits 0x3f000000 (f32 0.5), thunk 0x00d8ffc0, vtable 0x00db3a94 — matches the lane's CA-55 tail enumeration exactly.

## RA type split (counted from exe evidence, independently)
- **20 f32 + 5 i32 + 0 string-pointer** — IDENTICAL to the lane's claimed split. No prose-split error this slice.
  - f32 (20): all f-prefixed rows; bits decode as the f32 values in the lane table (independently re-read).
  - i32 (5): iMaxCharacterLevel bits 0x00000014 (20), iXPBase 0x000000c8 (200), iXPBumpBase 0x00000064 (100), iLevelUpSkillPointsBase 0x00000007 (7), iLevelUpSkillPointsInterval 0x00000002 (2) — all small integers, none a plausible .rdata pointer or f32 encoding of the canon value.
  - string-pointer (0): no s/S-prefixed row exists in this slice; no row's bits point into .rdata as a name string.

## Prefix / totals / gate
- CA-53 prefix: the 1,325 statics of the parent commit are byte-identical (parsed static list equality) to the first 1,325 of the CA-54 file; distinct names in CA-54 file = 1,350 (no duplicates).
- Totals: statics = 1,350; `initializers: [fn(); 1350]` with 1,350 entries; `registered_count(), 1350` expectation present; header counts 1,350 / 54 blocks. Matches lane claim.
- 0x53 gate judgement: tail first bytes are only {f, i}. NO row name starts with 'S' (0x53) and none starts with 's' (0x73) either, so the destructor gate at 0x004031ce does NOT fire for any of the 25 rows; no gate-related defect. PASS.
- Namesake watch: NONE of the 25 names appears in fo3_ui settings.rs (STATIC_FLOAT_DEFAULTS / STATIC_INT_DEFAULTS checked) — no namesake judgement needed this slice.
- Test block: fifty_fourth_block test's 25 (name, bits) pairs all match exe rows.

## Naming grep over added lines (300)
- FUN_ / DAT_ / Cls_ / GlobalObjectO2: ZERO hits. Canon-address patterns (0x00…… / 0x0………) in added lines: ZERO hits. ca74f0: ZERO hits. Shape matches predecessors' accepted form.

## Per-row verdicts (ledger line — name — verdict)
1328 fPlayerDetectActorValue PASS · 1329 fMoveOneCrippledLegSpeedMult PASS · 1330 fMoveTwoCrippledLegsSpeedMult PASS · 1331 fSkillUseExp PASS · 1332 fSkillUseFactor PASS · 1333 fImpactShaderMaxDistance PASS · 1334 fImpactShaderMinMagnitude PASS · 1335 fImpactShaderMaxMagnitude PASS · 1336 fHealingRateSleepingBase PASS · 1337 fHealingRateSleepingMult PASS · 1338 iMaxCharacterLevel PASS (i32 20) · 1339 iXPBase PASS (i32 200) · 1340 iXPBumpBase PASS (i32 100) · 1341 iLevelUpSkillPointsBase PASS (i32 7) · 1342 iLevelUpSkillPointsInterval PASS (i32 2) · 1343 fDiffMultHPToPCVE PASS · 1344 fDiffMultHPToPCE PASS · 1345 fDiffMultHPToPCN PASS · 1346 fDiffMultHPToPCH PASS · 1347 fDiffMultHPToPCVH PASS · 1348 fDiffMultHPByPCVE PASS · 1349 fDiffMultHPByPCE PASS · 1350 fDiffMultHPByPCN PASS · 1351 fDiffMultHPByPCH PASS · 1352 fDiffMultHPByPCVH PASS

## OVERALL VERDICT: PASS — 25/25 rows. RA split 20 f32 + 5 i32 + 0 string-pointer confirms the lane claim exactly (independently counted from exe first-byte + bits evidence; the 5 i32 rows are exactly the lane-named ones). No ledger-vs-exe discrepancies, no namesakes, no gate rows, no code defects found.
