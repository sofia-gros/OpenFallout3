# S2-GEN-THUNK-6 STATUS — GEN family #3, slice 6 TAIL (G-A Register, rows 501–522 of 522)

Lane: S2-GEN-THUNK-6 (generation, fo3_ui, ledger-S025, canon f3blk_00c80000)
Scope: G-A rows 501–522 (22 rows, FINAL tail slice), stacked directly on
slice 5 commit 0ceb322ea4d43f617cd21bf4de15f7d4395e386f, branch port/s2-w30,
worktree A:\Project\openfo3-s2-w30, file crates/fo3_ui/src/setting_collection.rs.
After this commit the G-A family is fully generated (522/522).
Method: slices 1–5 generator/scratch adapted (extract_ga6.py / generate6.py /
verify_sample6.py in step2-scratch-gen-thunk-6/, copied from slice 5 and
re-ranged to G-A rows 501–522). Generation parameters ONLY from exe bytes
(defect D1 honoured: no phantom Setting ctor; object = static 12-byte .data
record, value @+4, name ptr @+8; body = ensure-singleton -> Register ->
onexit). Defects D2–D6 honoured (byte-exact strings from exe).
Bespoke rows 0x00c85c80 / 0x00c955d0 / 0x00c99510: must NOT be in this slice;
if the sweep surfaces one, STOP and report.
Exe: playercam-work/Fallout3.exe, MD5 re-verified this lane =
cca1519163124089e768cfe336c416a5 (matches required value).

## Stage
Stage: COMPLETE (committed locally, no push, no ledger flips).
G-A Register family now fully generated: 522/522.

## Build / test (PC, w30, private target dir A:\tmp\s2t-w30, CARGO_BUILD_JOBS=3)
Telemetry before: RAM 48.5% in use, GPU temp 44 C, A: free 108.2 GB,
C: free 31.1 GB (both >= 30 GB floor, OK). No cargo/rustc running against
this worktree immediately before the run or before committing.
File transferred by scp, SHA-256 verified identical both sides
(abed4bca8528dec0258f1cc10a8d96da4e29fec87e58688c0ccf78d853c72211).
Baseline (slice 5 record): cargo test -p fo3_ui = 61 passed / 0 failed.
Post-change:
- cargo check -p fo3_ui: exit 0
- cargo test -p fo3_ui: 65 passed / 0 failed (62 + 1 + 2 + 0) = baseline 61
  + 4 new slice6 tests, exactly the expected count stated before running.

## COMMIT (local only, no push)
01cb09954a5d9b400ee3db06e10846949ae7cd8a on branch port/s2-w30, parent =
0ceb322ea4d43f617cd21bf4de15f7d4395e386f (slice 5, as required).
"STEP2 GEN-THUNK-6: generate G-A Register slice 6 TAIL (rows 501-522 of
522, ledger-S025 f3blk_00c80000) - extend setting_collection.rs in w05
shape, parameters from exe bytes only" — 1 file changed, 199 insertions,
2 deletions (crates/fo3_ui/src/setting_collection.rs only). Tree clean
after commit. No ledger rows flipped.

## Remaining
G-A Register: 0 rows remaining (522/522 generated). Other templates
untouched: G-B 139, G-B' 1, G-C 103, G-D 44, G-E 2; bespoke 3 excluded.

## Full generated-row list (22)
1. ledger line 794 | 0x00c9f7f0 | 関数がない未実装 | obj 0xf5e1fc | thunk 0xd8aa00 | name 'fSneakBootWeightBase' | value '0x41600000' | value_str None
2. ledger line 795 | 0x00c9f850 | 関数がない未実装 | obj 0xf5e208 | thunk 0xd8aa10 | name 'fSneakBootWeightMult' | value '0x3f800000' | value_str None
3. ledger line 796 | 0x00c9f8b0 | 関数がない未実装 | obj 0xf5e214 | thunk 0xd8aa20 | name 'fSneakSkillMult' | value '0x3f000000' | value_str None
4. ledger line 797 | 0x00c9f910 | 関数がない未実装 | obj 0xf5e220 | thunk 0xd8aa30 | name 'fSneakSoundLosMult' | value '0x3e800000' | value_str None
5. ledger line 798 | 0x00c9f970 | 関数がない未実装 | obj 0xf5e22c | thunk 0xd8aa40 | name 'fSneakRunningMult' | value '0x40000000' | value_str None
6. ledger line 799 | 0x00c9f9d0 | 関数がない未実装 | obj 0xf5e238 | thunk 0xd8aa50 | name 'fSneakLightMult' | value '0x3fb33333' | value_str None
7. ledger line 800 | 0x00c9fa30 | 関数がない未実装 | obj 0xf5e244 | thunk 0xd8aa60 | name 'fSneakSoundsMult' | value '0x3fcccccd' | value_str None
8. ledger line 801 | 0x00c9fa90 | 関数がない未実装 | obj 0xf5e250 | thunk 0xd8aa70 | name 'fSneakSizeBase' | value '0x41a00000' | value_str None
9. ledger line 802 | 0x00c9faf0 | 関数がない未実装 | obj 0xf5e25c | thunk 0xd8aa80 | name 'fSneakActionMult' | value '0x3f800000' | value_str None
10. ledger line 803 | 0x00c9fb50 | 関数がない未実装 | obj 0xf5e268 | thunk 0xd8aa90 | name 'fDetectionSneakLightMod' | value '0x0' | value_str None
11. ledger line 804 | 0x00c9fbb0 | 関数がない未実装 | obj 0xf5e274 | thunk 0xd8aaa0 | name 'fSneakLightMoveMult' | value '0x3c23d70a' | value_str None
12. ledger line 805 | 0x00c9fc10 | 関数がない未実装 | obj 0xf5e280 | thunk 0xd8aab0 | name 'fSneakLightRunMult' | value '0x3e4ccccd' | value_str None
13. ledger line 806 | 0x00c9fc70 | 関数がない未実装 | obj 0xf5e28c | thunk 0xd8aac0 | name 'fSneakSleepBonus' | value '0xbe4ccccd' | value_str None
14. ledger line 807 | 0x00c9fcd0 | 関数がない未実装 | obj 0xf5e298 | thunk 0xd8aad0 | name 'fSneakAlertMod' | value '0x3e4ccccd' | value_str None
15. ledger line 808 | 0x00c9fd30 | 関数がない未実装 | obj 0xf5e2a4 | thunk 0xd8aae0 | name 'fSneakPerceptionSkillMin' | value '0x41200000' | value_str None
16. ledger line 809 | 0x00c9fd90 | 関数がない未実装 | obj 0xf5e2b0 | thunk 0xd8aaf0 | name 'fSneakPerceptionSkillMax' | value '0x42b40000' | value_str None
17. ledger line 810 | 0x00c9fdf0 | 関数がない未実装 | obj 0xf5e2bc | thunk 0xd8ab00 | name 'fSneakExteriorDistanceMult' | value '0x40000000' | value_str None
18. ledger line 811 | 0x00c9fe50 | 関数がない未実装 | obj 0xf5e2c8 | thunk 0xd8ab10 | name 'fSneakDistanceAttenuationExponent' | value '0x40000000' | value_str None
19. ledger line 812 | 0x00c9feb0 | 関数がない未実装 | obj 0xf5e2d4 | thunk 0xd8ab20 | name 'fSneakStealthBoyMult' | value '0x0' | value_str None
20. ledger line 813 | 0x00c9ff10 | 関数がない未実装 | obj 0xf5e2e0 | thunk 0xd8ab30 | name 'fDetectionViewCone' | value '0x433e0000' | value_str None
21. ledger line 814 | 0x00c9ff70 | 関数がない未実装 | obj 0xf5e2ec | thunk 0xd8ab40 | name 'fActorAlertSoundTimer' | value '0x40a00000' | value_str None
22. ledger line 815 | 0x00c9ffd0 | 関数がない未実装 | obj 0xf5e2f8 | thunk 0xd8ab50 | name 'iSoundLevelSilent' | value '0x0' | value_str None

## Generation / sample verification (self-check)
Generated file: 4590 lines, 522 initializers total (500 + 22).
Independent re-read of the exe (verify_sample6.py, separate code path)
for 8 rows spread across the slice (indices 0, 3, 6, 9, 12, 15, 18, 21 —
over a quarter of 22): object VA, thunk VA, name string and value slot
all re-derived from body/record bytes and compared against the GENERATED
file text — 8/8 MATCH.
Naming grep over the generated file (FUN_/DAT_/Cls_/GlobalObjectO2): clean.
Generator re-run reproduces the final file byte-for-byte
(SHA-256 abed4bca8528dec0258f1cc10a8d96da4e29fec87e58688c0ccf78d853c72211
before and after re-run, cmp identical).
Diff vs slice-5 file: insertions only apart from the 2 header count lines
(header now reads 522).

## Extraction (exe bytes only)
22 rows extracted (extract_ga6.py -> ga_slice6.json). Sweep total G-A =
522 (confirmed). Set difference mechanically checked: slices 1–5 (500 VAs)
+ this slice (22 VAs) = exactly the 522 sweep G-A VAs, zero overlap, zero
remainder. Names unique (22/22), no overlap with slices 1–5, all share the
same vtable word 0xdb3a94 as slices 1–5. Bespoke VAs: NONE in this slice.
Type split from exe bytes: 0 string settings / 22 numeric settings.

## Worktree baseline
PC A:\Project\openfo3-s2-w30, branch port/s2-w30.
HEAD verified = 0ceb322 (slice 5 commit), git status clean (no porcelain
output). OK to work.

## Baseline / expected test counts (stated BEFORE running)
Baseline (slice 5 record): cargo test -p fo3_ui = 61 passed / 0 failed.
Test shape derivation: slices 1–5 each added 5 tests (round-trip, duplicate,
numeric readings, name byte-exact, string defaults). This tail has 0 string
settings (all 22 numeric), so the string-defaults test has no slice-6 row
to reference and is not generated; the other 4 tests are generated in the
exact slice shape.
EXPECTED post-change: cargo test -p fo3_ui = 65 passed / 0 failed
(61 baseline + 4 new slice6 tests).

## Target rows (G-A rows 501–522 in ledger order; recorded BEFORE coding)
All 22 verdicts = 関数がない未実装 (unimplemented). Ledger line / VA:
794 0x00c9f7f0, 795 0x00c9f850, 796 0x00c9f8b0, 797 0x00c9f910,
798 0x00c9f970, 799 0x00c9f9d0, 800 0x00c9fa30, 801 0x00c9fa90,
802 0x00c9faf0, 803 0x00c9fb50, 804 0x00c9fbb0, 805 0x00c9fc10,
806 0x00c9fc70, 807 0x00c9fcd0, 808 0x00c9fd30, 809 0x00c9fd90,
810 0x00c9fdf0, 811 0x00c9fe50, 812 0x00c9feb0, 813 0x00c9ff10,
814 0x00c9ff70, 815 0x00c9ffd0.
(Full per-row parameters: step2-scratch-gen-thunk-6/ga_slice6.json and
rowlist.txt.) Generation base file SHA-256 =
f483107125fcbbec6aac11f1999e1328f19ac640c42799e3310317562300a229
(= slice 5's final generated file, confirmed identical).
