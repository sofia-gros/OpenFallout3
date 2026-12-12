# S2-RA-F3BLK-CA-50 status — independent re-audit of CA-50 (ledger-S026 lines 1228–1252)

- Lane: S2-RA-F3BLK-CA-50, READ-ONLY audit. Start 2026-12-05 14:01 JST.
- Target: commit 9a40e5c32628a50cd5568d2bbcd38e4796b081f0 on PC A:\Project\openfo3-s2-w05 (parent must be 376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c = CA-49), crates/fo3_ui/src/setting_collection.rs, 25 Setting-initializer rows.
- Lane record audited: ~/workspace/openfallout3/S2-F3BLK-CA-50-STATUS.md (claims type split 10 f32 + 15 i32 + 0 string-pointer, PC tests 141/0, diff 2 files 300 insertions / 5 deletions).
- Method: independent exe audit on VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 re-verified cca1519163124089e768cfe336c416a5 ✓). Per row: object VA from BOTH initializer push-before-call-edx AND thunk mov ecx (must agree); name byte-exact from .rdata via object name pointer; bits at object+4; vtable 0x00db3a94; instruction at chain VA (entry+0x20). Code side fetched at 9a40e5c via git show over ssh; CA-49 prefix, tail, distinct names, header counts, [fn(); 1250], registered_count, block-50 test table compared against exe rows. Plus STATIC_FLOAT_DEFAULTS check, 0x53-gate first-byte check, naming grep on added lines, excluded thunk 0x00ca74f0 check.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca-50/ (audit.py/audit_out.txt, verify_code.py/verify_out.txt, pc/ fetches). No code changes, no ledger edits, no commits. PC read-only, windowless.

## Verdict: PASS for all 25 rows and the committed code — lane's type-split claim is CORRECT this time; ONE lane-record claim FAILS (STATIC_FLOAT_DEFAULTS "no hits", reporting only, no code impact)

### My independently counted type split: 10 f32 + 15 i32 + 0 string-pointer — lane claim CONFIRMED
Counting from the exe by the canon name-prefix typing over the byte-exact .rdata names, cross-checked against the bit patterns themselves:
- 10 'f' rows (lines 1240, 1241, 1243, 1244, 1245, 1247, 1248, 1249, 1250, 1251): every bit pattern is a clean finite f32 (10.0, 0.3, 90.0, 85.0, 100.0, 150.0, 64.0, 80.0, 112.0, 10.0).
- 15 'i' rows (lines 1228–1239, 1242, 1246, 1252): every bit pattern is a plain small integer (145289…146440, 2, 150, 15); as f32 they would be denormals ≈2e-40, and none falls in the image VA range, so none is a string pointer.
- 0 's' rows; no bits value lies in pointer range for any row.
Unlike CA-42/CA-49, the CA-50 lane's prose split (10/15/0) matches both the exe and its own candidate table. No split defect.

### The one FAIL — lane-record STATIC_FLOAT_DEFAULTS claim (reporting only, code unaffected)
- Element: lane record's "None of the 25 names appears in settings.rs STATIC_FLOAT_DEFAULTS (checked on PC, both fo3_ui and fo3_combat settings.rs: no hits)."
- Deciding evidence: fetched at 9a40e5c, crates/fo3_ui/src/settings.rs has ZERO of the 25 names ✓, but crates/fo3_combat/src/settings.rs line 96 contains `("fMaxArmorRating", 85.0)` inside its STATIC_FLOAT_DEFAULTS table — one hit, not zero.
- Impact: NONE on the commit, per the CA-45/46 precedent: a name appearing in a settings.rs value table does NOT make the initializer row a duplicate. The committed initializer row for line 1243 is exe-exact: object 0x00f61e8c, bits 0x42b40000 (f32 90.0), name fMaxArmorRating — the exe arbitrates, and 90.0 is what the exe record holds. (The combat table's 85.0 is a pre-existing separate table in another crate, outside this slice; noted here only as an observation, not a CA-50 defect.)
- Recommend correcting that one sentence in S2-F3BLK-CA-50-STATUS.md; no code change needed.

### Per-row table (all elements independently re-derived from the exe)
Every row: chain_ok=True (instruction at entry+0x20 is `mov dword ptr [esp+0xc], 0`), thunk_ok=True (thunk = `mov ecx, <obj>`; `jmp 0x403170`), vtable 0x00db3a94, 28 instructions, ONE distinct normalized signature across all 25, calls [0x00403080, edx, 0x00c00d1f], ledger verdict 関数がない未実装. Object VA from initializer push == thunk mov ecx on every row. Code (name, bits) == exe (name, bits) on every row.

| line | entry (ledger VA) | object | name | bits (exe == code) | type | verdict |
|---|---|---|---|---|---|---|
| 1228 | 0x00cbcd90 | 0x00f61dd8 | iClassCrusader | 0x00023789 (i32 145289) | i32 | PASS |
| 1229 | 0x00cbcdf0 | 0x00f61de4 | iClassScout | 0x0002378a (i32 145290) | i32 | PASS |
| 1230 | 0x00cbce50 | 0x00f61df0 | iClassArcher | 0x0002378b (i32 145291) | i32 | PASS |
| 1231 | 0x00cbceb0 | 0x00f61dfc | iClassRogue | 0x0002378c (i32 145292) | i32 | PASS |
| 1232 | 0x00cbcf10 | 0x00f61e08 | iClassThief | 0x0002378f (i32 145295) | i32 | PASS |
| 1233 | 0x00cbcf70 | 0x00f61e14 | iClassMonk | 0x000237a9 (i32 145321) | i32 | PASS |
| 1234 | 0x00cbcfd0 | 0x00f61e20 | iClassSorcerer | 0x000237ac (i32 145324) | i32 | PASS |
| 1235 | 0x00cbd030 | 0x00f61e2c | iClassBattlemage | 0x00023997 (i32 145815) | i32 | PASS |
| 1236 | 0x00cbd090 | 0x00f61e38 | iClassWitchhunter | 0x00023998 (i32 145816) | i32 | PASS |
| 1237 | 0x00cbd0f0 | 0x00f61e44 | iClassSpellsword | 0x00023c07 (i32 146439) | i32 | PASS |
| 1238 | 0x00cbd150 | 0x00f61e50 | iClassNightblade | 0x00023c08 (i32 146440) | i32 | PASS |
| 1239 | 0x00cbd1b0 | 0x00f61e5c | iClassCharactergenClass | 0x000230e6 (i32 143590) | i32 | PASS |
| 1240 | 0x00cbd210 | 0x00f61e68 | fEssentialDeathTime | 0x41200000 (f32 10.0) | f32 | PASS |
| 1241 | 0x00cbd270 | 0x00f61e74 | fEssentialHealthPercentReGain | 0x3e99999a (f32 0.3) | f32 | PASS |
| 1242 | 0x00cbd2d0 | 0x00f61e80 | iNumberActorsGoThroughLoadDoorInCombat | 0x00000002 (i32 2) | i32 | PASS |
| 1243 | 0x00cbd330 | 0x00f61e8c | fMaxArmorRating | 0x42b40000 (f32 90.0) | f32 | PASS |
| 1244 | 0x00cbd390 | 0x00f61e98 | fPlayerMaxResistance | 0x42aa0000 (f32 85.0) | f32 | PASS |
| 1245 | 0x00cbd3f0 | 0x00f61ea4 | fPlayerDropDistance | 0x42c80000 (f32 100.0) | f32 | PASS |
| 1246 | 0x00cbd450 | 0x00f61eb0 | iActivatePickLength | 0x00000096 (i32 150) | i32 | PASS |
| 1247 | 0x00cbd4b0 | 0x00f61ebc | fObjectHitWeaponReach | 0x43160000 (f32 150.0) | f32 | PASS |
| 1248 | 0x00cbd510 | 0x00f61ec8 | fObjectHitH2HReach | 0x42800000 (f32 64.0) | f32 | PASS |
| 1249 | 0x00cbd570 | 0x00f61ed4 | fObjectHitOneHandReach | 0x42a00000 (f32 80.0) | f32 | PASS |
| 1250 | 0x00cbd5d0 | 0x00f61ee0 | fObjectHitTwoHandReach | 0x42e00000 (f32 112.0) | f32 | PASS |
| 1251 | 0x00cbd630 | 0x00f61eec | fRemoveExcessDeadTime | 0x41200000 (f32 10.0) | f32 | PASS |
| 1252 | 0x00cbd690 | 0x00f61ef8 | iRemoveExcessDeadCount | 0x0000000f (i32 15) | i32 | PASS |

Thunks run 0x00d8f7f0 (line 1228) → 0x00d8f970 (line 1252), each verified individually (thunk_ok=True), not stride-assumed. The excluded forwarding thunk 0x00ca74f0 appears NOWHERE in this slice (initializers, thunks, or added code lines) ✓.

### Aggregate / code-side checks
- Commit parentage: PC HEAD == 9a40e5c32628a50cd5568d2bbcd38e4796b081f0, parent == 376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c (CA-49) ✓.
- Diff: exactly 2 files, 300 insertions / 5 deletions ✓ (setting_collection.rs 299/4, lib.rs 1/1). Second file identified: crates/fo3_ui/src/lib.rs — the expected companion; its only change adds FIFTIETH_BLOCK_SETTINGS to the setting_collection export list. No unrelated change.
- Fetch proof: CRLF-normalized SHA-256 of fetched setting_collection.rs = bc243df1ba864b01afb1c3f43fe14d64df36075ef62a4ea9c30abee852f6b5fa and lib.rs = 08c98bf25bf6d61c27fad921e8c57cd5a6a4e420a43270a910788090b6102ba4, both exactly the lane's stated hashes; LF git-blob SHA-1s computed locally (6065382d…, 9d6f2840…) match PC `git rev-parse` blob ids exactly.
- Static GameSetting scan: CA-49 file = 1,225 entries; CA-50 file = 1,250; first 1,225 are an EXACT prefix (byte-level entry equality); 1,250 distinct names; tail 25 == exe rows above, in VA order. Header counts 1,250 / 50 blocks, [fn(); 1250] with exactly 1,250 entries, registered_count()==1250 asserted, block-50 test expected table 25/25 == exe, both new fiftieth-block tests present. Removed lines (5) are only the superseded 1,225-count header/array/assert lines and the block-list/export lines.
- Naming grep over the commit's 300 added lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns (0x00…… / 0x0………) ✓.
- 0x53-gate: destructor 0x00403170 re-disassembled; gate at 0x004031ce is `cmp byte ptr [esi], 0x53` / `jne 0x4031de`. Explicit per-row judgement: NO row in this slice has a name starting with 'S' (0x53) — first bytes are only 'f' (0x66) and 'i' (0x69) — so the 0x53 branch is untaken for all 25 rows. (No lowercase-'s' names either; and 0x73 would not trip the gate in any case.)
- Shared seams (precedent, re-verified identical, not re-derived): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0], +4 = Register 0x00402ef0 (the edx call target in every initializer).
- PC tests 141/0: lane-reported; this read-only lane did not re-run PC tests. The claim is consistent with the verified code (139 prior + 2 new fiftieth-block tests, both present, test table == exe).

### Frontier spot-check for CA-51 — CONFIRMED from exe
Line 1253: true entry 0x00cbd6f0 (chain VA 0x00cbd710), iRemoveExcessDeadTotalActorCount, object 0x00f61f04, bits 0x00000014 (i32 20), thunk 0x00d8f980, vtable 0x00db3a94. Matches the lane's frontier note exactly.

### Bottom line
CA-50 implementation is exe-exact on all 25 rows (25/25 PASS) and all aggregate code checks; my independent split is 10 f32 + 15 i32 + 0 string-pointer, confirming the lane's claim. The only defect is in the lane RECORD: its STATIC_FLOAT_DEFAULTS "no hits in both settings.rs" sentence is wrong for fo3_combat (fMaxArmorRating namesake at line 96) — a reporting inaccuracy with no code impact under the CA-45/46 namesake precedent. Recommend correcting that one sentence in S2-F3BLK-CA-50-STATUS.md; no code change needed.
