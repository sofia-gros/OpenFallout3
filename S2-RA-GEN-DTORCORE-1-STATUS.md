# S2-RA-GEN-DTORCORE-1 — READ-ONLY re-audit, GEN-DTORCORE slice 1

Subject: commit 16f12ef9a4335e5eaf11c7ee33322d97e1bd4048 on PC branch port/s2-w59 (worktree A:\Project\openfo3-s2-w59), base int6 @ e4ba0ba.
File audited: crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs (+439 lines with the lib.rs mod line; `pub mod bs_simple_array_dtors;` confirmed in the committed lib.rs via git show).
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-dtorcore-1/ (audit.py, audit2.py, audit3.py, results.json, committed.rs).
No code changed, no commits made by this lane.

## Method (independent re-extraction)
- Committed blob fetched from the PC worktree with git show and compared with the impl lane's scratch copy: SHA-256 f67e3af64754f1b3a89657cb741a3db3e23f4874b69d913a688716fd8999b5a7 (CRLF-normalised) — identical, so the scratch copy audited locally IS the committed file.
- This lane wrote its own PE parser + capstone disassembler (audit.py) and re-extracted every function body from the exe; it did not reuse the prep lane's scripts or conclusions. Slice set re-derived from family_table.tsv: ledgers S020+G014+S012+S013 = 64 ledger rows = 61 distinct functions (43 class A + 18 class B) / 45 owners. This confirms the impl lane's correction of the prep's "50" label (prep §5.1 ledger set, counted exactly).
- Impl lane's status record: the path named in the brief (S2-GEN-DTORCORE-IMPL-1-STATUS.md) does not exist; the lane's actual record is step2-scratch-gen-dtorcore-impl1/STATUS.md, whose claims (61 functions / 45 owners, 43 A + 18 B, B-only owners char and TeleportLink, baseline 315/0 → 319/0) were all checked against the binary and the committed file below. Test counts themselves are the CK lane's scope, not re-run here.

## Element checks applied to every one of the 61 functions (all passed, zero deviations)
1. Skeleton shape exact: class A = 13 instructions ending `ret`; class B = 19 instructions ending `ret 4`.
2. Buffer load at [this+4]; plain `test eax,eax` on it.
3. VTBL reset `mov [this+0], <owner VTBL imm>` positioned BEFORE the conditional jump (unconditional; executes on the null path too).
4. First conditional jump target = first post-core instruction (pop esi for A; the flags test for B) — so on the null path the free and all three zero stores are skipped and nothing else is written.
5. Release call = `call dword ptr [VTBL+8]`, with the call slot equal to the function's own VTBL+8 and the dword stored there equal to the shared free thunk in all 61 cases.
6. Zero stores after the call, in the exact order +4, +0xC, +8, each storing 0.
7. Class B only: `test byte ptr [esp+8], 1` (flags bit 0); second conditional jump target = `mov eax, esi`; conditional `push esi` (argument = this); `mov ecx, 0x01090a78` (manager global); direct call to the manager free entry; return value = this; `ret 4`.
8. Owner identity re-derived per function from the binary itself: VTBL−4 → Complete Object Locator → +12 → TypeDescriptor → mangled name string read from the exe. All 61 names match the registry entry's element_type_identity byte-for-byte (spelling/casing included), and all 45 registry entries map one-to-one onto the 45 binary owners with the same A/B presence flags (audit2.py: owners 45 = registry 45, mismatches 0).

## Shared helpers and layout (item 3)
- BsSimpleArrayHeader and BSSimpleArray<T> both declare fields in the canon order vtable (+0), buffer (+4), size (+8), capacity (+0xC) under #[repr(C)]; the two destroy_buffer bodies and scalar_deleting_destructor reproduce the skeleton trace step for step: vtable reset first and unconditional; buffer null-test; one manager-hook call with the buffer; zero stores in the order buffer, capacity, size; null path writes nothing beyond the vtable word. scalar_deleting_destructor then tests flags bit 0, conditionally calls the same hook with the object pointer, and returns the object pointer either way. The decomposition into two helpers loses no element of any caller skeleton: every per-owner difference in the binary is only the VTBL immediate (= owner identity), which the port passes in as own_vtable and records per owner in the registry.

## Manager free hook (item 4) — trace equivalence proven from the binary
The binary's two free paths converge, and this lane verified the convergence directly:
- Buffer path: [VTBL+8] holds the thunk at the shared release target; disassembly of that thunk is exactly `mov ecx, 0x01090a78; jmp <manager free entry>` — i.e. the buffer free also reaches the same manager entry with the same manager global, argument = buffer pushed on the stack.
- Class-B self path: direct call to the same manager entry, ecx = the same manager global, argument = this pushed on the stack.
Because both canon paths terminate at the identical callee with the identical manager and differ only in the pointer argument, the port's single MemoryManagerFreeFn hook — called once with the buffer (non-null path) and, for class B with flags bit 0, once more with this, in that order — preserves the complete call trace of every row: same callee, same argument values, same order, same conditionality. No row's verdict rests on anything weaker than this disassembly proof.

## Naming grep (item 5)
Committed file searched for FUN_, DAT_, Cls_, GlobalObjectO2 and for canon-address-shaped hex literals: NO hits. (The only hex literals in the file are the test dummy vtable words 0xAAAA/0xBBBB/0xCCCC/0xDDDD, which are not canon addresses.)

## Duplicate-VA twins and offset rows (item 6)
- 3 duplicate offset rows inside the slice ledgers (S020:17 → 0x007a1510, S020:160 → 0x007aa030, S020:246 → 0x007ae240) are ledger duplicates of strict rows already in the 61; the impl lane generated no separate code for them and they flip with their twins — matches the prep treatment.
- The fourth duplicate (G041:18 → 0x005b9550) sits outside the slice ledgers; its twin S012:426 = 0x005b9550 IS in the slice and PASSes below, so that ledger row flips with it.
- Offset-only bool row S012:528 (ledger VA 0x005bf4c0, true start 0x005bf4d0, element _N = bool) is in the slice as its own function and PASSes below.

## Exclusions confirmed (item 7)
- The 9 D-SEH rows (0x005e0120, 0x005eb550, 0x005eb680, 0x005ebb20, 0x005ebbb0, 0x005f37b0, 0x005f38c0, 0x0060ae60, 0x006caf60): each re-disassembled here — 43 instructions to first ret (SEH frame), matching neither skeleton. None is among the 61. Their four slice-external owner identities (PAUNavMeshObstacleEdge@@, PBVNavMeshInfo@@, PAVTESObjectREFR@@, PAUBoundsEdge@PathSmoother@@) appear nowhere in the registry. Five D-SEH rows share an owner with an included strict row (FastNavMeshTriHandle, int, float, CrossedTriangle, OffsetData) but are distinct functions at distinct VAs; the registry's per-owner A/B flags match the strict slice functions only, so no D-SEH function is counted or claimed.
- G041:245 (true start 0x00b09cb0, class B shape): re-disassembled here — it does follow the B skeleton, but the word at its VTBL−4 (VTBL 0x00e967a8) is 0x00726564 (string bytes, measured by this lane) and no Complete Object Locator / TypeDescriptor chain exists for it, so it has no RTTI identity to register. It is absent from the slice and from the registry — correct, it stays held for identification evidence.

## Per-function verdicts
Owner column = element_type_identity exactly as read from the exe TypeDescriptor (and as recorded in the registry entry).

| VA | Owner (element identity) | Class | Verdict | Failing element |
|---|---|---|---|---|
| 0x005b6050 | PAUDecalVertex@@ | A | PASS | — |
| 0x005b9470 | UNavMeshVertex@@ | A | PASS | — |
| 0x005b94d0 | UEdgeExtraInfo@@ | A | PASS | — |
| 0x005b9500 | UNavMeshTriangleDoorPortal@@ | A | PASS | — |
| 0x005b9550 | UNavMeshClosedDoorInfo@@ | A | PASS | — |
| 0x005b9580 | VNavMeshStaticAvoidNode@@ | A | PASS | — |
| 0x005bb970 | H | A | PASS | — |
| 0x005bf430 | PAVNavMeshInfo@@ | A | PASS | — |
| 0x005bf4d0 | _N | A | PASS | — |
| 0x005e0000 | PAUNavMeshObstacleEdge@@ | A | PASS | — |
| 0x005e6140 | PAVObstacleTaskData@@ | A | PASS | — |
| 0x005e6170 | PAVTESObjectCELL@@ | A | PASS | — |
| 0x005eb480 | UNavMeshEdgeLocation@@ | A | PASS | — |
| 0x005eb710 | UVirtualNodeSegment@PathBuilder@@ | A | PASS | — |
| 0x005eba50 | UFastNavMeshTriHandle@@ | A | PASS | — |
| 0x005ebcd0 | UVirtualNodeSegment@PathBuilder@@ | B | PASS | — |
| 0x005f3660 | PAVPathingNode@@ | A | PASS | — |
| 0x005f3720 | UFastNavMeshEdgeLocationProxy@@ | A | PASS | — |
| 0x005f3750 | UNavmeshTriFan@@ | A | PASS | — |
| 0x005f3780 | M | A | PASS | — |
| 0x005f3840 | UCrossedTriangle@@ | A | PASS | — |
| 0x005f3950 | UNavMeshTriHandle@@ | A | PASS | — |
| 0x005f3b00 | UCrossedTriangle@@ | B | PASS | — |
| 0x005fe820 | PAVPathingLOSGridCell@@ | A | PASS | — |
| 0x005fe940 | D | B | PASS | — |
| 0x006017c0 | VPathingAvoidNode@@ | A | PASS | — |
| 0x00607860 | PAURayCastPathRequest@@ | A | PASS | — |
| 0x00607890 | PAURayCastPath@@ | A | PASS | — |
| 0x00607ba0 | PAURayCastPath@@ | B | PASS | — |
| 0x0060b010 | UAvoidNode@PathSmoother@@ | A | PASS | — |
| 0x0060b300 | UAvoidNode@PathSmoother@@ | B | PASS | — |
| 0x0060ef60 | PAV?$AStarNode@UParentSpaceNode@@UTeleportLink@@@@ | A | PASS | — |
| 0x0060fe60 | UParentSpaceNode@@ | A | PASS | — |
| 0x0060fe90 | UParentSpaceNode@@ | B | PASS | — |
| 0x0060fee0 | UTeleportLink@@ | B | PASS | — |
| 0x006120f0 | PAUTreeGroup@BGSDistantTreeBlock@@ | A | PASS | — |
| 0x007a13d0 | VCombatTarget@@ | A | PASS | — |
| 0x007a14c0 | VCombatMember@@ | A | PASS | — |
| 0x007a1510 | VCombatSearchLocation@@ | A | PASS | — |
| 0x007a1620 | VCombatSearchDoor@@ | A | PASS | — |
| 0x007a16b0 | PAVCombatGroupCluster@@ | A | PASS | — |
| 0x007a16e0 | VGroupMemberData@@ | A | PASS | — |
| 0x007a1760 | VCombatTarget@@ | B | PASS | — |
| 0x007a17b0 | VCombatMember@@ | B | PASS | — |
| 0x007a1800 | VCombatSearchLocation@@ | B | PASS | — |
| 0x007a1850 | VCombatSearchDoor@@ | B | PASS | — |
| 0x007a18a0 | PAVCombatGroupCluster@@ | B | PASS | — |
| 0x007a9ea0 | PAVCombatPlanNode@@ | A | PASS | — |
| 0x007a9f60 | PAVCombatPlanLink@@ | A | PASS | — |
| 0x007aa030 | PAV?$AStarNode@PAVCombatPlanNode@@PAVCombatPlanLink@@@@ | A | PASS | — |
| 0x007aa060 | PAVCombatPlanNode@@ | B | PASS | — |
| 0x007aa0d0 | PAVCombatPlanLink@@ | B | PASS | — |
| 0x007adf90 | PAVTESObjectWEAP@@ | A | PASS | — |
| 0x007adfc0 | VUnreachableCoverLocation@@ | A | PASS | — |
| 0x007ae0c0 | VUnreachableLocation@@ | A | PASS | — |
| 0x007ae240 | UWeaponData@@ | A | PASS | — |
| 0x007ae270 | PAVTESAmmo@@ | A | PASS | — |
| 0x007ae2a0 | PAVTESObjectWEAP@@ | B | PASS | — |
| 0x007ae2f0 | VUnreachableCoverLocation@@ | B | PASS | — |
| 0x007ae340 | VUnreachableLocation@@ | B | PASS | — |
| 0x007ae3e0 | PAVTESAmmo@@ | B | PASS | — |
## Totals
- Slice PASS: 61 / 61
- Slice FAIL: 0
- Rows held: 1, named: G041:245 (true VA 0x00b09cb0, class B, owner UNIDENTIFIED — no RTTI COL/TypeDescriptor for VTBL 0x00e967a8) — correctly excluded from this slice, held for a later slice pending identification evidence. The 9 D-SEH rows are likewise outside this slice by prep definition (follow-on mini-slice), not held against it.
