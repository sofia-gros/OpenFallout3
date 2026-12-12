# S2-RA-F3BLK-CA-53 status — READ-ONLY re-audit of F3BLK-CA slice 53

- Lane: S2-RA-F3BLK-CA-53, VM-side read-only re-audit. Start 2026-12-05 14:09 JST. READ-ONLY: no code/ledger edits, no commits. Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca-53/.

## Commit / fetch proof
- PC HEAD == 1fa95135fe3e877c58d22fb0b0d47e92208b86ba; `git log -1 --format=%P` == 58b3cb8aff2fcee599ae16dab0c4d018162d625b (CA-52, parent CONFIRMED); tree clean (empty porcelain).
- `git diff --stat parent..commit` = exactly 2 files (crates/fo3_ui/src/lib.rs, crates/fo3_ui/src/setting_collection.rs), 300 insertions / 5 deletions — matches lane claim.
- Fetched via per-file `git show` over ssh-pc.sh, SHA-256 (files are LF in blob, raw == normalized): setting_collection.rs (53) 365f1b0df31f88fcbcfadf6d4086c84ed4912c20c893c8e8d8dcd64c265f46ab and lib.rs (53) caf1d3e52f7c951b2c22a02eeaa502ee57697796f98f00cd08a3c877c9468ba7 — both equal the lane's recorded PC-side hashes. Parent files equal the CA-52 RA record (setting_collection.rs 0d58ecf23ebea5bfde5601088f80b8fd4b81f99bb2341a98db4a3cf19f506cd4, lib.rs e3c9b626a3f5a24fc6dd9d33231d995594302f76ca78a9b38a2b6b46bb10fc81).
- lib.rs diff = ONLY the export-list line gaining `FIFTY_THIRD_BLOCK_SETTINGS` (direct lib52↔lib53 diff = 1 −/+ line pair, sole change is that token). setting_collection.rs removed lines (5) = only count lines (header doc 1,300/52 blocks, export-list re-wrap, `[fn(); 1300]`, `registered_count(), 1300`) — insertions otherwise pure.

## Exe audit (independent; exe arbitrates)
- VM exe MD5 re-verified: cca1519163124089e768cfe336c416a5.
- All 25 initializers (ledger true entries 0x00cbe9b0…0x00cbf2b0): ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; chain instruction at entry+0x20 present (chain_ok all True).
- Per row: object VA from initializer push == thunk `mov ecx` (thunk_ok all True; thunk jmp target 0x00403170); 12-byte record vtable word == 0x00db3a94 for all 25; name string read from .rdata via record @+8, byte-exact vs committed entry for all 25; value bits @+4 byte-exact for all 25. No stride-computed VAs used (push/thunk only).
- String-pointer row VERIFIED: line 1316 sRagdollDataDefault, object 0x00f621f8, value bits @+4 = 0x00df0a00, which lies inside .rdata (0x00d9b000–0x00f4567c) and the bytes there are exactly `RagdollConstraint\Default.rdt` (NUL-terminated). Committed entry carries bits 0x00df_0a00 — match.
- Excluded forwarding thunk 0x00ca74f0: NOT among the 25 thunks (thunks run 0x00d8fca0…0x00d8fe20), and zero hits in added code lines.
- Skeleton seams (RA-settled, spot re-verified only): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register), 0x00402ba0]; destructor 0x00403170 gate instruction at 0x004031ce = `cmp byte ptr [esi], 0x53` present.
- Frontier spot-check (not implemented, for CA-54): ledger line 1328 true entry 0x00cbf310, fPlayerDetectActorValue, object 0x00f62288, bits 0xc20c0000 (f32 −35.0), thunk 0x00d8fe30, vtable 0x00db3a94 — matches lane's frontier note.

## LINE-1314 FINDING (flagged item — adjudicated from exe bytes)
- **The EXE is right and the LEDGER is wrong; the lane implemented correctly per the exe.**
- Ledger line 1314 (true entry 0x00cbedd0) labels its object `DAT_00f6269c`. The exe initializer at 0x00cbedd0 pushes object **0x00f621e0**, and its thunk 0x00d8fd50 does `mov ecx, 0x00f621e0` / `jmp 0x00403170` — both sources agree on 0x00f621e0. The 12-byte record at 0x00f621e0 = vtable 0x00db3a94, bits 0x41400000 (f32 12.0), name ptr → "fSayOncePerDayInfoTimer". The committed code carries exactly these bits/name — PASS.
- Corroboration: the record at the ledger-claimed 0x00f6269c is a DIFFERENT setting — vtable 0x00db3a94, bits 0x41700000, name "fFatigueCastBase" — and 0x00f6269c is also the (correct) object label of ledger line 1098, i.e. line 1314's ledger prose duplicated line 1098's object. All other 24 rows: ledger DAT labels agree with the exe push/thunk object VAs. Ledger line 1314's DAT_00f6269c label is a ledger defect for the coordinator repair-pass list; no code defect.

## RA type split (counted from exe evidence, independently)
- **24 f32 + 0 i32 + 1 string-pointer** — IDENTICAL to the lane's claimed split. No prose-split error this slice.
  - f32 (24): all f-prefixed rows (first byte 'f'), bits decode as the f32 values in the lane table.
  - i32 (0): none.
  - string-pointer (1): line 1316 sRagdollDataDefault, bits 0x00df0a00 = .rdata pointer to "RagdollConstraint\Default.rdt" (verified above, not merely name-inferred).

## Prefix / totals / gate
- CA-52 prefix: the 1,300 statics of the parent commit are byte-identical (parsed static list equality) to the first 1,300 of the CA-53 file; distinct names in CA-53 file = 1,325 (no duplicates).
- Totals: statics = 1,325; `initializers: [fn(); 1325]` with 1,325 entries; `registered_count(), 1325` expectation present; header counts 1,325 / 53 blocks. Matches lane claim.
- 0x53 gate judgement: tail first bytes are only {f, s}. NO row name starts with 'S' (0x53). The sole 's'-row, sRagdollDataDefault, starts with lowercase 's' = 0x73 ≠ 0x53, so the destructor gate at 0x004031ce does NOT fire for it (nor for any of the 25 rows); no gate-related defect. PASS.
- Namesake watch: 1 of the 25 names appears in fo3_ui settings.rs — fLockSkillBase in STATIC_FLOAT_DEFAULTS with value 10.0, matching its exe bits 0x41200000 (f32 10.0). Per CA-45/46/50 precedent a value-table namesake does NOT make the initializer row a duplicate; the row is judged by the exe and PASSes. No other namesake among the 25.
- Test block: fifty_third_block test's 25 (name, bits) pairs all match exe rows.

## Naming grep over added lines (300)
- FUN_ / DAT_ / Cls_ / GlobalObjectO2: ZERO hits. Canon-address patterns (0x00…… / 0x0………) in added lines: ZERO hits. ca74f0: ZERO hits. Shape matches predecessors' accepted form.

## Per-row verdicts (ledger line — name — verdict)
1303 fZKeyMaxForceScaleHigh PASS · 1304 fZKeyMaxForceScaleLow PASS · 1305 fZKeyMaxForceWeightHigh PASS · 1306 fZKeyMaxForceWeightLow PASS · 1307 fZKeyMaxContactMassRatio PASS · 1308 fZKeyMaxContactDistance PASS · 1309 fZKeyComplexHelperMinDistance PASS · 1310 fZKeyComplexHelperScale PASS · 1311 fZKeyComplexHelperWeightMax PASS · 1312 fZKeyComplexHelperWeightMin PASS · 1313 fCommentOnPlayerActionsTimer PASS · 1314 fSayOncePerDayInfoTimer PASS (implemented per exe object 0x00f621e0; ledger label DAT_00f6269c is wrong — see finding) · 1315 fCommentOnPlayerKnockingThings PASS · 1316 sRagdollDataDefault PASS (string-pointer, bits 0x00df0a00 → "RagdollConstraint\Default.rdt" byte-exact) · 1317 fCameraShakeTime PASS · 1318 fCameraShakeFadeTime PASS · 1319 fCameraShakeMultMin PASS · 1320 fCameraShakeDistMin PASS · 1321 fCameraShakeDistFadeStart PASS · 1322 fCameraShakeDistFadeDelta PASS · 1323 fCameraShakeExplosionDistMult PASS · 1324 fLockSkillBase PASS (STATIC_FLOAT_DEFAULTS namesake, exe-judged) · 1325 fVATSSmartCameraCheckStepDistance PASS · 1326 fVATSSmartCameraCheckStepCount PASS · 1327 fVATSSmartCameraCheckHeight PASS

## OVERALL VERDICT: PASS — 25/25 rows. RA split 24 f32 + 0 i32 + 1 string-pointer confirms the lane claim exactly. Line-1314: exe (0x00f621e0) governs, lane correct, ledger label defective. No code defects found.
