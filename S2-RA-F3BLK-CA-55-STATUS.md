# S2-RA-F3BLK-CA-55 status — READ-ONLY re-audit of F3BLK-CA slice 55 (FINAL S026 slice)

- Lane: S2-RA-F3BLK-CA-55, VM-side read-only re-audit. Start 2026-12-05 14:15 JST. READ-ONLY: no code/ledger edits, no commits. Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca-55/.

## Commit / fetch proof
- PC HEAD == 3b02e936e0eb6cb413c1876571c3069ab35f5e0e; `git log -1 --format=%P` == 6c9f9c570abc5acc474dab557e5f30393abb51af (CA-54, parent CONFIRMED); tree clean (empty porcelain).
- `git diff --stat parent..commit` = exactly 2 files (crates/fo3_ui/src/lib.rs, crates/fo3_ui/src/setting_collection.rs), 150 insertions / 5 deletions — matches lane claim.
- Fetched via per-file `git show` over ssh-pc.sh, CRLF-normalized SHA-256: setting_collection.rs (55) 6aac1c88d18f0f4343aa00a845c29b60692b9d8a5742288179829fc499dbd254 and lib.rs (55) 91e5a931d32f3b6409075870ce0c01cb0f764186c28f607cf5952decf6847306 — both equal the lane's recorded hashes. Parent files equal the CA-54 RA record (setting_collection.rs e26254576c660201db68dba8bb9630dda7d5f5516ab05fc0dda4e9ff8f62a636, lib.rs cc0eb93b9d4418a60ee37ef77a228ea0fce41167fa7040e3fc571049d2f44337).
- lib.rs diff = ONLY the export-list line gaining `FIFTY_FIFTH_BLOCK_SETTINGS` (direct lib54↔lib55 diff = 1 −/+ line pair). setting_collection.rs removed lines (4) = only count lines (header doc 1,350→1,360 over 2 lines, `[fn(); 1350→1360]`, `registered_count(), 1350→1360`) — insertions otherwise pure. Matches the lane's "4 count lines changed + pure additions" claim.

## Exe audit (independent; exe arbitrates)
- VM exe MD5 re-verified: cca1519163124089e768cfe336c416a5.
- All 10 initializers (ledger true entries 0x00cbfc70…0x00cbffd0): ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; chain instruction at entry+0x20 present (chain_ok all True).
- Per row: object VA from initializer push == thunk `mov ecx` (thunk_ok all True; thunk jmp target 0x00403170); 12-byte record vtable word == 0x00db3a94 for all 10; name string read from .rdata via record @+8, byte-exact vs committed entry for all 10; value bits @+4 byte-exact for all 10. No stride-computed VAs used (push/thunk only).
- Ledger DAT labels: all 10 `Setting DAT_…` labels agree with the exe push/thunk object VAs — NO ledger-vs-exe discrepancy this slice.
- Excluded forwarding thunk 0x00ca74f0: NOT among the 10 thunks (thunks run 0x00d8ffc0…0x00d90050), and zero hits in added code lines.
- Skeleton seams (RA-settled, spot re-verified only): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register), 0x00402ba0]; destructor 0x00403170 gate instruction at 0x004031ce = `cmp byte ptr [esi], 0x53` present.

## RA type split (counted from exe evidence, independently)
- **10 f32 + 0 i32 + 0 string-pointer** — IDENTICAL to the lane's claimed split. No prose-split error this slice.
  - All 10 names are f-prefixed and every bits word decodes as the canon f32 value: 0.5, 0.75, 1.0, 1.5, 2.0, 0.8 (0x3f4ccccd), 1.0, 2.0, 50.0, 50.0. None is a small-integer encoding and none points into .rdata as a string pointer (all are < 0x43000000 float encodings; e.g. 0x42480000 = 50.0f, not a plausible pointer into any section).
  - i32 (0) / string-pointer (0): no i- or s/S-prefixed row exists in this slice.

## Chain-closure verification (FINAL slice — independently verified)
- (a) CA-54 prefix: the 1,350 statics of the parent commit are byte-identical (parsed static list equality) to the first 1,350 of the CA-55 file. PASS.
- (b) Totals: statics = 1,360; `initializers: [fn(); 1360]` with exactly 1,360 entries; `registered_count(), 1360` expectation present; header counts 1,360 / 55 blocks. Matches lane claim. PASS.
- (c) Boundary: the NEXT exe initializer after line 1362's row (0x00cbffd0) is at exactly +0x60 = **0x00cc0030**, audited independently: object 0x00f6242c, bits 0x41200000 (f32 10.0), thunk 0x00d90060, vtable 0x00db3a94, name **fSpeechChallengeFailureBase**. That name does NOT appear anywhere in ledger-S026 (ledger file = 1,362 lines total, ending at line 1362) and does NOT appear in the committed CA-55 file or its added lines. The slice did NOT reach past the ledger boundary. PASS.
- (d) Distinct names in CA-55 file = 1,360 (== total statics; no duplicates introduced by the tail). PASS.
- Test block: fifty_fifth_block test's 10 (name, bits) pairs all match exe rows.

## Prefix / totals / gate
- 0x53 gate judgement: ALL 10 tail names start with 'f' (first byte 0x66). NO row name starts with 'S' (0x53) and none starts with 's' (0x73) either, so the destructor gate at 0x004031ce does NOT fire for any of the 10 rows; no gate-related defect. PASS (stated explicitly per brief).

## Naming grep over added lines (150)
- FUN_ / DAT_ / Cls_ / GlobalObjectO2: ZERO hits. Canon-address patterns (0x00…… / 0x0………) in added lines: ZERO hits. ca74f0: ZERO hits. fSpeechChallengeFailureBase: ZERO hits. Shape matches predecessors' accepted form.

## Per-row verdicts (ledger line — name — verdict)
1353 fDiffMultXPVE PASS (f32 0.5, obj 0x00f623b4, bits 0x3f000000, thunk 0x00d8ffc0) · 1354 fDiffMultXPE PASS (f32 0.75, 0x00f623c0, 0x3f400000, 0x00d8ffd0) · 1355 fDiffMultXPN PASS (f32 1.0, 0x00f623cc, 0x3f800000, 0x00d8ffe0) · 1356 fDiffMultXPH PASS (f32 1.5, 0x00f623d8, 0x3fc00000, 0x00d8fff0) · 1357 fDiffMultXPVH PASS (f32 2.0, 0x00f623e4, 0x40000000, 0x00d90000) · 1358 fSpeechAutoSuccessThreshold PASS (f32 0.8, 0x00f623f0, 0x3f4ccccd, 0x00d90010) · 1359 fSpeechChallengeMultiplier PASS (f32 1.0, 0x00f623fc, 0x3f800000, 0x00d90020) · 1360 fSpeechChallengeDispositionMultiplier PASS (f32 2.0, 0x00f62408, 0x40000000, 0x00d90030) · 1361 fSpeechChallengeSpeechBase PASS (f32 50.0, 0x00f62414, 0x42480000, 0x00d90040) · 1362 fSpeechChallengeDispositionBase PASS (f32 50.0, 0x00f62420, 0x42480000, 0x00d90050)

## OVERALL VERDICT: PASS — 10/10 rows. RA split 10 f32 + 0 i32 + 0 string-pointer confirms the lane claim exactly (independently counted from exe first-byte + bits evidence). CHAIN CLOSURE CONFIRMED independently: CA-54 prefix byte-identical, total 1,360 statics / 1,360 distinct names / registered_count 1360, and the slice stops exactly at the ledger boundary — the next exe initializer 0x00cc0030 (fSpeechChallengeFailureBase) is outside ledger-S026 and absent from the committed tree. No ledger-vs-exe discrepancies, no gate rows, no code defects found. The S026 Setting-initializer chain (CA-1…55) is closed.
