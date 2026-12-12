# S2-RA-GEN-DTORCORE-2 — READ-ONLY re-audit, GEN-DTORCORE slice 2

Subject: commit 3e62c4d8152c0a5f63504c9ffede81a17fa95608 on PC branch port/s2-w62 (worktree A:\Project\openfo3-s2-w62), parent 16f12ef (slice 1).
File audited: crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs (+243/-2 per git show --stat on the PC worktree, re-verified this lane).
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-dtorcore-2/ (my_audit.py — this lane's own PE parser + capstone extractor, written fresh; results.json, run_out.txt, new.rs, old.rs, diff_raw.txt).
No code changed, no commits made by this lane. Test-count claims (319/0 -> 323/0) are the CK/batch lanes' scope and were not re-run here.

## Set-derivation verdict — CONFIRMED (37 functions / 37 rows / 28 owners, 22 A + 15 B)

Derived independently from family_table.tsv (103 ledger rows):
- Slice-1 ledgers S020+G014+S012+S013 = 64 ledger rows = 61 distinct functions (by true VA).
- Rows in the other ledgers = 39. Of those 39: G041:18 is a duplicate-VA offset row whose true function 0x005b9550 (UNavMeshClosedDoorInfo@@, A) is already a slice-1 function (twin S012:426, verified: its true_va is in the slice-1 function set); G041:245 (true 0x00b09cb0, OFFSET-B) is the UNIDENTIFIED exclusion. 39 - 1 - 1 = **37**.
- Cross-check by function identity: rows whose true VA is not a slice-1 function = 38 distinct functions = the 37 + G041:245. Same result.
- The 37 split as 22 class A + 15 class B and cover **28 distinct owners** — exactly the impl lane's claim (its "99 - 61 - 1 = 37" arithmetic and the 22 A + 15 B split both reproduce). No discrepancy.
- The 9 D-SEH rows are not rows of family_table.tsv at all (the table is the 96 strict + 7 offset rows); each D-SEH VA was re-disassembled here (see Exclusions) and none is in the 37.

## Element checks applied to every one of the 37 functions (all passed, zero deviations)

For each function, this lane re-disassembled the body from the exe and compared every element:
1. Skeleton shape exact: class A = 13 instructions ending `ret`; class B = 19 instructions ending `ret 4`.
2. Buffer load `mov eax, [esi+4]`; plain `test eax, eax` on it.
3. VTBL reset `mov [esi+0], <owner VTBL imm>` at instruction 4, BEFORE the first conditional jump (unconditional; executes on the null path too).
4. First `je` target = instruction 11 (pop esi for A; the flags test for B) — on the null path the free and all three zero stores are skipped and nothing else is written.
5. Release call = `call dword ptr [VTBL+8]` with the call slot equal to the function's own VTBL+8 and the dword stored there equal to the shared free thunk 0x005bb6e0 in all 37 cases. (The thunk itself re-disassembled here: `mov ecx, 0x01090a78; jmp 0x0086ba60` — the slice-1 RA's manager-hook convergence proof therefore applies unchanged; see Helpers.)
6. Zero stores after the call, in the exact order +4, +0xC, +8, each storing 0.
7. Class B only: `test byte ptr [esp+8], 1` (flags bit 0) at instruction 11; second `je` target = the `mov eax, esi` at instruction 16; `push esi` (argument = this); `mov ecx, 0x01090a78` (manager global); direct call 0x0086ba60 (manager free entry); return value = this (`mov eax, esi`); `pop esi`; `ret 4`.
8. Owner identity re-derived per function from the binary itself: VTBL-4 -> Complete Object Locator -> +12 -> TypeDescriptor -> mangled name string read from the exe. All 37 names match the family_table owner and the registry entry's element_type_identity byte-for-byte, and the VTBL immediate in each body equals the family_table vtable for that row.

## Offset-only BoneTransf row — true entry verified

G041:129, true start 0x008e3080, class A, owner UBoneTransf@bhkRagdollController@@ — PASSes all element checks at the true start. That the true start is the genuine function entry is proven from the binary: the preceding function at the ledger VA 0x008e3050 is a 9-instruction tail (`mov eax,[esp+4]; lea ecx,[eax*8]; sub ecx,eax; add ecx,ecx x3; mov [esp+4],ecx; mov ecx,0x01090a78; jmp 0x0086b930`) ending at 0x008e3071, followed by exactly 15 int3 padding bytes (0x008e3071-0x008e307f), and the A skeleton begins at 0x008e3080. The extraction start is the true entry.

## Registry segment verdict — CONFIRMED

- The committed registry holds 73 entries total; entries 46..73 (the segment after the first 45) are exactly the 28 slice-2 owners: the binary-derived owner map (element identity -> has-A / has-B) for the 37 functions equals the registry segment's map with zero mismatches, zero extras, and zero duplicates anywhere in the full 73-entry registry (all 73 element_type_identity strings are distinct, so no slice-1 owner is repeated in the slice-2 segment).
- Combined totals from the binary side: 28 owners / 37 functions in slice 2; 73 owners / 98 functions combined — matching the updated census constants in the code.

## Diff-shape verdict — CONFIRMED (+243/-2, only the permitted changes)

- The -2 lines are exactly the two slice-1 census constants: BS_SIMPLE_ARRAY_DESTRUCTOR_OWNER_COUNT 45 -> 73 and BS_SIMPLE_ARRAY_DESTRUCTOR_FUNCTION_COUNT 61 -> 98. No other line of the slice-1 file was deleted or modified.
- Everything else in the diff is pure addition: the three slice-2 census constants (SLICE2_OWNER_COUNT=28, SLICE2_FUNCTION_COUNT=37, SLICE2_START=45), the 28 registry entries, and the 4 slice-2 tests named in the impl record (slice2_registry_matches_census, slice2_destroy_buffer_releases_buffer_then_zeroes_in_order, slice2_destroy_buffer_with_null_buffer_writes_nothing_beyond_vtable, slice2_scalar_deleting_destructor_flag_controls_self_release).
- Byte comparison of the full old (16f12ef) and new (3e62c4d) blobs, both fetched with git show from the PC worktree: the entire file prefix up to the owner-count constant (module docs, BsSimpleArrayHeader, both destroy_buffer bodies, BSSimpleArray<T>, scalar_deleting_destructor, the entry type and constructor) has identical SHA-256 in both blobs; the slice-1 registry segment (first 45 entries) is identical; the slice-1 test segment is identical apart from the closing brace of the test module moving down to enclose the appended slice-2 tests.

## Helpers unchanged — slice-1 manager-hook judgement carries over

destroy_buffer (both impls), scalar_deleting_destructor, and the BsSimpleArrayHeader / BSSimpleArray<T> layout types are byte-identical to slice 1's 16f12ef versions (prefix SHA-256 equality above, which covers all of them — they all precede the census constants in the file). Stated explicitly per the brief: because the helpers are byte-identical and this lane re-verified from the binary that the buffer free path ([VTBL+8] -> thunk `mov ecx, 0x01090a78; jmp 0x0086ba60`) and the class-B self-free path (direct call to 0x0086ba60 with ecx = 0x01090a78) converge on the identical manager entry and global, the slice-1 RA's manager-hook judgement carries over to all 37 slice-2 functions.

## Naming grep — CLEAN

The changed (added) lines of the diff were searched for FUN_, DAT_, Cls_, GlobalObjectO2 and for canon-address-shaped hex literals: no hits for the decompiler identifiers; the only hex literals in the additions are the test dummy vtable words 0x1111 / 0x2222 / 0x3333 / 0x4444, which are not canon addresses. No canon addresses appear in the added code or comments.

## Exclusions confirmed absent

- G041:245 (true 0x00b09cb0): re-disassembled here — it does follow the B skeleton (19 insns, ret 4), VTBL 0x00e967a8, but the word at VTBL-4 is 0x00726564 (string bytes, measured by this lane), not a Complete Object Locator pointer, so no RTTI identity exists for it. It is not among the 37 and has no registry entry — correctly held.
- G041:18's row: no separate code; its true function is the slice-1 S012:426 function (see set derivation), so the row flips with its twin.
- All 9 D-SEH VAs (0x005e0120, 0x005eb550, 0x005eb680, 0x005ebb20, 0x005ebbb0, 0x005f37b0, 0x005f38c0, 0x0060ae60, 0x006caf60): each re-disassembled here — 43 instructions to first ret (SEH frame), matching neither skeleton; none is among the 37. The D-SEH-only owner identities PBVNavMeshInfo@@, PAVTESObjectREFR@@ and PAUBoundsEdge@PathSmoother@@ appear nowhere in the committed file. PAUNavMeshObstacleEdge@@ appears once, at the slice-1 registry entry (has-A only), which is the strict G014:2 function — the D-SEH function of that owner is a distinct VA and is not counted or claimed; the same applies to the other D-SEH owners that share an identity with a strict row (their registry A/B flags match the strict functions only, per the owner-map equality above).

## Per-function verdicts

Owner column = element_type_identity exactly as read from the exe TypeDescriptor (and as recorded in the registry entry).

| VA | Owner (element identity) | Class | Verdict | Failing element |
|---|---|---|---|---|
| 0x00415db0 | PAVTESBoundObject@@ | A | PASS | — |
| 0x00548d60 | PBD | A | PASS | — |
| 0x005490b0 | PBD | B | PASS | — |
| 0x00549100 | F | B | PASS | — |
| 0x005491a0 | ULookIK_Head_DATA@LookIK_DATA@@ | B | PASS | — |
| 0x00557de0 | PAVBGSHeadPart@@ | A | PASS | — |
| 0x0062fa20 | PAVSpecialBookTextItem@SPECIALBookMenu@@ | A | PASS | — |
| 0x0062fa50 | PAVSpecialBookButton@SPECIALBookMenu@@ | A | PASS | — |
| 0x006499d0 | PAUSubtitleData@HUDMainMenu@@ | A | PASS | — |
| 0x006582e0 | PAVTESLoadScreen@@ | A | PASS | — |
| 0x00668530 | PAUMessageMenuEntry@MessageMenu@@ | B | PASS | — |
| 0x0067ceb0 | PAVOption@StartMenu@@ | B | PASS | — |
| 0x0067cf00 | PAVUserOption@StartMenu@@ | B | PASS | — |
| 0x006b5580 | PAD | A | PASS | — |
| 0x006b55b0 | PAD | B | PASS | — |
| 0x006caee0 | UReconstructFormData@@ | A | PASS | — |
| 0x006caf10 | UOffsetData@@ | A | PASS | — |
| 0x006cfa70 | PAVBGSLoadFormBuffer@@ | A | PASS | — |
| 0x0070c6d0 | PAVActor@@ | A | PASS | — |
| 0x00743330 | PAVTESIdleForm@@ | A | PASS | — |
| 0x00743360 | PAVTESIdleForm@@ | B | PASS | — |
| 0x0077a790 | PAVItemChange@@ | A | PASS | — |
| 0x0077a820 | PAVItemChange@@ | B | PASS | — |
| 0x0079c4a0 | VCoverReservation@@ | A | PASS | — |
| 0x0079c4d0 | VCoverReservation@@ | B | PASS | — |
| 0x007c3510 | PAVBGSBodyPart@@ | A | PASS | — |
| 0x007c35f0 | PAVBGSBodyPart@@ | B | PASS | — |
| 0x007e6130 | UActorAvoidanceData@DetailedActorPathHandler@@ | A | PASS | — |
| 0x007e6190 | UActorAvoidanceData@DetailedActorPathHandler@@ | B | PASS | — |
| 0x007efc60 | VSandBoxChoiceListItem@@ | A | PASS | — |
| 0x008e3080 | UBoneTransf@bhkRagdollController@@ | A | PASS | — |
| 0x00aa8140 | VNiFrustumPlanes@@ | A | PASS | — |
| 0x00bca460 | PAVBSHash@@ | B | PASS | — |
| 0x00bf5090 | UButtonIcon@@ | A | PASS | — |
| 0x00bf50c0 | UButtonIcon@@ | B | PASS | — |
| 0x00bf9f30 | PAUsPrintData@DebugText@@ | A | PASS | — |
| 0x00bf9f60 | PAUsPrintData@DebugText@@ | B | PASS | — |

## Totals

- Slice PASS: 37 / 37
- Slice FAIL: 0
- Rows held: 1, named: G041:245 (true VA 0x00b09cb0, class B shape, owner UNIDENTIFIED — no RTTI COL/TypeDescriptor for VTBL 0x00e967a8) — correctly excluded from this slice, held for identification evidence. The 9 D-SEH rows are likewise outside this slice by prep definition (follow-on mini-slice), not held against it.
