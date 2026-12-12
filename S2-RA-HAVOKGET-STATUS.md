# S2-RA-HAVOKGET — STATUS (COMPLETE)
Independent re-audit of HAVOKGET draft commit ff0750b (branch havokget-draft, step2-scratch-mech-havokget-draft/work). VM only; no implementation/ledger/STEP2-STATUS edits.
Exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe, md5 cca1519163124089e768cfe336c416a5 verified in my own script.
Evidence: step2-scratch-ra-havokget/audit.py + audit_out.txt (own capstone disasm of all 57 VAs + own raw .rdata vtable-pointer scan); mutation binaries mut1/mut2 (base + bad).

## Overall verdict: PASS — 57/57 rows PASS, 0 FAIL
- My disassembly of every one of the 57 VAs reproduces the draft's per-row body text exactly (instruction, operand, ret immediate).
- Owner identity: ident_table.tsv marks all 57 IDENTIFIED with owner == draft owner; my independent raw scan found a .rdata pointer to each VA at exactly the (vtable base, slot) position recorded by the identification pass (entry = base+4+(slot-1)*4; slot-0 rows 00a705b0/00a73f50 have the pointer at the vtable start itself, as recorded). ICF note: bodies 0099ef80 (5 vtables) and 009a5e40 (3 vtables) are shared across derived classes; the CHD defining owner recorded in ident matches the draft owner in both cases.
- Category recount from my own disasm: constant-return 28, shared global-cell load 15, static-address return 3, field access 3, out-byte setter 8 = 57. Matches draft.

## Modelling judgements
- (a) Shared-cell rows CONFIRMED: all 15 bodies are `mov eax, dword ptr [0xABS]` — absolute operand, no ecx/esp instance reference anywhere. The binary really ignores the instance and loads the process-wide cell. Cell addresses verified individually (see table).
- (b) Out-byte setters CONFIRMED: all 8 bodies are `mov eax, dword ptr [esp+4]; mov byte ptr [eax], imm; ret N` — eax (the out pointer) is loaded, used as store target, and returned unchanged. Port returns `*mut u8` = out pointer. Correct.
- (c) Ignored stack args CONFIRMED: every ret N matches the model's ignored-parameter count: ret 4 → out-only or 1 ignored (0099ef80, 009a7e30, 00a28360, and out-only 009af680/009af690/009ddcb0); ret 8 → 2 ignored (009a5e40); ret 0x18 → out+5 (00a70590); ret 0x20 → out+7 (00a705b0); ret 0xc → out+2 (00a705c0, 00a72c20); ret 0x14 → out+4 (00a73f50). All byte counts correct.
- Modelling note (not a FAIL; disclosed in the draft itself): the shared cell is modelled as a per-owner-struct field (`shared_cell_value`), not a single process-wide global, and the cell's absolute address is not represented in the port. Through these getter bodies alone the observable behaviour matches (getter returns whatever the cell holds); cross-instance aliasing of the cell is outside what these 57 bodies can express. Flagged for the parent/integration layer, not a row failure.

## Test adequacy
- Independent literals: every constant/address/field test asserts the exact binary-derived literal (not a value copied from the implementation's own doc in a self-consistent way — I compared test literals against my disasm operands; all match).
- Shared-cell tests: distinct sentinel per owner (286326784 + 257*k pattern, all 15 distinct) plus a second value (-7) per owner, so a wrong-owner/wrong-cell mix-up or a constant-folded return fails.
- Field tests assert both value and offset (offset_of / pointer difference for 0x14, 0x0c, 0x38).
- Out-byte tests assert written byte (1, and 0 for hkpMultiRayShape) AND returned pointer identity.
- Mutations run by me on scratch copies (standalone rustc --test, toolchain 1.99.1, under flock): baseline mut1 32 passed / mut2 20 passed (matches draft's 52). Mutation 1 (constant 13→14): exactly 1 test FAILED. Mutation 2 (pairwise field pad 56→52, offset 0x38→0x34): exactly 1 test FAILED. Tests genuinely pin constants and offsets.
- Not mutation-tested: shared-cell addresses (not represented in the model — see note above) and static-address rows are literal-asserted, so a wrong address constant would fail its test by construction (same mechanism as Mutation 1).

## Per-row verdicts (all PASS; body = my own disasm)
| VA | owner | ledger:line | body | verdict |
|---|---|---|---|---|
| 00932740 | hkDefaultBuiltinTypeRegistry | ledger-G040.tsv:116 | mov eax, dword ptr [0x11693a0] ; ret | PASS (shared-cell 0x11693a0) |
| 0095b0e0 | hkpMalleableConstraintData | ledger-G351.tsv:320 | mov eax, 0xd ; ret | PASS (const 13) |
| 00970d10 | bhkCharControllerShape | ledger-G294.tsv:73 | mov eax, 0x11692bc ; ret | PASS (static addr) |
| 00970e30 | hkpSphereShape | ledger-G291.tsv:20 | mov eax, 1 ; ret | PASS (const 1) |
| 00978710 | hkpAabbPhantom | ledger-G291.tsv:2 | xor eax, eax ; ret | PASS (const 0) |
| 0097a2b0 | bhkPositionConstraintMotor | ledger-G349.tsv:216 | mov eax, 0x11692c4 ; ret | PASS (static addr) |
| 0097a630 | bhkSpringDamperConstraintMotor | ledger-G349.tsv:217 | mov eax, 0x11692d4 ; ret | PASS (static addr) |
| 009908c0 | hkp3AxisSweep | ledger-G349.tsv:225 | xor eax, eax ; ret | PASS (const 0) |
| 0099ef80 | hkpShapeContainer | ledger-G241.tsv:4 | xor eax, eax ; ret 4 | PASS (const 0, 1 ignored) |
| 009a1f50 | hkpCapsuleShape | ledger-G291.tsv:6 | mov eax, 2 ; ret | PASS (const 2) |
| 009a5e40 | hkpSampledHeightFieldShape | ledger-G241.tsv:3 | or eax, 0xffffffff ; ret 8 | PASS (const -1, 2 ignored) |
| 009a7e30 | hkpTriSampledHeightFieldCollection | ledger-G240.tsv:5 | xor eax, eax ; ret 4 | PASS (const 0, 1 ignored) |
| 009af680 | hkStdioStreamWriter | ledger-G277.tsv:7 | mov eax, [esp+4] ; mov byte ptr [eax], 1 ; ret 4 | PASS (out-byte 1) |
| 009af690 | hkStdioStreamWriter | ledger-G260.tsv:2 | mov eax, [esp+4] ; mov byte ptr [eax], 1 ; ret 4 | PASS (out-byte 1) |
| 009d94a0 | hkpCachingShapePhantom | ledger-G063.tsv:186 | mov eax, 2 ; ret | PASS (const 2) |
| 009dac40 | hkpBreakableConstraintData | ledger-G270.tsv:4 | mov eax, 0xc ; ret | PASS (const 12) |
| 009db3a0 | hkpWheelConstraintData | ledger-G269.tsv:4 | mov eax, 9 ; ret | PASS (const 9) |
| 009dc380 | hkpStiffSpringConstraintData | ledger-G067.tsv:95 | mov eax, 8 ; ret | PASS (const 8) |
| 009dc8b0 | hkpRagdollLimitsData | ledger-G275.tsv:6 | mov eax, 0x13 ; ret | PASS (const 19) |
| 009dd1e0 | hkpPrismaticConstraintData | ledger-G265.tsv:5 | mov eax, 6 ; ret | PASS (const 6) |
| 009ddcb0 | hkpGenericConstraintData | ledger-G278.tsv:2 | mov eax, [esp+4] ; mov byte ptr [eax], 1 ; ret 4 | PASS (out-byte 1) |
| 009e09a0 | hkpHingeLimitsData | ledger-G272.tsv:5 | mov eax, 0x12 ; ret | PASS (const 18) |
| 009e1510 | hkpBallSocketChainData | ledger-G041.tsv:170 | mov eax, 0x65 ; ret | PASS (const 101) |
| 009e1b40 | hkpBallAndSocketConstraintData | ledger-G240.tsv:8 | xor eax, eax ; ret | PASS (const 0) |
| 009ecf30 | hkpConvexTransformShape | ledger-G351.tsv:383 | lea eax, [ecx + 0x14] ; ret | PASS (field addr 0x14) |
| 009edae0 | hkpConvexListShape | ledger-G260.tsv:3 | xor eax, eax ; ret | PASS (const 0) |
| 009ef240 | hkServerProcessHandler | ledger-G040.tsv:117 | mov eax, dword ptr [0x11697d8] ; ret | PASS (shared-cell 0x11697d8) |
| 009f0610 | hkpVehicleViewer | ledger-G040.tsv:118 | mov eax, dword ptr [0x11697e8] ; ret | PASS (shared-cell 0x11697e8) |
| 009f2260 | hkpSimulationIslandViewer | ledger-G040.tsv:119 | mov eax, dword ptr [0x11697f8] ; ret | PASS (shared-cell 0x11697f8) |
| 009f4b60 | hkpToiContactPointViewer | ledger-G040.tsv:120 | mov eax, dword ptr [0x116981c] ; ret | PASS (shared-cell 0x116981c) |
| 009f51c0 | hkpInactiveContactPointViewer | ledger-G040.tsv:121 | mov eax, dword ptr [0x1169820] ; ret | PASS (shared-cell 0x1169820) |
| 009f5280 | hkpActiveContactPointViewer | ledger-G040.tsv:122 | mov eax, dword ptr [0x1169824] ; ret | PASS (shared-cell 0x1169824) |
| 009f5ab0 | hkpConvexRadiusViewer | ledger-G040.tsv:123 | mov eax, dword ptr [0x1169828] ; ret | PASS (shared-cell 0x1169828) |
| 009f6340 | hkpConstraintViewer | ledger-G040.tsv:124 | mov eax, dword ptr [0x1169834] ; ret | PASS (shared-cell 0x1169834) |
| 009f6a80 | hkpRigidBodyCentreOfMassViewer | ledger-G040.tsv:125 | mov eax, dword ptr [0x1169838] ; ret | PASS (shared-cell 0x1169838) |
| 009f74b0 | hkpMidphaseViewer | ledger-G040.tsv:126 | mov eax, dword ptr [0x116983c] ; ret | PASS (shared-cell 0x116983c) |
| 009f7aa0 | hkpBroadphaseViewer | ledger-G040.tsv:127 | mov eax, dword ptr [0x1169840] ; ret | PASS (shared-cell 0x1169840) |
| 00a261c0 | hkpSimpleContactConstraintData | ledger-G278.tsv:5 | mov eax, 0xb ; ret | PASS (const 11) |
| 00a28350 | hkpDefaultToiResourceMgr | ledger-G063.tsv:188 | mov eax, 1 ; ret | PASS (const 1) |
| 00a28360 | hkpDefaultToiResourceMgr | ledger-G278.tsv:10 | xor eax, eax ; ret 4 | PASS (const 0, 1 ignored) |
| 00a54bd0 | hkpMoppShapeMediator | ledger-G349.tsv:399 | mov eax, dword ptr [ecx + 0xc] ; ret | PASS (field 0x0c) |
| 00a63be0 | hkInspectProcess | ledger-G040.tsv:128 | mov eax, dword ptr [0x116c494] ; ret | PASS (shared-cell 0x116c494) |
| 00a644c0 | hkStatisticsProcess | ledger-G040.tsv:129 | mov eax, dword ptr [0x116c498] ; ret | PASS (shared-cell 0x116c498) |
| 00a647e0 | hkDebugDisplayProcess | ledger-G040.tsv:130 | mov eax, dword ptr [0x116c49c] ; ret | PASS (shared-cell 0x116c49c) |
| 00a70590 | hkpPairwiseCollisionFilter | ledger-G327.tsv:3 | mov eax, [esp+4] ; mov byte ptr [eax], 1 ; ret 0x18 | PASS (out-byte 1, 5 ignored) |
| 00a705b0 | hkpPairwiseCollisionFilter | ledger-G327.tsv:4 | mov eax, [esp+4] ; mov byte ptr [eax], 1 ; ret 0x20 | PASS (out-byte 1, 7 ignored) |
| 00a705c0 | hkpPairwiseCollisionFilter | ledger-G327.tsv:5 | mov eax, [esp+4] ; mov byte ptr [eax], 1 ; ret 0xc | PASS (out-byte 1, 2 ignored) |
| 00a706a0 | hkpPairwiseCollisionFilter | ledger-G349.tsv:172 | mov eax, dword ptr [ecx + 0x38] ; ret | PASS (field 0x38) |
| 00a70af0 | hkpStiffSpringChainData | ledger-G276.tsv:2 | mov eax, 0x64 ; ret | PASS (const 100) |
| 00a711b0 | hkpRotationalConstraintData | ledger-G267.tsv:6 | mov eax, 0x10 ; ret | PASS (const 16) |
| 00a712d0 | hkpPulleyConstraintData | ledger-G284.tsv:4 | mov eax, 0xf ; ret | PASS (const 15) |
| 00a71340 | hkpPoweredChainData | ledger-G274.tsv:2 | mov eax, 0x66 ; ret | PASS (const 102) |
| 00a72440 | hkpPointToPlaneConstraintData | ledger-G264.tsv:6 | mov eax, 0xe ; ret | PASS (const 14) |
| 00a72c20 | hkpMultiRayShape | ledger-G243.tsv:3 | mov eax, [esp+4] ; mov byte ptr [eax], 0 ; ret 0xc | PASS (out-byte 0, 2 ignored) |
| 00a73f50 | hkpDisableEntityCollisionFilter | ledger-G041.tsv:189 | mov eax, [esp+4] ; mov byte ptr [eax], 1 ; ret 0x14 | PASS (out-byte 1, 4 ignored) |
| 00a74640 | hkpPointToPathConstraintData | ledger-G263.tsv:14 | mov eax, 3 ; ret | PASS (const 3) |
| 00a76270 | hkpFakeRigidBodyDeactivator | ledger-G349.tsv:239 | mov eax, 1 ; ret | PASS (const 1) |

## Remaining work (not done here, by design)
- PC sync of the draft commit and CK (canon check) remain PC-window work; nothing in this audit required or used the PC.
