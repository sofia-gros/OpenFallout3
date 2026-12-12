# S2-MECH-HAVOKGET-DRAFT — STATUS (COMPLETE)
VM-local only; no PC, no ledger/STEP2-STATUS edits.
Exe md5 cca1519163124089e768cfe336c416a5 verified in-script.
Execution-risk flag on the clone exec result: noted; continued per governing authorization (owner standing rule 2026-11-26 + order 2026-12-04).

## Result
- Input reconciliation: ident_table.tsv IDENTIFIED + hk*/bhk* owner = 57 rows exactly (recounted).
- Independent re-derivation: capstone disassembly of all 57 VAs from the exe; every body matched the census skeleton exactly; vtable-slot owner evidence holds for all 57. Grounded 57 / Held 0.
- Draft commit (VM-local clone of vm-drafts/BASE, branch havokget-draft): ff0750b
- Files: crates/fo3_physics/src/havok_getters.rs (284 lines; constant 28 rows / static-address 3 / field 2) + havok_shared_getters.rs (208 lines; shared-cell 15 / out-byte setters 8 / pairwise field 1) + lib.rs module registration. Row count check: 28+3+2+15+8+1 = 57.
- Modelling notes: shared-cell rows load a process-wide dword ignoring the instance; modelled as the owner state struct's shared_cell_value field (test-pinned with distinct sentinels). Out-byte setters return the out pointer itself (eax = first stack arg), modelled as *mut u8 return. Static-address rows return the fixed .data address as u32. Ignored stack args (ret N) kept as ignored parameters.
- VM CHECK: standalone rustc --test -D warnings on both new files: 32 + 20 = 52 passed / 0 failed, zero warnings. In-crate: cargo test -p fo3_physics --lib havok_ under flock (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch): 58 passed / 0 failed (52 new + 6 pre-existing havok_accessors tests in filter). Warnings in touched files: none (pre-existing warnings in fo3_esm/fo3_gamebryo_core untouched).

## Per-row table (all GROUNDED)
| VA | owner | ledger:line | body (own disasm) |
|---|---|---|---|
| 00932740 | hkDefaultBuiltinTypeRegistry | ledger-G040.tsv:116 | mov eax, dword ptr [0x11693a0] ; ret  |
| 0095b0e0 | hkpMalleableConstraintData | ledger-G351.tsv:320 | mov eax, 0xd ; ret  |
| 00970d10 | bhkCharControllerShape | ledger-G294.tsv:73 | mov eax, 0x11692bc ; ret  |
| 00970e30 | hkpSphereShape | ledger-G291.tsv:20 | mov eax, 1 ; ret  |
| 00978710 | hkpAabbPhantom | ledger-G291.tsv:2 | xor eax, eax ; ret  |
| 0097a2b0 | bhkPositionConstraintMotor | ledger-G349.tsv:216 | mov eax, 0x11692c4 ; ret  |
| 0097a630 | bhkSpringDamperConstraintMotor | ledger-G349.tsv:217 | mov eax, 0x11692d4 ; ret  |
| 009908c0 | hkp3AxisSweep | ledger-G349.tsv:225 | xor eax, eax ; ret  |
| 0099ef80 | hkpShapeContainer | ledger-G241.tsv:4 | xor eax, eax ; ret 4 |
| 009a1f50 | hkpCapsuleShape | ledger-G291.tsv:6 | mov eax, 2 ; ret  |
| 009a5e40 | hkpSampledHeightFieldShape | ledger-G241.tsv:3 | or eax, 0xffffffff ; ret 8 |
| 009a7e30 | hkpTriSampledHeightFieldCollection | ledger-G240.tsv:5 | xor eax, eax ; ret 4 |
| 009af680 | hkStdioStreamWriter | ledger-G277.tsv:7 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 4 |
| 009af690 | hkStdioStreamWriter | ledger-G260.tsv:2 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 4 |
| 009d94a0 | hkpCachingShapePhantom | ledger-G063.tsv:186 | mov eax, 2 ; ret  |
| 009dac40 | hkpBreakableConstraintData | ledger-G270.tsv:4 | mov eax, 0xc ; ret  |
| 009db3a0 | hkpWheelConstraintData | ledger-G269.tsv:4 | mov eax, 9 ; ret  |
| 009dc380 | hkpStiffSpringConstraintData | ledger-G067.tsv:95 | mov eax, 8 ; ret  |
| 009dc8b0 | hkpRagdollLimitsData | ledger-G275.tsv:6 | mov eax, 0x13 ; ret  |
| 009dd1e0 | hkpPrismaticConstraintData | ledger-G265.tsv:5 | mov eax, 6 ; ret  |
| 009ddcb0 | hkpGenericConstraintData | ledger-G278.tsv:2 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 4 |
| 009e09a0 | hkpHingeLimitsData | ledger-G272.tsv:5 | mov eax, 0x12 ; ret  |
| 009e1510 | hkpBallSocketChainData | ledger-G041.tsv:170 | mov eax, 0x65 ; ret  |
| 009e1b40 | hkpBallAndSocketConstraintData | ledger-G240.tsv:8 | xor eax, eax ; ret  |
| 009ecf30 | hkpConvexTransformShape | ledger-G351.tsv:383 | lea eax, [ecx + 0x14] ; ret  |
| 009edae0 | hkpConvexListShape | ledger-G260.tsv:3 | xor eax, eax ; ret  |
| 009ef240 | hkServerProcessHandler | ledger-G040.tsv:117 | mov eax, dword ptr [0x11697d8] ; ret  |
| 009f0610 | hkpVehicleViewer | ledger-G040.tsv:118 | mov eax, dword ptr [0x11697e8] ; ret  |
| 009f2260 | hkpSimulationIslandViewer | ledger-G040.tsv:119 | mov eax, dword ptr [0x11697f8] ; ret  |
| 009f4b60 | hkpToiContactPointViewer | ledger-G040.tsv:120 | mov eax, dword ptr [0x116981c] ; ret  |
| 009f51c0 | hkpInactiveContactPointViewer | ledger-G040.tsv:121 | mov eax, dword ptr [0x1169820] ; ret  |
| 009f5280 | hkpActiveContactPointViewer | ledger-G040.tsv:122 | mov eax, dword ptr [0x1169824] ; ret  |
| 009f5ab0 | hkpConvexRadiusViewer | ledger-G040.tsv:123 | mov eax, dword ptr [0x1169828] ; ret  |
| 009f6340 | hkpConstraintViewer | ledger-G040.tsv:124 | mov eax, dword ptr [0x1169834] ; ret  |
| 009f6a80 | hkpRigidBodyCentreOfMassViewer | ledger-G040.tsv:125 | mov eax, dword ptr [0x1169838] ; ret  |
| 009f74b0 | hkpMidphaseViewer | ledger-G040.tsv:126 | mov eax, dword ptr [0x116983c] ; ret  |
| 009f7aa0 | hkpBroadphaseViewer | ledger-G040.tsv:127 | mov eax, dword ptr [0x1169840] ; ret  |
| 00a261c0 | hkpSimpleContactConstraintData | ledger-G278.tsv:5 | mov eax, 0xb ; ret  |
| 00a28350 | hkpDefaultToiResourceMgr | ledger-G063.tsv:188 | mov eax, 1 ; ret  |
| 00a28360 | hkpDefaultToiResourceMgr | ledger-G278.tsv:10 | xor eax, eax ; ret 4 |
| 00a54bd0 | hkpMoppShapeMediator | ledger-G349.tsv:399 | mov eax, dword ptr [ecx + 0xc] ; ret  |
| 00a63be0 | hkInspectProcess | ledger-G040.tsv:128 | mov eax, dword ptr [0x116c494] ; ret  |
| 00a644c0 | hkStatisticsProcess | ledger-G040.tsv:129 | mov eax, dword ptr [0x116c498] ; ret  |
| 00a647e0 | hkDebugDisplayProcess | ledger-G040.tsv:130 | mov eax, dword ptr [0x116c49c] ; ret  |
| 00a70590 | hkpPairwiseCollisionFilter | ledger-G327.tsv:3 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0x18 |
| 00a705b0 | hkpPairwiseCollisionFilter | ledger-G327.tsv:4 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0x20 |
| 00a705c0 | hkpPairwiseCollisionFilter | ledger-G327.tsv:5 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0xc |
| 00a706a0 | hkpPairwiseCollisionFilter | ledger-G349.tsv:172 | mov eax, dword ptr [ecx + 0x38] ; ret  |
| 00a70af0 | hkpStiffSpringChainData | ledger-G276.tsv:2 | mov eax, 0x64 ; ret  |
| 00a711b0 | hkpRotationalConstraintData | ledger-G267.tsv:6 | mov eax, 0x10 ; ret  |
| 00a712d0 | hkpPulleyConstraintData | ledger-G284.tsv:4 | mov eax, 0xf ; ret  |
| 00a71340 | hkpPoweredChainData | ledger-G274.tsv:2 | mov eax, 0x66 ; ret  |
| 00a72440 | hkpPointToPlaneConstraintData | ledger-G264.tsv:6 | mov eax, 0xe ; ret  |
| 00a72c20 | hkpMultiRayShape | ledger-G243.tsv:3 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 0 ; ret 0xc |
| 00a73f50 | hkpDisableEntityCollisionFilter | ledger-G041.tsv:189 | mov eax, dword ptr [esp + 4] ; mov byte ptr [eax], 1 ; ret 0x14 |
| 00a74640 | hkpPointToPathConstraintData | ledger-G263.tsv:14 | mov eax, 3 ; ret  |
| 00a76270 | hkpFakeRigidBodyDeactivator | ledger-G349.tsv:239 | mov eax, 1 ; ret  |
