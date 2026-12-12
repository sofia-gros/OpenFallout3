# S2-BESPOKE-8D1B-FIX — PC fix lane (worktree w71)

Target: L603 ExtraWaterZoneMap, `update_water_zone_map` add path in
`crates/fo3_gamebryo_core/src/extra_data.rs`, commit
55e44ba2ef3eaba69a7b00c494aade1757a94b15 on branch port/s2-w71.
Defect: add-path current-set condition `if !(key_value <= f32::MIN)` sets
current for NaN; canon skips on NaN. Fix shape: `if key_value > f32::MIN`.

## Stages
- [x] w71 verified at 55e44ba, branch port/s2-w71, clean (only untracked target-fin/ from FIN lane)
- [x] Baseline cargo test -p fo3_gamebryo_core: 412 passed / 0 failed ✓ (private target dir target-fix/)
- [x] Canon condition re-verified from binary THIS lane (exe MD5 cca1519163124089e768cfe336c416a5 ✓; helper 0x41faa0 add path: `fld [esi+0x18]; fcomp qword [0xdb7268]; fnstsw; test ah,0x41; jne skip` else `mov [ebx+0x1c], esi`. Constants read from exe bytes: 0xdb7260 f32 = -3.4028234663852886e+38 (f32::MIN), 0xdb7268 f64 = same. fcomp: greater → C0=C3=0 → store; less/equal/unordered(NaN) → test non-zero → skip. Canon = current set iff value strictly > f32::MIN. Disasm: ~/workspace/openfallout3/step2-scratch-fix-8d1b/dis_out.txt)
- [x] Minimal fix applied (one condition): `if !(key_value <= f32::MIN)` → `if key_value > f32::MIN` (extra_data.rs line 5746). Nothing else in production code changed. (Doc comment above the fn still says "at or below the smallest finite float value" — left untouched per the one-condition-only instruction; wording nit noted for the parent.)
- [x] NaN test added to bespoke8d1b_tests: `water_zone_map_add_nan_reading_never_becomes_current` (1 new test). Canon-derived expectations: NaN add on a fresh map records count 1, current stays 0, row returns 0; after a normal key becomes current, a further NaN add leaves current standing and returns the standing item's dword. Companion equality case checked: ALREADY PRESENT in `water_zone_map_add_sets_count_one_and_current` (f32::MIN key does not become current) — not duplicated.
- [x] PRE-STATED expected post-edit count (recorded BEFORE running): baseline 412 + 1 added test (`water_zone_map_add_nan_reading_never_becomes_current`) = **413 passed / 0 failed**. Actual must equal this exactly.
- [x] Suite run: **413 passed / 0 failed** — actual == pre-stated exactly ✓. New test also run by name filter: `water_zone_map_add_nan_reading_never_becomes_current ... ok` (1 passed, 412 filtered out).
- [x] Commit on port/s2-w71: **e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08** on top of 55e44ba, local only, NO PUSH. Tree clean except untracked target-fin/ (pre-existing) and target-fix/ (this lane's private target dir).
- PC free space after work: A: 116,888,838,144 bytes (~108.9 GiB), C: 34,874,040,320 bytes (~32.5 GiB) — both above the 30 GB floor.

## Status: COMPLETE

## Log
- Lane started 2026-12-06 00:20 JST. Status file created first (EARLY-STATUS rule).
- Baseline note: first baseline attempt failed on a cmd `set` trailing-space quirk (target dir path gained a trailing space); fixed with quoted `set "VAR=..."` syntax. No other incidents.
