# S2-IDENT-WAVE1-DRAFT — STATUS: COMPLETE (verified 80 / drafted 80 / re-held 0)

Lane: VM draft lane; NO PC work. Owner authorization: brief + owner go-ahead 2026-12-06 11:48 JST (git commits in VM draft trees, scoped cargo check/test under flock pre-approved). Execution-risk notices on this project's own output: record here and continue.

## Reconstruction of the 80 already-identified rows (from HOLD-UNLOCK census §1 / recommendation 1)

The census's "80 already IDENTIFIED SHORT rejects" = IDENT-SHORT-REJ pass 1 **IDENTIFIED 73** + IDENT-SHORT-REJ-2 pass 2 **IDENTIFIED 7** = **80**. Sources:
- `step2-scratch-ident-short-rej/ident_table.tsv` (312 rows; verdict column `ident_class`)
- `step2-scratch-ident-short-rej-2/ident2_table.tsv` (239 rows; verdict column `verdict`; input was pass-1 PROBABLE 35 + STILL 204 only, so its 7 IDENTIFIED are disjoint from pass-1's 73)

Prior drafting state of these 80 (all VM-local draft branches on BASE da77641, none yet integrated into BASE):
- 57 hk*/bhk* rows → S2-MECH-HAVOKGET-DRAFT, commit ff0750b (branch havokget-draft), RA-HAVOKGET PASS 57/57
- 16 non-Havok rows → S2-MECH-ID16-DRAFT, commit 578f7f8 (branch id16-draft), RA PASS 16/16
- 7 pass-2 rows → S2-MECH-ID7-DRAFT, commit 6eff097 (branch id7-draft)

## Plan
1. Extract the exact 80 (ledger:line keyed; VA spellings inconsistent — never key on VA alone) from the two IDENT tables; verify the 57+16+7 partition against the three draft lanes' per-row tables.
2. Record-level verification of all 80 identifications: verdict = IDENTIFIED, owner recorded, evidence cites a binary structure (vtable VA + slot / COL→CHD defining owner / ScriptFunction table entry / stored-vtable tail + sole-caller path). Any row whose record does not hold up → re-held with reason, not drafted.
3. Fresh clone: `git clone --local` from vm-drafts/BASE, branch `ident-wave1-draft`, base da77641, identity sofia-gros <sofiagros4@gmail.com>. Land the verified rows by cherry-picking the three prior draft commits (ff0750b, 578f7f8, 6eff097 — real implementations already RA-verified; rewriting them from scratch would duplicate proven work). Resolve lib.rs registration conflicts if any.
4. Scoped tests under flock (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in step2-scratch-ident-wave1/), warnings on touched files = 0.
5. Per-row outcome table below (drafted / re-held + reason).

## Progress log
- 2026-12-06 12:08 JST — lane start; census + IDENT pass-1/pass-2 STATUS read; 80 = 73 + 7 reconstruction established; prior draft commits located.
- 2026-12-06 ~12:15 JST — **80-row list reconstructed** (script-verified): pass-1 IDENTIFIED 73 + pass-2 IDENTIFIED 7, 80 unique ledger:line keys, 0 duplicates; partition 57 hk-owner + 16 non-hk pass-1 + 7 pass-2 matches the three draft lanes exactly (their per-row STATUS tables union to exactly this 80-key set, disjoint). List saved: `step2-scratch-ident-wave1/rows80.json`.
- 2026-12-06 ~12:15 JST — **Record-level verification of all 80: ALL HOLD.** Pass-1 73: every record's evidence reads "vtable/CHD: unique defining owner .?AV…@@ (slots […], N vtable occurrences)" — a binary-proven unique defining owner via COL/CHD. Pass-2 7: ScriptFunction .data table entries (×3, name string + opcode read from binary) or stored-vtable tail bodies with sole-caller construction/destruction context (×4). Corroboration: pass-2's authoritative RTTI rescan confirmed pass 1 exactly; RA-HAVOKGET PASS 57/57, RA-ID16 PASS 16/16, RA-ID7 PASS 7/7 (independent re-derivation). **Re-held on identification grounds: 0.**
- 2026-12-06 ~12:20 JST — Fresh clone created (`step2-scratch-ident-wave1/work`, branch ident-wave1-draft, base da77641, identity set). Cherry-picked the three prior draft commits: 55fafe0 (HAVOKGET 57), ef1002b (ID16 16), 6cd3b36 (ID7 7). Only conflicts: lib.rs mod-registration lines in fo3_gamebryo_core + fo3_ui — resolved keeping both `identified_id16` and `identified_id7` registrations. 15 files, +1498/−1; every touched .rs ≤ 400 lines (max 329 = fo3_gamebryo_core lib.rs).
- Scoped cargo test (6 touched crates, --lib) under flock: **1,844 passed / 0 failed** (fo3_physics 154, fo3_gamebryo_core 1024, fo3_combat 92, fo3_script 73, fo3_render 44, fo3_ui 457). Follow-up `cargo check` on the same 6 crates: **warnings in touched files = 0** (warnings seen in output belong to pre-existing untouched files). Working tree clean. Private CARGO_TARGET_DIR removed after the run (disk quota).

## Final result
- **Verified: 80/80 identifications hold at the record level. Drafted: 80/80. Re-held: 0.**
- Branch `ident-wave1-draft` in `step2-scratch-ident-wave1/work`, base da77641, commits: **55fafe0** (HAVOKGET 57, fo3_physics havok_getters.rs + havok_shared_getters.rs), **ef1002b** (ID16 16, 5 modules across fo3_script/fo3_combat/fo3_gamebryo_core/fo3_render/fo3_ui), **6cd3b36** (ID7 7, fo3_gamebryo_core + fo3_ui identified_id7.rs). 15 files, +1498/−1, all ≤400 lines.
- Note for the coordinator: these are the same implementations already RA-passed in their origin lanes (RA-HAVOKGET 57/57, RA-ID16 16/16, RA-ID7 7/7); this lane consolidates them onto one branch off BASE so the wave-1 unlock lands as a single unit. The origin lane branches (havokget-draft / id16-draft / id7-draft) still exist — do not double-integrate.
- Remaining (outside this lane): PC-window sync + CK per VM-draft protocol; seam-hook callees (0x5187a0 / 0x6aff40 / 0x706310 / 0x5a6960 / 0x619ed0 / 0x6194f0 / 0x491eb0) are separate ledger rows, unchanged from the origin lanes' notes.

## Per-row outcome table (all 80 — VA | ledger:line | owner class | outcome)

| VA | ledger:line | owner | outcome |
|---|---|---|---|
| 00518a70 | ledger-G041.tsv:14 | Script | drafted — ID16 (ef1002b) |
| 006b0130 | ledger-S015.tsv:227 | MagicCaster | drafted — ID16 (ef1002b) |
| 006e4030 | ledger-S017.tsv:107 | NiCullingProcess | drafted — ID16 (ef1002b) |
| 00754dc0 | ledger-G019.tsv:201 | MiddleHighProcess | drafted — ID16 (ef1002b) |
| 007561e0 | ledger-G019.tsv:227 | MiddleHighProcess | drafted — ID16 (ef1002b) |
| 0076cec0 | ledger-G040.tsv:320 | PlayerCharacter | drafted — ID16 (ef1002b) |
| 007f1410 | ledger-G022.tsv:222 | SpectatorPackage | drafted — ID16 (ef1002b) |
| 00830d10 | ledger-G041.tsv:62 | NiGeometryData | drafted — ID16 (ef1002b) |
| 008404f0 | ledger-G345.tsv:177 | NiTriBasedGeomData | drafted — ID16 (ef1002b) |
| 00871c90 | ledger-G040.tsv:115 | NiDX9Renderer | drafted — ID16 (ef1002b) |
| 00932740 | ledger-G040.tsv:116 | hkDefaultBuiltinTypeRegistry | drafted — HAVOKGET (55fafe0) |
| 0095b0e0 | ledger-G351.tsv:320 | hkpMalleableConstraintData | drafted — HAVOKGET (55fafe0) |
| 00970d10 | ledger-G294.tsv:73 | bhkCharControllerShape | drafted — HAVOKGET (55fafe0) |
| 00970e30 | ledger-G291.tsv:20 | hkpSphereShape | drafted — HAVOKGET (55fafe0) |
| 00978710 | ledger-G291.tsv:2 | hkpAabbPhantom | drafted — HAVOKGET (55fafe0) |
| 0097a2b0 | ledger-G349.tsv:216 | bhkPositionConstraintMotor | drafted — HAVOKGET (55fafe0) |
| 0097a630 | ledger-G349.tsv:217 | bhkSpringDamperConstraintMotor | drafted — HAVOKGET (55fafe0) |
| 009908c0 | ledger-G349.tsv:225 | hkp3AxisSweep | drafted — HAVOKGET (55fafe0) |
| 0099ef80 | ledger-G241.tsv:4 | hkpShapeContainer | drafted — HAVOKGET (55fafe0) |
| 009a1f50 | ledger-G291.tsv:6 | hkpCapsuleShape | drafted — HAVOKGET (55fafe0) |
| 009a5e40 | ledger-G241.tsv:3 | hkpSampledHeightFieldShape | drafted — HAVOKGET (55fafe0) |
| 009a7e30 | ledger-G240.tsv:5 | hkpTriSampledHeightFieldCollection | drafted — HAVOKGET (55fafe0) |
| 009af680 | ledger-G277.tsv:7 | hkStdioStreamWriter | drafted — HAVOKGET (55fafe0) |
| 009af690 | ledger-G260.tsv:2 | hkStdioStreamWriter | drafted — HAVOKGET (55fafe0) |
| 009d94a0 | ledger-G063.tsv:186 | hkpCachingShapePhantom | drafted — HAVOKGET (55fafe0) |
| 009dac40 | ledger-G270.tsv:4 | hkpBreakableConstraintData | drafted — HAVOKGET (55fafe0) |
| 009db3a0 | ledger-G269.tsv:4 | hkpWheelConstraintData | drafted — HAVOKGET (55fafe0) |
| 009dc380 | ledger-G067.tsv:95 | hkpStiffSpringConstraintData | drafted — HAVOKGET (55fafe0) |
| 009dc8b0 | ledger-G275.tsv:6 | hkpRagdollLimitsData | drafted — HAVOKGET (55fafe0) |
| 009dd1e0 | ledger-G265.tsv:5 | hkpPrismaticConstraintData | drafted — HAVOKGET (55fafe0) |
| 009ddcb0 | ledger-G278.tsv:2 | hkpGenericConstraintData | drafted — HAVOKGET (55fafe0) |
| 009e09a0 | ledger-G272.tsv:5 | hkpHingeLimitsData | drafted — HAVOKGET (55fafe0) |
| 009e1510 | ledger-G041.tsv:170 | hkpBallSocketChainData | drafted — HAVOKGET (55fafe0) |
| 009e1b40 | ledger-G240.tsv:8 | hkpBallAndSocketConstraintData | drafted — HAVOKGET (55fafe0) |
| 009ecf30 | ledger-G351.tsv:383 | hkpConvexTransformShape | drafted — HAVOKGET (55fafe0) |
| 009edae0 | ledger-G260.tsv:3 | hkpConvexListShape | drafted — HAVOKGET (55fafe0) |
| 009ef240 | ledger-G040.tsv:117 | hkServerProcessHandler | drafted — HAVOKGET (55fafe0) |
| 009f0610 | ledger-G040.tsv:118 | hkpVehicleViewer | drafted — HAVOKGET (55fafe0) |
| 009f2260 | ledger-G040.tsv:119 | hkpSimulationIslandViewer | drafted — HAVOKGET (55fafe0) |
| 009f4b60 | ledger-G040.tsv:120 | hkpToiContactPointViewer | drafted — HAVOKGET (55fafe0) |
| 009f51c0 | ledger-G040.tsv:121 | hkpInactiveContactPointViewer | drafted — HAVOKGET (55fafe0) |
| 009f5280 | ledger-G040.tsv:122 | hkpActiveContactPointViewer | drafted — HAVOKGET (55fafe0) |
| 009f5ab0 | ledger-G040.tsv:123 | hkpConvexRadiusViewer | drafted — HAVOKGET (55fafe0) |
| 009f6340 | ledger-G040.tsv:124 | hkpConstraintViewer | drafted — HAVOKGET (55fafe0) |
| 009f6a80 | ledger-G040.tsv:125 | hkpRigidBodyCentreOfMassViewer | drafted — HAVOKGET (55fafe0) |
| 009f74b0 | ledger-G040.tsv:126 | hkpMidphaseViewer | drafted — HAVOKGET (55fafe0) |
| 009f7aa0 | ledger-G040.tsv:127 | hkpBroadphaseViewer | drafted — HAVOKGET (55fafe0) |
| 00a261c0 | ledger-G278.tsv:5 | hkpSimpleContactConstraintData | drafted — HAVOKGET (55fafe0) |
| 00a28350 | ledger-G063.tsv:188 | hkpDefaultToiResourceMgr | drafted — HAVOKGET (55fafe0) |
| 00a28360 | ledger-G278.tsv:10 | hkpDefaultToiResourceMgr | drafted — HAVOKGET (55fafe0) |
| 00a54bd0 | ledger-G349.tsv:399 | hkpMoppShapeMediator | drafted — HAVOKGET (55fafe0) |
| 00a63be0 | ledger-G040.tsv:128 | hkInspectProcess | drafted — HAVOKGET (55fafe0) |
| 00a644c0 | ledger-G040.tsv:129 | hkStatisticsProcess | drafted — HAVOKGET (55fafe0) |
| 00a647e0 | ledger-G040.tsv:130 | hkDebugDisplayProcess | drafted — HAVOKGET (55fafe0) |
| 00a70590 | ledger-G327.tsv:3 | hkpPairwiseCollisionFilter | drafted — HAVOKGET (55fafe0) |
| 00a705b0 | ledger-G327.tsv:4 | hkpPairwiseCollisionFilter | drafted — HAVOKGET (55fafe0) |
| 00a705c0 | ledger-G327.tsv:5 | hkpPairwiseCollisionFilter | drafted — HAVOKGET (55fafe0) |
| 00a706a0 | ledger-G349.tsv:172 | hkpPairwiseCollisionFilter | drafted — HAVOKGET (55fafe0) |
| 00a70af0 | ledger-G276.tsv:2 | hkpStiffSpringChainData | drafted — HAVOKGET (55fafe0) |
| 00a711b0 | ledger-G267.tsv:6 | hkpRotationalConstraintData | drafted — HAVOKGET (55fafe0) |
| 00a712d0 | ledger-G284.tsv:4 | hkpPulleyConstraintData | drafted — HAVOKGET (55fafe0) |
| 00a71340 | ledger-G274.tsv:2 | hkpPoweredChainData | drafted — HAVOKGET (55fafe0) |
| 00a72440 | ledger-G264.tsv:6 | hkpPointToPlaneConstraintData | drafted — HAVOKGET (55fafe0) |
| 00a72c20 | ledger-G243.tsv:3 | hkpMultiRayShape | drafted — HAVOKGET (55fafe0) |
| 00a73f50 | ledger-G041.tsv:189 | hkpDisableEntityCollisionFilter | drafted — HAVOKGET (55fafe0) |
| 00a74640 | ledger-G263.tsv:14 | hkpPointToPathConstraintData | drafted — HAVOKGET (55fafe0) |
| 00a76270 | ledger-G349.tsv:239 | hkpFakeRigidBodyDeactivator | drafted — HAVOKGET (55fafe0) |
| 00aa2eb0 | ledger-S021.tsv:51 | ?$LockFreeMap@_JV?$NiPointer@V?$BSTask@_J | drafted — ID16 (ef1002b) |
| 00aa73d0 | ledger-S021.tsv:147 | INISettingCollection | drafted — ID16 (ef1002b) |
| 00acd640 | ledger-G072.tsv:348 | NiPSysColorModifier | drafted — ID16 (ef1002b) |
| 00bd7cb0 | ledger-S023.tsv:497 | BSGameSound | drafted — ID16 (ef1002b) |
| 00bf9d30 | ledger-S024.tsv:377 | DebugText | drafted — ID16 (ef1002b) |
| 00c224c0 | ledger-G349.tsv:401 | NiGPUProgramCache | drafted — ID16 (ef1002b) |
| 005224d0 | ledger-S008.tsv:63 | ScriptFunction:DumpMenuPackingInfo | drafted — ID7 (6cd3b36) |
| 0052e4e0 | ledger-S008.tsv:478 | ScriptFunction:ClearScreenBlood | drafted — ID7 (6cd3b36) |
| 0052e620 | ledger-S008.tsv:483 | ScriptFunction:CloseAllMenus | drafted — ID7 (6cd3b36) |
| 007f9320 | ledger-G022.tsv:271 | BSMsgDialogSystemUtility | drafted — ID7 (6cd3b36) |
| 007f9940 | ledger-G022.tsv:286 | BSSysInfoSystemUtility | drafted — ID7 (6cd3b36) |
| 00849700 | ledger-G345.tsv:204 | NiGeometryGroupManager | drafted — ID7 (6cd3b36) |
| 00bd81d0 | ledger-S023.tsv:511 | BSAudioListener | drafted — ID7 (6cd3b36) |
