# S2-RA-F3BLK-CA-49 status — independent re-audit of CA-49 (ledger-S026 lines 1203–1227)

- Lane: S2-RA-F3BLK-CA-49, READ-ONLY audit. Start 2026-12-05 13:53 JST.
- Target: commit 376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c on PC A:\Project\openfo3-s2-w05 (parent must be 785349e = CA-48), crates/fo3_ui/src/setting_collection.rs, 25 Setting-initializer rows.
- Lane record audited: ~/workspace/openfallout3/S2-F3BLK-CA-49-STATUS.md (claims type split 15 f32 + 10 i32 + 0 string-pointer, PC tests 139/0).
- Method: independent exe audit on VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 re-verified cca1519163124089e768cfe336c416a5 ✓). Per row: object VA from BOTH initializer push-before-call-edx AND thunk mov ecx (must agree); name byte-exact from .rdata via object name pointer; bits at object+4; vtable 0x00db3a94; instruction at chain VA (entry+0x20). Code side fetched at 376ae2a via git show over ssh; CA-48 prefix, tail, distinct names, header counts, [fn(); 1225], registered_count, block-49 test table all compared against exe rows. Plus: STATIC_FLOAT_DEFAULTS spot-check for iClass* names, 0x53-gate first-byte check, naming grep on added lines, frontier line 1228 spot-check.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca49/. No code changes, no ledger edits, no commits. PC read-only, windowless.

## Verdict: PASS for all 25 rows and the committed code — ONE lane-record claim FAILS (type-split count in the lane's prose summary; no code impact)

### The one FAIL — lane-record type split (reporting only, code unaffected)
- Element: lane record's "Type split COUNTED FROM EXE: 15 f32 + 10 i32 + 0 string-pointer" (repeated in the lane brief to this audit).
- Deciding exe evidence: counting from the exe by the canon name-prefix typing (first byte of the byte-exact .rdata name) gives **13 f32 + 12 i32 + 0 string-pointer**: 13 names begin 'f' (lines 1203–1215) and 12 begin 'i' (lines 1216–1227: iClassAcrobat, iClassAgent, iClassAssassin, iClassPilgrim, iClassKnight, iClassHealer, iClassMage, iClassBard, iPlayerCustomClass, iClassPriest, iClassWarrior, iClassBarbarian). The lane's own candidate table also labels exactly 13 rows f32 and 12 rows i32, so the 15/10 figure contradicts the lane's own table as well as the exe.
- Impact: NONE on the commit. The port stores raw u32 bits (`GameSetting::new(value_bits: u32, name)`); every one of the 25 bit patterns in the committed code matches the exe exactly (see below), so no value is mis-stored. This is a lane-record prose miscount to correct in the record, not a code defect and not a blocker.

### i32 value interpretation (checked with particular care, per brief)
The 12 'i' rows' bits at object+4 are plain small integers, NOT floats and NOT pointers: as f32 they would be denormals ≈2.9e-42…2.0e-40 (e.g. iClassAcrobat 0x000237a8 → 2.036e-40), and as addresses they fall far below the image base 0x00400000. As i32 they are ordinary values (145320, 145298, 145299, 2098, 2102, 2320, 67030, 116772, 141379, 145285, 145287, 145288), consistent with the 'i' name prefix. The committed code carries these exact bit patterns.

### Per-row table (all elements independently re-derived from the exe)
Every row: chain_ok=True (instruction at entry+0x20 is `mov dword ptr [esp+0xc], 0`), thunk_ok=True (thunk = `mov ecx, <obj>`; `jmp 0x403170`), vtable 0x00db3a94, 28 instructions, ONE distinct normalized signature across all 25, calls [0x00403080, edx, 0x00c00d1f], ledger verdict 関数がない未実装. Object VA from initializer push == thunk mov ecx on every row. Code (name, bits) == exe (name, bits) on every row.

| line | entry (ledger VA) | object | name | bits (exe == code) | verdict |
|---|---|---|---|---|---|
| 1203 | 0x00cbc430 | 0x00f61cac | fPainDelay | 0x3fc00000 | PASS |
| 1204 | 0x00cbc490 | 0x00f61cb8 | fRumblePainTime | 0x3f000000 | PASS |
| 1205 | 0x00cbc4f0 | 0x00f61cc4 | fRumblePainStrength | 0x3f400000 | PASS |
| 1206 | 0x00cbc550 | 0x00f61cd0 | fRumbleStruckTime | 0x3e99999a | PASS |
| 1207 | 0x00cbc5b0 | 0x00f61cdc | fRumbleStruckStrength | 0x3f400000 | PASS |
| 1208 | 0x00cbc610 | 0x00f61ce8 | fRumbleBlockTime | 0x3e99999a | PASS |
| 1209 | 0x00cbc670 | 0x00f61cf4 | fRumbleBlockStrength | 0x3f000000 | PASS |
| 1210 | 0x00cbc6d0 | 0x00f61d00 | fRumbleHitBlockedTime | 0x3e99999a | PASS |
| 1211 | 0x00cbc730 | 0x00f61d0c | fRumbleHitBlockedStrength | 0x3f800000 | PASS |
| 1212 | 0x00cbc790 | 0x00f61d18 | fRumbleHitTime | 0x3e99999a | PASS |
| 1213 | 0x00cbc7f0 | 0x00f61d24 | fRumbleHitStrength | 0x3f000000 | PASS |
| 1214 | 0x00cbc850 | 0x00f61d30 | fRumbleShakeRadiusMult | 0x3f800000 | PASS |
| 1215 | 0x00cbc8b0 | 0x00f61d3c | fRumbleShakeTimeMult | 0x3f800000 | PASS |
| 1216 | 0x00cbc910 | 0x00f61d48 | iClassAcrobat | 0x000237a8 (i32 145320) | PASS |
| 1217 | 0x00cbc970 | 0x00f61d54 | iClassAgent | 0x00023792 (i32 145298) | PASS |
| 1218 | 0x00cbc9d0 | 0x00f61d60 | iClassAssassin | 0x00023793 (i32 145299) | PASS |
| 1219 | 0x00cbca30 | 0x00f61d6c | iClassPilgrim | 0x00000832 (i32 2098) | PASS |
| 1220 | 0x00cbca90 | 0x00f61d78 | iClassKnight | 0x00000836 (i32 2102) | PASS |
| 1221 | 0x00cbcaf0 | 0x00f61d84 | iClassHealer | 0x00000910 (i32 2320) | PASS |
| 1222 | 0x00cbcb50 | 0x00f61d90 | iClassMage | 0x000105d6 (i32 67030) | PASS |
| 1223 | 0x00cbcbb0 | 0x00f61d9c | iClassBard | 0x0001c824 (i32 116772) | PASS |
| 1224 | 0x00cbcc10 | 0x00f61da8 | iPlayerCustomClass | 0x00022843 (i32 141379) | PASS |
| 1225 | 0x00cbcc70 | 0x00f61db4 | iClassPriest | 0x00023785 (i32 145285) | PASS |
| 1226 | 0x00cbccd0 | 0x00f61dc0 | iClassWarrior | 0x00023787 (i32 145287) | PASS |
| 1227 | 0x00cbcd30 | 0x00f61dcc | iClassBarbarian | 0x00023788 (i32 145288) | PASS |

Thunks run 0x00d8f660 (line 1203) → 0x00d8f7e0 (line 1227), +0x10 per row, each verified individually (thunk_ok=True), not stride-assumed.

### Aggregate / code-side checks
- Commit parentage: PC HEAD == 376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c, parent == 785349e6d6e785075e28117beba43afa3d00a581 (CA-48) ✓.
- Static GameSetting scan of committed files: CA-48 file = 1,200 entries; CA-49 file = 1,225; first 1,200 are an EXACT prefix; 1,225 distinct names; tail 25 == exe rows above, in VA order. Header counts 1,225 / 49 blocks, [fn(); 1225] with exactly 1,225 entries, registered_count()==1225 asserted, block-49 test expected table 25/25 == exe, both new forty-ninth-block tests present. lib.rs exports FORTY_NINTH_BLOCK_SETTINGS. Diff = 300 added / 5 removed lines (removed = the 1,200-count header/array/assert lines and the block-list line, all superseded by 1,225 versions).
- Fetched blob SHA-256 (setting_collection.rs 77d2b2cd…, lib.rs 61fab00f…) differs from the lane's working-tree hashes (651a2097…, 9193e87b…) — line-ending representation only, same precedented pattern as RA-CA-45…48; the fetch route itself was proven byte-identical against RA-CA-48's verified copy of the CA-48 file. All parsed content verified.
- Naming grep over the commit's 300 added lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns (0x00…… / 0x0………) ✓.
- STATIC_FLOAT_DEFAULTS spot-check (brief item 3): fetched settings.rs at 376ae2a from BOTH crates/fo3_ui and crates/fo3_combat — ZERO of the 25 names appear in either file, including all 12 iClass*/iPlayerCustomClass names. Lane claim verified in full, not just spot.
- 0x53-gate (brief item 4): destructor 0x00403170 re-disassembled; gate at 0x004031ce is `cmp byte ptr [esi], 0x53` / `jne 0x4031de`. This slice's name first bytes are only 'f' (0x66) and 'i' (0x69) — never 0x53 — so the 0x53 branch is untaken for all 25 ✓.
- Shared seams (precedent NON-BLOCKING, re-verified identical): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0], +4 = Register 0x00402ef0 (the edx call target in every initializer).
- PC tests 139/0: lane-reported; this read-only lane did not re-run PC tests. The claim is consistent with the verified code (137 prior + 2 new forty-ninth-block tests, both present, test table == exe).

### Frontier spot-check for CA-50 (brief item 6) — CONFIRMED from exe
Line 1228: true entry 0x00cbcd90 (chain VA 0x00cbcdb0), iClassCrusader, object 0x00f61dd8, bits 0x00023789 (i32 145289), thunk 0x00d8f7f0 (thunk_ok=True), vtable 0x00db3a94. Matches the lane's frontier note exactly.

### Bottom line
CA-49 implementation is exe-exact on all 25 rows and all aggregate code checks. The only defect found is in the lane RECORD: its type-split summary "15 f32 + 10 i32" is wrong — the exe (and the lane's own table, and the committed code) say 13 f32 + 12 i32 + 0 string-pointer. Recommend correcting that one line in S2-F3BLK-CA-49-STATUS.md; no code change needed.

