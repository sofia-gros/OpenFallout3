# S2-GEN-S001-SL6 — STATUS

Lane: S2-GEN-S001-SL6-IMPL (STEP 2, ledger-S001 slice SL-6, keyed + triple groups, worktree A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD 78f77cd SL-5).
Scope: SL-6 = 8 rows per PAIRS-ANALYSIS §3: R9(4) keyed flag list + R47(2) triple get + R48(2) triple set+get, in crates/fo3_gamebryo_core/src/extra_data.rs.
Baseline: ledger-S001 843 rows, 327 合格 after the SL-4 batch (per brief). Exe MD5 cca1519163124089e768cfe336c416a5 ✓ (VM copy verified).
Stage 0: status created; PAIRS-ANALYSIS SL-6/R9/R47/R48 sections read; w27 HEAD = 78f77cd confirmed via PC git log.
Stage 1 DONE: candidate table (ledger verdicts from canonical ledger-S001.tsv field 5; tree grep against w27 extra_data.rs @ 78f77cd, 5500 lines):

| ledger line | VA | group | params (binary-pinned) | ledger verdict | tree grep | disposition |
|---|---|---|---|---|---|---|
| 623 | 0x00414150 | R9 | type 102 (0x66), bit 1, returns item | 関数がない未実装 | absent (no keyed fn) | IMPLEMENT |
| 624 | 0x00414220 | R9 | type 102, bit 2, returns item | 関数がない未実装 | absent | IMPLEMENT |
| 625 | 0x004142f0 | R9 | type 101 (0x65), bit 1, returns item | 関数がない未実装 | absent | IMPLEMENT |
| 626 | 0x004143c0 | R9 | type 101, bit 2, void return | 関数がない未実装 | absent | IMPLEMENT |
| 339 | 0x0040b9b0 | R47 | type 15, window dwords 3/4/5 (entry +0x18/+0x1c/+0x20) | 関数がない未実装 | absent | IMPLEMENT |
| 340 | 0x0040b9f0 | R47 | type 15, window dwords 0/1/2 (entry +0xc/+0x10/+0x14) | 関数がない未実装 | absent | IMPLEMENT |
| 341 | 0x0040ba30 | R48 | type 15 set, window dwords 3/4/5 | 関数がない未実装 | absent | IMPLEMENT |
| 342 | 0x0040ba70 | R48 | type 15 set, window dwords 0/1/2 | 関数がない未実装 | absent | IMPLEMENT |

Shrinkage: none — 8 → 8. No already-合格 rows, no 現代化層 rows, nothing landed by SL-1…SL-5 (only unrelated field_ref accessors exist for types 101/102). Note: types are keyed by TYPE BYTE from the GBT push immediates (0x66/0x65/0x0f), not ledger prose.

Stage 2 DONE: binary verification (exe MD5 ✓; capstone listings in step2-scratch-gen-s001-sl6/dis.txt, dis2.txt, disasm_h.py output):
- R9 (all 4 rows, identical skeleton; only type byte / vtable / bit differ): GBT(type); walk payload node list (node = {item ptr, next}, item = {key, flags}); found+set → flags |= bit, return item; found+clear → flags &= ~bit, if flags != 0 return item, else call 0x421d90 (removes that key's node+item from the payload list, freeing the item), then if payload head item == 0 && head next == 0 → remove entry by entry (0x40ecb0); not found + clear → return; not found + set → create entry if absent (ALLOC 0x14, inline stores: type byte, next=0, payload dwords 0,0) + ADD (0x40a320), then call 0x420c00(entry, key, bit). NO SEH frame in R9 bodies.
- Helper 0x420c00 (find-or-append on an entry): find via 0x41f440 (walk, return item or null); found → item.flags = value (OVERWRITE store, not OR), return item; not found → ALLOC(8) item zeroed, item.key = key, link via 0x49fac0, item.flags = value, return item. Helper 0x49fac0 (list link): new item becomes the payload head item; the previous head item is moved into a freshly allocated node behind it (PREPEND). From R9 the found-branch of 0x420c00 is unreachable (R9 already walked), but the helper is modelled with its exact semantics.
- Helper 0x421d90 (entry, key): removes the key's node+item from the payload list (head case via 0x415d70 pull-up, other cases via 0x421610 extract-by-item) and frees the item. Observable effect = the key's pair is gone from the list.
- R47/R48 (all 4 rows): GBT(15); absent → call 0x40af40(this, reference); then copy the 3-dword window out (get) or store the by-value triple into the window and copy it to the out param (set, ret 0x14). Window A = payload dwords 3/4/5, window B = payload dwords 0/1/2 — per-row, both windows of the SAME type-15 entry.
- Helper 0x40af40 (ledger line 308, NOT an SL-6 row — internal seam only): GBT(15); present → return it; absent → ALLOC(0x24), call ctor 0x41ec50(new, reference), ADD(entry or null), return entry. Ctor 0x41ec50: type byte 0x0f, next=0; payload dwords 0/1/2 copied from the object returned by a virtual call on the reference object; payload dwords 3/4/5 copied from reference+0x20/+0x24/+0x28. Entry total 0x24 bytes = 6 payload dwords.

Modelling decisions (DISCLOSURES for the RA):
- D-SL6-1 (R9 list representation): canon payload is a heap node chain ({item ptr, next} nodes; items are separate 8-byte heap objects {key, flags}). Following the landed child-key (R24/R25) precedent in this same file, the model represents the observable sequence inside payload_dwords as (key, flags) dword pairs in walk order; an empty list is zero pairs. The canon created entry's two zero head dwords are the head node itself, which the pair sequence replaces. Pointer identity of items/nodes is not represented.
- D-SL6-2 (R9 return value): canon returns the item POINTER on the found paths and on the append path. The model returns Option<u32> = the item's flags dword after the operation on exactly those paths, and None where canon returns null (not found + clear; entry absent + clear). Two canon quirks are not represented: (a) not-found+clear after a walk that ended on a non-null terminal node returns that node's pointer in canon (trace renders it as fall-through); the model returns None. (b) After the found+clear path removes the item (and possibly the entry), canon's eax holds a callee result / dangling pointer; the model returns None.
- D-SL6-3 (R47/R48 create path): canon's ctor fills all 6 payload dwords from the reference object (window B via a virtual call on it, window A from its +0x20 fields). The reference object lives outside the extra-data model (the argument is a raw pointer value in every landed seam), so a model-created type-15 entry carries 6 zero dwords. Get/set on an EXISTING entry is exact; only the values a created entry is born with differ (they are copies of external state, like SL-5 D-SL5-1's external member). Allocation failure in canon (ADD(null) + null-this helper calls, and a null write in 0x49fac0's failure path) is undefined behaviour in the original and is not modelled; the model allocator never fails, per landed convention.
- SEH/cookie frames (0x40af40, ctor): plain control flow per landed convention, not modelled.

Stage 3 DONE: implemented in w27 extra_data.rs (insertions only): module-doc paragraphs for both groups; BsExtraData keyed-item helpers (keyed_item_flags / keyed_item_set_flags / keyed_item_prepend / keyed_item_remove / keyed_list_is_empty / keyed_append_or_set) + triple_window / set_triple_window; ExtraDataList sections — keyed_flag_op + keyed_flag_bit_1/2_for_type_102, keyed_flag_bit_1_for_type_101 (Option<u32>), keyed_flag_bit_2_for_type_101 (void, per the binary's declared signature), get_or_create_entry_for_type_15 + triple_window_for_type_15_at_dword_0/3 and set_triple_window_for_type_15_at_dword_0/3 returning [u32; 3]. 9 discriminating tests (keyed_flag_table_covers_every_row, keyed_flag_set_ors_bits_and_clear_keeps_item_while_flags_remain, keyed_flag_clearing_last_bit_removes_item_then_empty_entry, keyed_flag_missing_key_clear_and_absent_entry_are_noops, keyed_flag_new_keys_prepend_in_walk_order, keyed_flag_bit_2_for_type_101_shares_the_same_elements, triple_window_reads_the_planted_window_of_each_row, triple_window_set_stores_only_its_window_and_returns_the_value, triple_window_get_or_create_makes_a_zeroed_type_15_entry). Expected test total = 131 + 9 = 140.
Stage 4 DONE: scoped PC check+test (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-w27, script A:\Project\openfo3-re\staging\run-sl6.ps1): cargo check OK (2 pre-existing manifest warnings only); cargo test -p fo3_gamebryo_core = **140 passed, 0 failed** (131 baseline + 9 new, exactly as expected). Pre-commit process check: no cargo/rustc running against w27. File MD5 verified identical VM↔PC before the build (07e4ed2535978a424a64951624a0d754).

## COMMIT (COMMIT-THEN-RECORD)
- Commit: **a865b3e** on branch port/s2-w27, stacked on 78f77cd (SL-5). Local only, no push. Tree clean after commit. 1 file changed, 459 insertions(+), 0 deletions.
- Implemented rows (8):
  - L623 0x00414150 type 102 bit 1 — ExtraDataList::keyed_flag_bit_1_for_type_102 (returns Option<u32> = item flags after op)
  - L624 0x00414220 type 102 bit 2 — keyed_flag_bit_2_for_type_102
  - L625 0x004142f0 type 101 bit 1 — keyed_flag_bit_1_for_type_101
  - L626 0x004143c0 type 101 bit 2 — keyed_flag_bit_2_for_type_101 (void return, per the binary's declared signature)
  - L339 0x0040b9b0 type 15 get window dwords 3/4/5 — triple_window_for_type_15_at_dword_3
  - L340 0x0040b9f0 type 15 get window dwords 0/1/2 — triple_window_for_type_15_at_dword_0
  - L341 0x0040ba30 type 15 set window dwords 3/4/5 — set_triple_window_for_type_15_at_dword_3
  - L342 0x0040ba70 type 15 set window dwords 0/1/2 — set_triple_window_for_type_15_at_dword_0
- Excluded rows: none. Slice shrinkage: 8 → 8 (no dedupe needed; only unrelated field_ref accessors existed for types 101/102).
- By-product (NOT counted, not an SL-6 row): the private seam get_or_create_entry_for_type_15 models helper 0x0040af40 (ledger line 308, still 未実装 in the ledger) in the form R47/R48 need; its ctor's external-object reads are disclosure D-SL6-3.
- No ledger edits, no flips (RA/CK/batch chain follows).

## Telemetry at build
- RAM free 18,933 MB / total 32,690 MB; GPU 2,502 MiB used / 8,188 MiB; A: free 93 GB; C: free 33.2 GB (both above the 30 GB floor).
