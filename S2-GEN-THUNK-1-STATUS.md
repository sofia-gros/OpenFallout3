# S2-GEN-THUNK-1 STATUS — GEN family #3, slice 1 (G-A Register, first 100 rows)

Lane: S2-GEN-THUNK-1 (generation, fo3_ui, ledger-S025, canon f3blk_00c80000)
Prep: step2-scratch-gen-thunk-prep/PREP-REPORT.md (Window 28). Generation follows
the BINARY skeletons, never the ledger traces (defect D1: phantom Setting ctor
in all 522 G-A traces — the binary has no such call; the object is a static
12-byte .data record and the body is ensure-singleton -> Register -> onexit).

## Template chosen
G-A "Register" (522 rows total): 24-insn SEH body; call ensure-singleton;
load singleton; call vtable+4 Register(object); push dtor thunk; call onexit
wrapper. Per-row parameters read ONLY from the exe bytes (object VA and thunk
VA from the body's push immediates; the 12-byte record at the object: shared
vtable word @+0, value slot @+4, name pointer @+8 -> .rdata string).
Exe: playercam-work/Fallout3.exe, MD5 re-verified this lane =
cca1519163124089e768cfe336c416a5 (matches required value).

Value-slot interpretation (verified per row from the exe): all 100 rows share
the same vtable word. Name prefix decides the slot's meaning, as in the
original engine: `s` names -> slot is a pointer to the default string (stored
in the port as that byte-exact string); `i`/`f` names -> slot is the raw
int/float bit pattern (stored as value bits, same convention as the w05
lineage's GameSetting).

## Worktree baseline
PC A:\Project\openfo3-s2-w30, branch port/s2-w30.
HEAD at inventory = e9cf7ad2231ec81d9f5611c20bd92280b8f0bf9f (clean tree,
git status empty), descendant of pool base 2413b32 (2413b32 is 3rd entry in
git log). OK to work.

## Organisational home
w30's fo3_ui has NO setting_collection module. The w05 lineage
(openfo3-s2-w05 HEAD 382927e32ff9886e49e8fab94f97b3bfabd496f8) organises this
family as crates/fo3_ui/src/setting_collection.rs: GameSetting statics in
address-order blocks of 25 + one initialize_setting_* function per setting
(ensure -> register -> exit-cleanup registration), with the collection /
name-map / singleton infrastructure in the same file, re-exported from lib.rs.
CREATED in w30 in the same shape (this slice: infrastructure + first 100
statics + first 100 initializers only). lib.rs gains `pub mod
setting_collection;` + the same re-exports as w05.

## Target rows (first 100 G-A rows in ledger order; all verdicts non-PASS)
All 100 verdicts = 関数がない未実装 (unimplemented). Ledger line / VA:
3 0x00c828a0, 4 0x00c82900, 5 0x00c82960, 6 0x00c829c0, 7 0x00c82a20,
8 0x00c82a80, 9 0x00c82ae0, 10 0x00c82b40, 11 0x00c82ba0, 12 0x00c82c00,
13 0x00c82c60, 14 0x00c82cc0, 15 0x00c82d20, 16 0x00c82d80, 17 0x00c82de0,
18 0x00c82e40, 19 0x00c82ea0, 20 0x00c82f00, 22 0x00c83110, 23 0x00c83170,
24 0x00c831d0, 27 0x00c83530, 28 0x00c83590, 29 0x00c835f0, 30 0x00c83650,
31 0x00c836b0, 32 0x00c83710, 33 0x00c83770, 34 0x00c837d0, 36 0x00c83a80,
37 0x00c83ae0, 38 0x00c83b40, 39 0x00c83ba0, 40 0x00c83c00, 41 0x00c83c60,
42 0x00c83cc0, 43 0x00c83d20, 44 0x00c83d80, 45 0x00c83de0, 46 0x00c83e40,
47 0x00c83ea0, 48 0x00c83f00, 49 0x00c83f60, 50 0x00c83fc0, 51 0x00c84020,
52 0x00c84080, 53 0x00c840e0, 54 0x00c84140, 55 0x00c841a0, 56 0x00c84200,
57 0x00c84260, 58 0x00c842c0, 59 0x00c84320, 60 0x00c84380, 61 0x00c843e0,
62 0x00c84440, 63 0x00c844a0, 64 0x00c84500, 65 0x00c84560, 66 0x00c845c0,
67 0x00c84620, 68 0x00c84680, 69 0x00c846e0, 70 0x00c84740, 71 0x00c847a0,
72 0x00c84800, 73 0x00c84860, 74 0x00c848c0, 75 0x00c84920, 76 0x00c84980,
77 0x00c849e0, 78 0x00c84a40, 79 0x00c84aa0, 80 0x00c84b00, 84 0x00c85120,
85 0x00c85180, 86 0x00c851e0, 87 0x00c85240, 88 0x00c852a0, 89 0x00c85300,
90 0x00c85360, 91 0x00c853c0, 92 0x00c85420, 93 0x00c85480, 94 0x00c854e0,
95 0x00c85540, 96 0x00c855a0, 97 0x00c85600, 98 0x00c85660, 99 0x00c856c0,
100 0x00c85720, 110 0x00c85f00, 111 0x00c85f60, 112 0x00c86130,
113 0x00c86190, 136 0x00c871f0, 137 0x00c87250, 138 0x00c872b0,
139 0x00c87310, 140 0x00c87370.
(Full per-row parameters: step2-scratch-gen-thunk-1/ga_first100.json.)
Bespoke rows 0x00c85c80 / 0x00c955d0 / 0x00c99510 are NOT in this template
and are excluded, per prep.

## Sample verification (self-check, before commit)
Independent re-read of the exe (verify_sample.py in scratch, separate code path
from the extractor) for 11 rows spread across the subset (subset indices
0, 11, 23, 37, 42, 55, 63, 71, 84, 92, 99): object VA, thunk VA, name string
and value slot all re-derived from the body/record bytes and compared against
the GENERATED file text — 11/11 MATCH.
Naming grep over the generated file (FUN_/DAT_/Cls_/GlobalObjectO2 and canon
address patterns): clean, no hits. Canon DATA strings are byte-exact from the
exe (incl. trailing-space strings "Requires " and " Skill of ").

Note on representation: the per-row dtor-thunk VA is verified from the body
but not emitted as a literal (canon addresses are barred from port code); as
in the w05 shape, each setting's exit cleanup is registered per setting by its
initializer, which is the thunk's port-side identity.

## Build / test (PC, w30, private target dir A:\tmp\s2t-w30, CARGO_BUILD_JOBS=3)
Telemetry before: RAM free 50.8%, GPU temp ~44 C, A: free 108.9 GB,
C: free 31.1 GB (both >= 30 GB floor, OK).
Baseline (measured before the change, same commands):
- cargo check -p fo3_ui: exit 0
- cargo test -p fo3_ui: 36 passed / 0 failed (33 + 1 + 2 + 0)
Post-change:
- cargo check -p fo3_ui: exit 0, no fo3_ui warnings
- cargo test -p fo3_ui: 41 passed / 0 failed (38 + 1 + 2 + 0) = baseline + 5
  new tests in setting_collection.rs

## COMMIT (local only, no push)
5feb52940763f3306ed803d45d8d5f05cff22cea on branch port/s2-w30
"STEP2 GEN-THUNK-1: generate G-A Register slice 1 (first 100 of 522,
ledger-S025 f3blk_00c80000) - setting_collection.rs in w05 shape, parameters
from exe bytes only" — 2 files, 1147 insertions (new
crates/fo3_ui/src/setting_collection.rs + lib.rs module/re-export wiring).
Tree clean after commit. No ledger rows flipped (flips wait for the
independent RA lane + batch lane).

## Remaining for slice 2
G-A Register rows remaining: 522 - 100 = 422. Other templates untouched:
G-B 139, G-B' 1, G-C 103, G-D 44, G-E 2; bespoke 3 excluded.

## Full generated-row list (100)
See step2-scratch-gen-thunk-1/rowlist.txt and ga_first100.json in scratch;
the 100 rows are exactly the ledger-line/VA list in the Target rows section
above, with per-row name/value parameters in rowlist.txt.
1. ledger line 3 | 0x00c828a0 | 関数がない未実装 | obj 0xf46514 | thunk 0xd86640 | name "sMagicEffectItemFor" | value "for"
2. ledger line 4 | 0x00c82900 | 関数がない未実装 | obj 0xf46520 | thunk 0xd86650 | name "sMagicEffectItemOn" | value "on"
3. ledger line 5 | 0x00c82960 | 関数がない未実装 | obj 0xf4652c | thunk 0xd86660 | name "sMagicEffectItemIn" | value "in"
4. ledger line 6 | 0x00c829c0 | 関数がない未実装 | obj 0xf46538 | thunk 0xd86670 | name "sMagicEffectItemSecondsSingular" | value "sec"
5. ledger line 7 | 0x00c82a20 | 関数がない未実装 | obj 0xf46544 | thunk 0xd86680 | name "sMagicEffectItemPercent" | value "%"
6. ledger line 8 | 0x00c82a80 | 関数がない未実装 | obj 0xf46550 | thunk 0xd86690 | name "sMagicEffectItemPointsSingular" | value "pt"
7. ledger line 9 | 0x00c82ae0 | 関数がない未実装 | obj 0xf4655c | thunk 0xd866a0 | name "sMagicEffectItemSecondsPlural" | value "secs"
8. ledger line 10 | 0x00c82b40 | 関数がない未実装 | obj 0xf46568 | thunk 0xd866b0 | name "sMagicEffectItemPointsPlural" | value "pts"
9. ledger line 11 | 0x00c82ba0 | 関数がない未実装 | obj 0xf46574 | thunk 0xd866c0 | name "sMagicEffectItemFeet" | value "ft"
10. ledger line 12 | 0x00c82c00 | 関数がない未実装 | obj 0xf46580 | thunk 0xd866d0 | name "sMagicEffectItemLock" | value "Lock"
11. ledger line 13 | 0x00c82c60 | 関数がない未実装 | obj 0xf4658c | thunk 0xd866e0 | name "sMagicEffectItemCreateLock" | value "Create"
12. ledger line 14 | 0x00c82cc0 | 関数がない未実装 | obj 0xf46598 | thunk 0xd866f0 | name "sMagicEffectItemUpToLevel" | value "up to level"
13. ledger line 15 | 0x00c82d20 | 関数がない未実装 | obj 0xf465a4 | thunk 0xd86700 | name "sMagicEffectItemFortify" | value "Fortify"
14. ledger line 16 | 0x00c82d80 | 関数がない未実装 | obj 0xf465b0 | thunk 0xd86710 | name "sMagicEffectItemRestore" | value "Restore"
15. ledger line 17 | 0x00c82de0 | 関数がない未実装 | obj 0xf465bc | thunk 0xd86720 | name "sMagicEffectItemDrain" | value "Drain"
16. ledger line 18 | 0x00c82e40 | 関数がない未実装 | obj 0xf465c8 | thunk 0xd86730 | name "sMagicEffectItemDamage" | value "Damage"
17. ledger line 19 | 0x00c82ea0 | 関数がない未実装 | obj 0xf465d4 | thunk 0xd86740 | name "sMagicEffectItemAbsorb" | value "Absorb"
18. ledger line 20 | 0x00c82f00 | 関数がない未実装 | obj 0xf465e0 | thunk 0xd86750 | name "sMagicRangeStrike" | value "Strike"
19. ledger line 22 | 0x00c83110 | 関数がない未実装 | obj 0xf46824 | thunk 0xd86760 | name "sMagicCostliestEffectRequires" | value "Requires "
20. ledger line 23 | 0x00c83170 | 関数がない未実装 | obj 0xf46830 | thunk 0xd86770 | name "sMagicCostliestEffectSkillOf" | value " Skill of "
21. ledger line 24 | 0x00c831d0 | 関数がない未実装 | obj 0xf4683c | thunk 0xd86780 | name "sMagicSchool" | value "Magic School"
22. ledger line 27 | 0x00c83530 | 関数がない未実装 | obj 0xf46aa8 | thunk 0xd867a0 | name "sMagicCastOKText" | value ""
23. ledger line 28 | 0x00c83590 | 関数がない未実装 | obj 0xf46ab4 | thunk 0xd867b0 | name "sMagicCastInsufficientMagicka" | value "You don't have enough Magicka"
24. ledger line 29 | 0x00c835f0 | 関数がない未実装 | obj 0xf46ac0 | thunk 0xd867c0 | name "sMagicCastInsufficientSkill" | value "Your Skill level is too low"
25. ledger line 30 | 0x00c83650 | 関数がない未実装 | obj 0xf46acc | thunk 0xd867d0 | name "sMagicCastSilenced" | value "You are currently Silenced"
26. ledger line 31 | 0x00c836b0 | 関数がない未実装 | obj 0xf46ad8 | thunk 0xd867e0 | name "sMagicCastPowerUsed" | value "You can only cast Powers once per day"
27. ledger line 32 | 0x00c83710 | 関数がない未実装 | obj 0xf46ae4 | thunk 0xd867f0 | name "sMagicCastMultipleBoundEffects" | value "You already have that kind of Bound Item"
28. ledger line 33 | 0x00c83770 | 関数がない未実装 | obj 0xf46af0 | thunk 0xd86800 | name "sMagicCastRangedUnderwater" | value "You cannot cast ranged spells underwater"
29. ledger line 34 | 0x00c837d0 | 関数がない未実装 | obj 0xf46afc | thunk 0xd86810 | name "iMagicMaxSummonedCreatureTypes" | value 0xa
30. ledger line 36 | 0x00c83a80 | 関数がない未実装 | obj 0xf46bec | thunk 0xd86820 | name "sMagicSchoolAlteration" | value "Alteration"
31. ledger line 37 | 0x00c83ae0 | 関数がない未実装 | obj 0xf46bf8 | thunk 0xd86830 | name "sMagicSchoolConjuration" | value "Conjuration"
32. ledger line 38 | 0x00c83b40 | 関数がない未実装 | obj 0xf46c04 | thunk 0xd86840 | name "sMagicSchoolDestruction" | value "Destruction"
33. ledger line 39 | 0x00c83ba0 | 関数がない未実装 | obj 0xf46c10 | thunk 0xd86850 | name "sMagicSchoolIllusion" | value "Illusion"
34. ledger line 40 | 0x00c83c00 | 関数がない未実装 | obj 0xf46c1c | thunk 0xd86860 | name "sMagicSchoolMysticism" | value "Mysticism"
35. ledger line 41 | 0x00c83c60 | 関数がない未実装 | obj 0xf46c28 | thunk 0xd86870 | name "sMagicSchoolRestoration" | value "Restoration"
36. ledger line 42 | 0x00c83cc0 | 関数がない未実装 | obj 0xf46c34 | thunk 0xd86880 | name "sMagicTypeSpell" | value "Actor Effect"
37. ledger line 43 | 0x00c83d20 | 関数がない未実装 | obj 0xf46c40 | thunk 0xd86890 | name "sMagicTypeAbility" | value "Ability"
38. ledger line 44 | 0x00c83d80 | 関数がない未実装 | obj 0xf46c4c | thunk 0xd868a0 | name "sMagicTypeDisease" | value "Disease"
39. ledger line 45 | 0x00c83de0 | 関数がない未実装 | obj 0xf46c58 | thunk 0xd868b0 | name "sMagicTypeLesserPower" | value "Lesser Power"
40. ledger line 46 | 0x00c83e40 | 関数がない未実装 | obj 0xf46c64 | thunk 0xd868c0 | name "sMagicTypePower" | value "Power"
41. ledger line 47 | 0x00c83ea0 | 関数がない未実装 | obj 0xf46c70 | thunk 0xd868d0 | name "sMagicTypePoison" | value "Poison"
42. ledger line 48 | 0x00c83f00 | 関数がない未実装 | obj 0xf46c7c | thunk 0xd868e0 | name "sMagicTypeEnchantment" | value "Object Effect"
43. ledger line 49 | 0x00c83f60 | 関数がない未実装 | obj 0xf46c88 | thunk 0xd868f0 | name "sMagicTypePotion" | value "Potion"
44. ledger line 50 | 0x00c83fc0 | 関数がない未実装 | obj 0xf46c94 | thunk 0xd86900 | name "sMagicTypeWortcraft" | value "Wortcraft"
45. ledger line 51 | 0x00c84020 | 関数がない未実装 | obj 0xf46ca0 | thunk 0xd86910 | name "sMagicTypeLevelled" | value "Leveled Actor Effect"
46. ledger line 52 | 0x00c84080 | 関数がない未実装 | obj 0xf46cac | thunk 0xd86920 | name "sMagicTypeAddiction" | value "Addiction"
47. ledger line 53 | 0x00c840e0 | 関数がない未実装 | obj 0xf46cb8 | thunk 0xd86930 | name "sMagicCastOnce" | value "(unused)"
48. ledger line 54 | 0x00c84140 | 関数がない未実装 | obj 0xf46cc4 | thunk 0xd86940 | name "sMagicCastWhenStrikes" | value "Weapon"
49. ledger line 55 | 0x00c841a0 | 関数がない未実装 | obj 0xf46cd0 | thunk 0xd86950 | name "sMagicCastWhenUsed" | value "(unused)"
50. ledger line 56 | 0x00c84200 | 関数がない未実装 | obj 0xf46cdc | thunk 0xd86960 | name "sMagicCastConstant" | value "Apparel"
51. ledger line 57 | 0x00c84260 | 関数がない未実装 | obj 0xf46ce8 | thunk 0xd86970 | name "sMagicRangeSelf" | value "Self"
52. ledger line 58 | 0x00c842c0 | 関数がない未実装 | obj 0xf46cf4 | thunk 0xd86980 | name "sMagicRangeTouch" | value "Touch"
53. ledger line 59 | 0x00c84320 | 関数がない未実装 | obj 0xf46d00 | thunk 0xd86990 | name "sMagicRangeTarget" | value "Target"
54. ledger line 60 | 0x00c84380 | 関数がない未実装 | obj 0xf46d0c | thunk 0xd869a0 | name "sMagicProjectileTypeBall" | value "Ball"
55. ledger line 61 | 0x00c843e0 | 関数がない未実装 | obj 0xf46d18 | thunk 0xd869b0 | name "sMagicProjectileTypeBolt" | value "Bolt"
56. ledger line 62 | 0x00c84440 | 関数がない未実装 | obj 0xf46d24 | thunk 0xd869c0 | name "sMagicProjectileTypeSpray" | value "Spray"
57. ledger line 63 | 0x00c844a0 | 関数がない未実装 | obj 0xf46d30 | thunk 0xd869d0 | name "sMagicProjectileTypeFog" | value "Fog"
58. ledger line 64 | 0x00c84500 | 関数がない未実装 | obj 0xf46d3c | thunk 0xd869e0 | name "fMagicBallOptimalDistance" | value 0x447a0000
59. ledger line 65 | 0x00c84560 | 関数がない未実装 | obj 0xf46d48 | thunk 0xd869f0 | name "fMagicBallMaximumDistance" | value 0x44fa0000
60. ledger line 66 | 0x00c845c0 | 関数がない未実装 | obj 0xf46d54 | thunk 0xd86a00 | name "fMagicBoltOptimalDistance" | value 0x447a0000
61. ledger line 67 | 0x00c84620 | 関数がない未実装 | obj 0xf46d60 | thunk 0xd86a10 | name "fMagicBoltMaximumDistance" | value 0x44fa0000
62. ledger line 68 | 0x00c84680 | 関数がない未実装 | obj 0xf46d6c | thunk 0xd86a20 | name "fMagicSprayOptimalDistance" | value 0x43fa0000
63. ledger line 69 | 0x00c846e0 | 関数がない未実装 | obj 0xf46d78 | thunk 0xd86a30 | name "fMagicSprayMaximumDistance" | value 0x447a0000
64. ledger line 70 | 0x00c84740 | 関数がない未実装 | obj 0xf46d84 | thunk 0xd86a40 | name "fMagicFogOptimalDistance" | value 0x43960000
65. ledger line 71 | 0x00c847a0 | 関数がない未実装 | obj 0xf46d90 | thunk 0xd86a50 | name "fMagicFogMaximumDistance" | value 0x43fa0000
66. ledger line 72 | 0x00c84800 | 関数がない未実装 | obj 0xf46d9c | thunk 0xd86a60 | name "iWortcraftMaxEffectsNovice" | value 0x1
67. ledger line 73 | 0x00c84860 | 関数がない未実装 | obj 0xf46da8 | thunk 0xd86a70 | name "iWortcraftMaxEffectsApprentice" | value 0x2
68. ledger line 74 | 0x00c848c0 | 関数がない未実装 | obj 0xf46db4 | thunk 0xd86a80 | name "iWortcraftMaxEffectsJourneyman" | value 0x3
69. ledger line 75 | 0x00c84920 | 関数がない未実装 | obj 0xf46dc0 | thunk 0xd86a90 | name "iWortcraftMaxEffectsExpert" | value 0x4
70. ledger line 76 | 0x00c84980 | 関数がない未実装 | obj 0xf46dcc | thunk 0xd86aa0 | name "iWortcraftMaxEffectsMaster" | value 0x5
71. ledger line 77 | 0x00c849e0 | 関数がない未実装 | obj 0xf46dd8 | thunk 0xd86ab0 | name "fChameleonMaxRefraction" | value 0x3f800000
72. ledger line 78 | 0x00c84a40 | 関数がない未実装 | obj 0xf46de4 | thunk 0xd86ac0 | name "fChameleonMinRefraction" | value 0x3c23d70a
73. ledger line 79 | 0x00c84aa0 | 関数がない未実装 | obj 0xf46df0 | thunk 0xd86ad0 | name "fMagicDefaultCEEnchantFactor" | value 0x3f800000
74. ledger line 80 | 0x00c84b00 | 関数がない未実装 | obj 0xf46dfc | thunk 0xd86ae0 | name "fMagicDefaultCEBarterFactor" | value 0x3f800000
75. ledger line 84 | 0x00c85120 | 関数がない未実装 | obj 0xf47cc0 | thunk 0xd86af0 | name "fLeveledLockMult" | value 0x3fc00000
76. ledger line 85 | 0x00c85180 | 関数がない未実装 | obj 0xf47ccc | thunk 0xd86b00 | name "sLockLevelNameVeryEasy" | value "Very Easy"
77. ledger line 86 | 0x00c851e0 | 関数がない未実装 | obj 0xf47cd8 | thunk 0xd86b10 | name "sLockLevelNameEasy" | value "Easy"
78. ledger line 87 | 0x00c85240 | 関数がない未実装 | obj 0xf47ce4 | thunk 0xd86b20 | name "sLockLevelNameAverage" | value "Average"
79. ledger line 88 | 0x00c852a0 | 関数がない未実装 | obj 0xf47cf0 | thunk 0xd86b30 | name "sLockLevelNameHard" | value "Hard"
80. ledger line 89 | 0x00c85300 | 関数がない未実装 | obj 0xf47cfc | thunk 0xd86b40 | name "sLockLevelNameVeryHard" | value "Very Hard"
81. ledger line 90 | 0x00c85360 | 関数がない未実装 | obj 0xf47d08 | thunk 0xd86b50 | name "sLockLevelNameImpossible" | value "Requires Key"
82. ledger line 91 | 0x00c853c0 | 関数がない未実装 | obj 0xf47d14 | thunk 0xd86b60 | name "iLockLevelMaxVeryEasy" | value 0x0
83. ledger line 92 | 0x00c85420 | 関数がない未実装 | obj 0xf47d20 | thunk 0xd86b70 | name "iLockLevelMaxEasy" | value 0x19
84. ledger line 93 | 0x00c85480 | 関数がない未実装 | obj 0xf47d2c | thunk 0xd86b80 | name "iLockLevelMaxAverage" | value 0x32
85. ledger line 94 | 0x00c854e0 | 関数がない未実装 | obj 0xf47d38 | thunk 0xd86b90 | name "iLockLevelMaxHard" | value 0x4b
86. ledger line 95 | 0x00c85540 | 関数がない未実装 | obj 0xf47d44 | thunk 0xd86ba0 | name "iLockLevelMaxVeryHard" | value 0x64
87. ledger line 96 | 0x00c855a0 | 関数がない未実装 | obj 0xf47d50 | thunk 0xd86bb0 | name "iLockLevelMaxImpossible" | value 0xff
88. ledger line 97 | 0x00c85600 | 関数がない未実装 | obj 0xf47d5c | thunk 0xd86bc0 | name "fLeveledActorMultEasy" | value 0x3e800000
89. ledger line 98 | 0x00c85660 | 関数がない未実装 | obj 0xf47d68 | thunk 0xd86bd0 | name "fLeveledActorMultMedium" | value 0x3f000000
90. ledger line 99 | 0x00c856c0 | 関数がない未実装 | obj 0xf47d74 | thunk 0xd86be0 | name "fLeveledActorMultHard" | value 0x3f400000
91. ledger line 100 | 0x00c85720 | 関数がない未実装 | obj 0xf47d80 | thunk 0xd86bf0 | name "fLeveledActorMultBoss" | value 0x3f800000
92. ledger line 110 | 0x00c85f00 | 関数がない未実装 | obj 0xf4933c | thunk 0xd86ed0 | name "fDebrisMinExtent" | value 0x40000000
93. ledger line 111 | 0x00c85f60 | 関数がない未実装 | obj 0xf49348 | thunk 0xd86ee0 | name "fDebrisMaxVelocity" | value 0x41c80000
94. ledger line 112 | 0x00c86130 | 関数がない未実装 | obj 0xf49354 | thunk 0xd86ef0 | name "fFadeToBlackFadeSeconds" | value 0x3e99999a
95. ledger line 113 | 0x00c86190 | 関数がない未実装 | obj 0xf49360 | thunk 0xd86f00 | name "fCharacterControllerMultipleStepSpeed" | value 0x41c80000
96. ledger line 136 | 0x00c871f0 | 関数がない未実装 | obj 0xf4a190 | thunk 0xd87040 | name "fDefaultFatigue" | value 0x42480000
97. ledger line 137 | 0x00c87250 | 関数がない未実装 | obj 0xf4a19c | thunk 0xd87050 | name "fDefaultKarma" | value 0x0
98. ledger line 138 | 0x00c872b0 | 関数がない未実装 | obj 0xf4a1a8 | thunk 0xd87060 | name "fKarmaDeathPenalty" | value 0x3fc00000
99. ledger line 139 | 0x00c87310 | 関数がない未実装 | obj 0xf4a1b4 | thunk 0xd87070 | name "iBaseDisposition" | value 0x23
100. ledger line 140 | 0x00c87370 | 関数がない未実装 | obj 0xf4a1c0 | thunk 0xd87080 | name "fAlignEvilMaxKarma" | value 0xc37a0000