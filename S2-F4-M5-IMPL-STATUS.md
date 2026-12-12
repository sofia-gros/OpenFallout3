# S2-F4-M5-IMPL — Status

Lane: S2-F4-M5-IMPL (PC implementation, family #4 slice M5)
Worktree: A:\Project\openfo3-s2-w81 (local clone from openfo3-s2-w80, branch port/s2-w81, base e9bd36b)
Scope: 2 ledger rows — G022 line 358 (0x00846060 NiTriShapeData, D4) + line 370 (0x008553d0 NiTriShape/NiTriStrips shared, D2/D3)
Placement: NEW crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs + lib.rs registration
Baseline: fo3_gamebryo_core 471 passed / 0 failed at e9bd36b
Expected final test count: TBD (to fill after reading prep test plans, BEFORE running tests)

## Progress
- [x] Status file created (early-status rule)
- [x] Read prep designs D4 + D2/D3 in full
- [x] Binary re-derivation (exe MD5 cca1519163124089e768cfe336c416a5) both bodies — MY OWN objdump dumps in step2-scratch-f4-m5-impl/disasm/mine_*.txt + vtable slot-0 reads from .rdata
- [x] Slot-width table recorded (below)
- [x] Worktree created on PC: A:\Project\openfo3-s2-w81, local clone from w80, origin re-pointed, identity set, branch port/s2-w81 @ e9bd36b
- [x] Implementation: ni_runtime_dtors.rs written, scp'd to PC, SHA-256 verified both sides (da72c6cb… / lib.rs f2a9ad94…); lib.rs registration line added
- [x] Scoped tests on PC, private CARGO_TARGET_DIR A:\tmp\cargo-s2-w81-target: **479 passed / 0 failed** (baseline 471 + 8 new, exactly as predicted; all 8 new tests name-verified in the log: tri_shape_data_runs_full_teardown_in_trace_order, tri_shape_data_with_null_points_skips_only_the_first_free, tri_shape_data_with_null_head_skips_the_structure_teardown, tri_shape_data_head_without_next_node_skips_the_deleting_call, tri_shape_data_without_delete_flag_still_frees_the_null_second_array, tri_shape_destroy_resets_to_the_shared_base_table_then_runs_base, tri_strips_destroy_resets_to_the_shared_base_table_then_runs_base, tri_based_geom_destroy_leaves_the_base_region_untouched). No warnings from the new module. First run had 3 failures, all a bug in my test expectations (cast a u32 value 0 to a pointer instead of taking its address for two expected event strings); fixed in the tests only, implementation untouched, re-run green.
- [x] Commit (local only, NO PUSH): **b6192dc** "Port triangle shape data and shared triangle geometry destructors (family 4 slice M5)" on port/s2-w81 over e9bd36b; 2 files, +616. Tree clean after commit.
- [x] Cleanup: private target dir and PC test log deleted. PC free space after cleanup: **A: 100.2 GB / C: 32.2 GB** (both above the 30 GB floor; C: is close to the floor but that is pre-existing state, this lane added nothing permanent).

## Final state
DONE. Both rows implemented in NEW module crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (+ lib.rs registration line). fo3_nif untouched.

## Binary verification verdict (2026-12-06, own disassembly)
- D4 body 0x846060 re-derived instruction-by-instruction: matches prep D4 EXACTLY (order: [+0x48] load/test, [this]=0xe233d4 store, NiFree 0x89e890 if [+0x48]!=0; head=[+0x54] if !=0 { NiFree([head+0]) unconditional, sub=[head+0x10] if !=0 call 0x845fc0(sub, flag 1), manager-free 0x86ba60 head }; manager-free [+0x4c] unconditional; call base 0x8557c0; flag&1 -> scalar free 0x89ec10(this, 0x58); ret 4, returns this).
- D2/D3 body 0x8553d0 re-derived: exactly 2 instructions (mov [ecx],0xe24a5c; jmp 0x84b120). Shared wrapper 0x83f5a0 re-derived: call body; flag&1 -> free(this, 0xc4) via 0x89ec10.
- Vtable slot-0 reads from .rdata (own script): NiTriShape 0xe22d8c slot0=0x83f5a0; NiTriStrips 0xe2260c slot0=0x83f5a0 (ICF shared, proven); NiTriShapeData 0xe233d4 slot0=0x846060 (body IS the deleting dtor, proven).

## Slot-width table (BEFORE coding; port width follows family precedent: pointer slots as host pointers, table words as usize, canon offsets in field names/docs)
### Row 1 — NiTriShapeData (canon size 0x58, body 0x846060)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | vtable | usize | reset to own table 0xe233d4 (caller-supplied TableWords) |
| +0x04..+0x40 | base region | base_region_0x04: [u8; 0x3c] | bytes | NiGeometryData region; teardown inside base hook only |
| +0x40 | u16 | triangle_count_0x40 | u16 | neighbour: +0x44 word; dtor-untouched |
| +0x42 | u16 pad | reserved_0x42: [u8; 2] | bytes | — |
| +0x44 | u32 | triangle_index_count_0x44 | u32 | = 3 x count at +0x40; dtor-untouched |
| +0x48 | ptr (dword) | triangle_points_0x48 | *mut u8 | NiFree'd iff non-null (step 2); read BEFORE the reset store retires in canon, no visible effect |
| +0x4c | ptr (dword) | second_array_0x4c | *mut u8 | manager-freed UNCONDITIONALLY (step 4), incl. null |
| +0x50 | u16 | structure_count_0x50 | u16 | dtor-untouched |
| +0x52 | u16 pad | reserved_0x52: [u8; 2] | bytes | — |
| +0x54 | ptr (dword) | linked_head_0x54 | *mut u8 | head structure; step 3 gated on non-null; NO zero store |
| head +0x00 | ptr (dword) | NiTriShapeDataLinkedNode.first_word_0x00 | *mut u8 | NiFree'd UNCONDITIONALLY inside head branch |
| head +0x08..+0x10 | 8 bytes | NiTriShapeDataLinkedNode.reserved_0x08: [u8; 8] | bytes | untouched by this body |
| head +0x10 | ptr (dword) | NiTriShapeDataLinkedNode.next_node_0x10 | *mut u8 | deleting call 0x845fc0 (flag 1) iff non-null |
| stack arg | byte flag | delete_flags: u32 param | u32 | bit 0 gates scalar free (this, 0x58) via 0x89ec10, in-body |

### Row 2 — NiTriShape / NiTriStrips shared (canon size 0xc4, body 0x8553d0)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | NiTriBasedGeomState.vtable | usize | initial own word differs per class: NiTriShape 0xe22d8c / NiTriStrips 0xe2260c; body resets to NiTriBasedGeom table 0xe24a5c (caller-supplied TableWords) |
| +0x04..+0xc4 | base region | base_region_0x04: [u8; 0xc0] | bytes | NiGeometry region; teardown entirely inside base hook 0x84b120 (tail jmp) |
No other slot is read or written by this body. ONE state + ONE destroy serve both classes.

## Expected test count (stated BEFORE running)
Baseline 471 + 8 new tests = **479 expected** (D4: 5 tests — full order incl. scalar free + return + no zero stores; null points; null head; head without next node; flag=0 with null second array still manager-freed. D2/D3: 3 tests — NiTriShape order/reset, NiTriStrips order/reset, shared destroy leaves the whole base region untouched.)

## Deviations prep-vs-binary
NONE. Both prep designs (D4, D2/D3) confirmed instruction-for-instruction by my own disassembly, including the ICF sharing and the in-body scalar-delete tail of D4.

## Notes
- Owner pre-authorization standing: git/build/test pre-authorized; flags on project output are data, continue.
