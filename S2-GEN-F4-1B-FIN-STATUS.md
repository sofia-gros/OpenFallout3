# S2-GEN-F4-1B-FIN STATUS
Lane: S2-GEN-F4-1B-FIN (PC implementation FINISHER, GEN family #4 slice F4-1b = SET[22..42], 21 rows)
Worktree: A:\Project\openfo3-s2-w69, branch port/s2-w69, expected HEAD ef78ff4d69ce22d07aa782f6fdbbe59c89181615
Scratch: ~/workspace/openfallout3/step2-scratch-f4-1b-fin/
Started: 2026-12-05 23:42 JST
Owner pre-authorization noted: git/build/test on PC worktrees pre-authorized; proceeding.

## Stage log
- [x] Read predecessor status; anchors: |SET|=126, SET[0]=G011:55 (00460e20)
- [ ] Worktree re-verification (HEAD/clean)
- [ ] Per-row trace extraction + binary skeleton re-verification
- [ ] Port-model search per owner
- [ ] Baselines + pre-stated post counts
- [ ] Implementation + tests
- [ ] Post-edit runs
- [ ] Local commit + record

## Rows (21)
G019:55, G020:25, G020:46, G021:42, G021:288, G022:14, G022:114, G022:136, G022:140, G022:153, G022:214, G022:244, G022:254, G022:299, G022:313, G022:379, G027:72, G027:136, G027:149, G027:155, G027:171

## Pre-stated post-edit test counts
- (pending)

## Per-row outcomes
- (pending)

## Disclosed seams
- (pending)

## Commit
- (pending)

## Worktree verification (2026-12-05, PC via SSH)
- A:\Project\openfo3-s2-w69 HEAD = ef78ff4d69ce22d07aa782f6fdbbe59c89181615 ✓, branch port/s2-w69 ✓, git status --porcelain EMPTY (clean) ✓, git identity set (Muse / agent@muse.local) ✓. Proceeding in place; NOT recreated.

## Binary re-verification (Fallout3.exe MD5 cca1519163124089e768cfe336c416a5, VM copy)
Full capstone disassembly of all 21 VAs saved: step2-scratch-f4-1b-fin/disasm.txt (+ .json). Instruction counts match prep n_insn for every row (34,26,55,47,36,51,32,43,30,32,29,30,30,49,37,20,35,26,26,26,26). Vtable-reset words match prep vtbl_reset for every row. Skeletons (teardown bodies, SEH substrate excluded):
- G019:55 LockFreeMap: vtbl reset; call with arg 1 (lock release helper); free member +0x0c via global allocator; free member +0x04 via global allocator; base vtbl reset (InterfacedClass).
- G020:25 MiddleLowProcess: vtbl reset; destroy member at +0xb8; call base teardown (LowProcess).
- G020:46 MobileObject: vtbl resets +0x00 and +0x18; if bit14 of dword +0x08 clear { manager unregister(this); if global-object byte +0x5a9 == 0 { self-call operating on +0x3c object }; if extra(+0x60) non-null { manager unregister(this, extra->dword+0x28) } }; if extra non-null { extra deleting-destructor }; if byte +0x79 != 0 { dword +0x3c = 0 }; call base teardown (TESObjectREFR).
- G021:42: member array header at +0x10: vtbl reset; if buffer non-null { release via table entry; zero buffer, capacity, size }; then own base array header at +0x00: vtbl reset; same body.
- G021:288 CombatProcedureMove: vtbl reset; smart-pointer member +0x58: if non-null { decrement refcount at +4; if it reaches 0 { call pointee vtable slot +4 } }; base vtbl reset (CombatProcedure). No base call.
- G022:14 ActorPathHandler: vtbl reset; smart-pointer release on member +0x10, then on member +0x0c (same decrement-and-release shape).
- G022:114 AlarmPackage: vtbl reset; list-clear call on member +0x80 (twice, SEH state 1 then 0); call base teardown (TESPackage).
- G022:136 DialoguePackage: vtbl reset; if this == global player-object +0x1c4 { store 0 there }; if this == +0x1e0 { store 0 there }; conversation = member +0xa4; if non-null { destroy it; free it via global allocator }; call base teardown (TESPackage).
- G022:140 EscortActorPackageData: vtbl reset; list-clear on member +0x10 (twice); base vtbl reset (ActorPackageData). No base call.
- G022:153 FleePackage: like AlarmPackage with member +0x98.
- G022:214 SearchPackage: vtbl reset; destroy array member +0x194; destroy member +0xa8; call base teardown (TESPackage).
- G022:244 array of spectator threat records: vtbl reset (unconditional); if buffer non-null { destroy each of size elements in forward order, stride 0x34; release buffer via table entry; zero buffer, capacity, size }.
- G022:254 TrespassPackage: vtbl reset; if global player object non-null { unregister this from its registry at +0x40 }; call base teardown (TESPackage).
- G022:299 string template map: vtbl reset; if copy-flag byte +0x10 set { for each bucket i < hash size(+0x04): walk chain at table(+0x08)[i], free each node's key(+0x04) }; call base map teardown.
- G022:313 MoviePlayer: vtbl reset; while dword +0x0c != 0 { remove-one call }; clear call on this; member map at +0x38: vtbl reset + string-map teardown (the G022:299 body); release dword +0x2c via import-table free.
- G022:379 NiMaterialLibrary: vtbl reset; registry-removal call(this); if name pointer(+0x08) != sentinel { decrement refcount of block at name-8 }; base vtbl reset (NiRefObject); decrement global live counter.
- G027:72 bhkExtraData: vtbl reset; destroy array member +0x0c; reset member vtbl; free member's stored pointer(+0x10); call base teardown (NiExtraData).
- G027:136/149/155/171 bhk constraints (identical shape, distinct callees/counters): vtbl reset; call constraint teardown helper(this); decrement own class live counter; call base teardown (136/149: bhkConstraint; 155: bhkGenericConstraint; 171: bhkConstraintChain).

## Port-model search (current int6 tree ef78ff4, PC git grep over crates/)
- BSSimpleArray model EXISTS: fo3_gamebryo_core/src/bs_simple_array_dtors.rs (header + typed array + destroy_buffer + registry). Neither "unsigned int" nor the spectator-threat element type is in the registry; both rows have non-shared shapes -> explicit teardown functions beside the model.
- MobileObjectState EXISTS: fo3_gamebryo_core/src/mobile_object.rs (repr(C), size 0x80). Teardown fields (+0x08 flags, +0x3c, +0x60, +0x79) lie inside its proven layout -> explicit teardown beside the model with hook callbacks for manager/base effects.
- MiddleLowProcessState EXISTS: fo3_combat/src/ai_process.rs (repr(C), size 0xb8, fields to +0xb4). Member at +0xb8 sits immediately after the modeled state -> explicit teardown beside the model with hook callbacks.
- NO port model (searched all crates): LockFreeMap, CombatProcedure/CombatProcedureMove, ActorPathHandler (DetailedActorPathHandlerState in fo3_navigation is a different class), TESPackage and all six package owners, NiTStringTemplateMap / any NiTMap or string-map model, MoviePlayer, NiMaterialLibrary, bhkExtraData and all four bhk constraint classes (only RTTI descriptors in fo3_gamebryo_core/src/rtti_objects.rs; fo3_physics holds hkp-side world/constraint data, not these Gamebryo classes).

## Baselines (PC, private CARGO_TARGET_DIR A:\tmp\s2t-w69, pre-edit)
- fo3_gamebryo_core: 384 passed / 0 failed
- fo3_combat: 106 passed / 0 failed (103 + 3 across suites)

## PRE-STATED post-edit counts (recorded BEFORE post-edit runs)
- fo3_gamebryo_core: 384 + 8 new tests = 392 passed / 0 failed (4 array teardown tests in bs_simple_array_dtors.rs mod fam4_1b_dtor_tests; 4 mobile-object teardown tests in mobile_object.rs mod fam4_1b_dtor_tests)
- fo3_combat: 106 + 2 new tests = 108 passed / 0 failed (ai_process.rs mod fam4_1b_dtor_tests)
- No other crate edited.

## Implementation (3 files, +579/-0)
- crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs: destroy_member_then_base_simple_array (member header first, then base header, shared destroy_buffer body each) + destroy_simple_array_with_element_destructor (forward element destruction, then buffer release, then buffer/capacity/size zeroing) + mod fam4_1b_dtor_tests (4 tests).
- crates/fo3_gamebryo_core/src/mobile_object.rs: MobileObjectTeardownHooks + MobileObjectState::destroy implementing the full canon trace order (table resets at +0x00/+0x18; bit-14-gated manager block: unregister, flag-gated +0x3c release, extra-value unregister reading extra+0x28; extra deleting-destructor; +0x79-gated zero store at +0x3c; base teardown) + mod fam4_1b_dtor_tests (4 tests).
- crates/fo3_combat/src/ai_process.rs: MiddleLowProcessTeardownHooks + MiddleLowProcessState::destroy (table reset; destroy member at +0xb8; base teardown) + mod fam4_1b_dtor_tests (2 tests).
Naming check: no decompiler identifiers and no canon addresses in the added code (table words and release entries are caller-supplied parameters, as in the existing destroy_buffer model; tests use dummy table words).

## Post-edit test runs (PC, private target dir, since deleted)
- fo3_gamebryo_core: 392 passed / 0 failed = pre-stated 384 + 8 exactly. All 8 new fam4_1b tests ok.
- fo3_combat: 108 passed / 0 failed (105 lib + 3 integration) = pre-stated 106 + 2 exactly. Both new fam4_1b tests ok.
- Two interim failures were found and fixed during the run (recorded honestly): (1) the composite array function's first form addressed the member header by raw +0x10 offset into a byte block, which collides with the port header's pointer-width layout — rewritten to take the two headers as references (placement at +0x10 documented); (2) MobileObject::destroy first read the extra pointer and table words at 32-bit width, truncating 64-bit pointers in tests — switched to pointer width, the port's standing convention for word-sized fields (32->64 widening is modernization-layer per RULES.md).

## Per-row outcomes (21)
IMPLEMENTED (4):
- G020:25 MiddleLowProcess (007637f0) — teardown beside MiddleLowProcessState, fo3_combat.
- G020:46 MobileObject (00764da0) — teardown beside MobileObjectState, fo3_gamebryo_core.
- G021:42 two-array object, member BSSimpleArray<unsigned int,1024> + base BSSimpleArray<BGSBodyPart*> (007c36a0) — destroy_member_then_base_simple_array.
- G022:244 BSSimpleArray<SpectatorThreatInfo,1024> (007f2900) — destroy_simple_array_with_element_destructor (element stride 0x34 pinned by test element size).
HELD — owner has NO port model at all (17), binary evidence = disassembly in scratch + ledger difference notes:
- G019:55 LockFreeMap<MobileObject*, NiPointer<LipTask>> (00749ae0): no LockFreeMap model in any crate.
- G021:288 CombatProcedureMove (007dab20): no CombatProcedure model; port has no combat-procedure state machines.
- G022:14 ActorPathHandler (007e1060): no ActorPathHandler model (DetailedActorPathHandlerState is a different class).
- G022:114 AlarmPackage (007ea900), G022:136 DialoguePackage (007ebf60), G022:140 EscortActorPackageData (007eca90), G022:153 FleePackage (007ed590), G022:214 SearchPackage (007f0fa0), G022:254 TrespassPackage (007f3200): no TESPackage base or package models in any crate.
- G022:299 NiTStringTemplateMap (007f9ed0): no NiTMap/string-map model in any crate.
- G022:313 MoviePlayer (007faf40): no MoviePlayer model (its member map is the likewise unmodeled G022:299 type).
- G022:379 NiMaterialLibrary (0085bd60): no model.
- G027:72 bhkExtraData (009454b0), G027:136 bhkRagdollLimitsConstraint (009491e0), G027:149 bhkPrismaticConstraint (0094af60), G027:155 bhkFixedConstraint (0094b760), G027:171 bhkBallSocketConstraintChain (0094c590): only RTTI descriptors exist (fo3_gamebryo_core/src/rtti_objects.rs); no bhk Gamebryo object models in fo3_physics (hkp-side world data only).

## Disclosed seams (for the RA)
- All external effects are caller-supplied hooks/release entries, following the existing destroy_buffer precedent: manager unregister calls and the global-object flag (passed as a bool), the extra object's deleting destructor, TESObjectREFR/LowProcess base teardowns, the trailing member destroyer at MiddleLowProcess +0xb8, and the array buffer release entry (canon reads it from the header table's slot; the port supplies it as a function parameter).
- MobileObject/MiddleLowProcess table words and the extra pointer are pointer-width in the port (canon 32-bit; widening = modernization layer). Flags (+0x08), the +0x3c dword, the +0x79 byte and the extra's +0x28 dword keep canon widths and offsets.
- The composite array teardown takes the member and base headers as references; their canon placement (member at +0x10, base at +0x00) is documented on the function rather than addressed by raw offset, because the port header is pointer-width.
- The spectator-threat array teardown is generic over the element type; the canon element size 0x34 is pinned in tests by a same-sized test element. Element destruction and buffer release are caller-supplied entries.
- SEH prologue/epilogue mechanics not ported (exception substrate, modernization layer) for every row.

## Commit
- 658edd3a0ac90f194a997601bcf7e8f43088b2b0 on port/s2-w69 in A:\Project\openfo3-s2-w69 (parent ef78ff4d69ce22d07aa782f6fdbbe59c89181615; 3 files, +579/-0). Local commit only, NO PUSH. Tree clean after commit. Private test target dir A:\tmp\s2t-w69 deleted. PC free space after: A ~113.2 GiB, C ~32.5 GiB (above 30 GB floor).

## RESULT — COMPLETE
4 implemented / 17 held (no port model, evidence recorded). Baselines 384/106 -> post 392/108, exactly as pre-stated. Commit 658edd3a0ac90f194a997601bcf7e8f43088b2b0.
