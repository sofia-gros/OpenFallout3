# S2-GEN-S001-GFG-IMPL — STATUS

Lane: S2-GEN-S001-GFG-IMPL (OpenFallout3 STEP 2, generation slice of ledger S001)
Scope: prep clusters G-F "jne-form" (8 rows) + G-G "remove-if-present" (8 rows), 16 rows ONLY.
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD verified **d25330d168d89c11be3b83bd5e3619c1ba84ec54** (GEN-S001-GE cap), tree clean before start.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — re-verified by this lane.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-s001-gfg/ (derive.py, listings.txt, tree/extra_data.rs copy).

## Candidate list (BEFORE coding) — 16 rows, current ledger verdict + tree grep

All 16 rows: current ledger-S001 field-5 verdict = 関数がない未実装 (verified per row from ledger-S001.tsv). No 合格 / 現代化層 rows in either cluster; none excluded up front.
Tree grep for an existing implementation (PC tree at d25330d, crates/fo3_gamebryo_core/src/extra_data.rs, full `fn` census read by this lane): the module has G-A field-value accessors, G-D field-address accessors, G-B entry/remove-by-type thunks, G-C ctors, G-E set-or-remove setters, and the `get_extra_data` / `get_extra_data_mut` / `remove_extra_data` / `add_entry_at_tail` seams. **No accessor exists for any G-F type (14/4/7/129/8/89/140/6) and no remove-if-present wrapper exists for any G-G type (32/28/25/47/112/90/95/117) — absent for every row.** (G-G types 32/28/25 have unrelated G-A field accessors; that is a different function, not these rows.)

### G-F (jne-form field accessors)
| ledger line | VA | type imm (exe) | field disp (exe) | verdict | tree grep |
|---|---|---|---|---|---|
| 346 | 0x0040bb20 | 14 | 0x10 (dword 1) | 関数がない未実装 | absent |
| 351 | 0x0040bbe0 | 4 | 0xC (dword 0) | 関数がない未実装 | absent |
| 352 | 0x0040bbf0 | 7 | 0xC (dword 0) | 関数がない未実装 | absent |
| 355 | 0x0040bc40 | 129 | 0xC (dword 0) | 関数がない未実装 | absent |
| 356 | 0x0040bc60 | 8 | 0xC (dword 0) | 関数がない未実装 | absent |
| 357 | 0x0040bc70 | 89 | 0xC (dword 0) | 関数がない未実装 | absent |
| 358 | 0x0040bc80 | 140 | 0xC (dword 0) | 関数がない未実装 | absent |
| 562 | 0x004117d0 | 6 | 0xC (dword 0) | 関数がない未実装 | absent |

### G-G (remove-if-present)
| ledger line | VA | type imm (exe) | verdict | tree grep |
|---|---|---|---|---|
| 524 | 0x0040fce0 | 32 | 関数がない未実装 | absent |
| 563 | 0x004117e0 | 28 | 関数がない未実装 | absent |
| 564 | 0x00411800 | 25 | 関数がない未実装 | absent |
| 566 | 0x00411870 | 47 | 関数がない未実装 | absent |
| 587 | 0x00412250 | 112 | 関数がない未実装 | absent |
| 598 | 0x00413160 | 90 | 関数がない未実装 | absent |
| 599 | 0x00413180 | 95 | 関数がない未実装 | absent |
| 601 | 0x00413250 | 117 | 関数がない未実装 | absent |

## Own exe derivation (this lane, capstone on the VM exe copy)

**G-F 8/8:** `push <type>; call lookup; test eax,eax; jne found; ret` (returns the null lookup result = 0); `found: mov eax,[eax+disp]; ret`. The branch form is inverted versus G-A (je-to-zeroing) but the computation is identical: lookup, absent → 0, present → the dword at the displacement. Only type 14 reads dword 1 (+0x10); the other seven read dword 0 (+0xC). Ledger traces agree with the binary on all 8 rows (including type 8's pointer-valued dword 0 — the port returns the raw dword, as with G-A).

**G-G 8/8:** `push esi; push <type>; mov esi,ecx; call lookup; test eax,eax; je done; push 1; push eax; mov ecx,esi; call remove-by-entry; done: pop esi; ret`. The bodies **gate on the lookup first** — they do NOT call the remove-by-type callee, and they do NOT call the remove callee unconditionally. The callee is the remove-by-entry function (entry pointer + delete flag 1 on the stack, list in ecx), disassembled in full by this lane:
1. Null entry → return immediately (unreachable from these wrappers, which gate).
2. Read the entry's type byte; find the entry's predecessor in the chain and unlink: predecessor's next (or the list head when there is no predecessor) takes the entry's next.
3. Lookup-cache coherence (clear the cached slot for the type when this list is the cached one and type ≤ 0x8C) and epoch bump — the same unmodelled acceleration seam as the lookup/remove-by-type contracts.
4. Delete flag 1 → destroy the entry through its vtable deleting destructor (modelled as drop). (Flag 0 would instead zero the entry's next link and keep it; no G-G row passes 0.)
5. Presence-flag clear: if `type >> 3 < 0x12`, clear the type's presence bit — the same clear semantics as the RA-GB-proven remove-by-type contract, **but reached only when the lookup found an entry**. All 8 types (32/28/25/47/112/90/95/117) pass the < 0x12 gate. Lock enter/leave around the body is the same unmodelled coherence seam.
Key contrast with G-B remove-by-type: that callee walks the chain with no presence-flag gate and clears the flag whether or not an entry was found; the G-G shape does nothing at all when the (flag-gated) lookup reports absent — an entry hidden behind a cleared presence flag survives, and the flag is not touched.

No canon UB instance encountered in these 16 bodies (no unconditional dereference of a possibly-null pointer: G-F branches on the lookup result, G-G gates before the callee, and the callee itself null-checks its entry argument).

## Stages
- [x] Inputs read; exe MD5 verified; worktree HEAD/clean verified; candidate list + verdicts + tree grep recorded (above, before coding)
- [x] Own exe derivation: G-F 8/8 jne-form field reads; G-G 8/8 lookup-gated remove-by-entry; remove-by-entry callee fully disassembled
- [x] Implementation in extra_data.rs (+266 lines, 1 file: header doc for both groups, `remove_found_entry` remove-by-entry seam helper, 8 G-F `field_for_type_<T>_at_dword_<N>` wrappers, 8 G-G `remove_present_entry_for_type_<T>` wrappers, BRANCHED_ACCESSOR_TABLE / REMOVE_IF_PRESENT_TABLE and 8 new tests)
- [x] Scoped test (PC, private target A:\tmp\s2gfg-target, CARGO_BUILD_JOBS=2): `cargo test -p fo3_gamebryo_core extra_data` — **37 passed, 0 failed** (29 prior G-A…G-E tests + 8 new G-F/G-G tests; 9 filtered out)
- [x] Commit + record (Improvement #19). Pre-commit process check: one cargo.exe running (started 16:11:56, another lane's work; my own scoped test had already finished) — not identified as a w27 build; commit proceeded and the tree is clean after it.

## Commit
**231cf08a8049c3616e7cd7b7c3b5f24fb049df6a** on branch port/s2-w27 (parent d25330d), local only, tree clean after commit.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+266 lines).

## Implemented rows (16)
G-F (ledger line, VA, type, disp): 346 (0x0040bb20, 14, 0x10), 351 (0x0040bbe0, 4, 0xC), 352 (0x0040bbf0, 7, 0xC), 355 (0x0040bc40, 129, 0xC), 356 (0x0040bc60, 8, 0xC), 357 (0x0040bc70, 89, 0xC), 358 (0x0040bc80, 140, 0xC), 562 (0x004117d0, 6, 0xC) — as `field_for_type_<T>_at_dword_<N>` wrappers over the existing `field_dword_or_zero` helper (the jne branch form is a vehicle; the computation matches G-A exactly).
G-G (ledger line, VA, type): 524 (0x0040fce0, 32), 563 (0x004117e0, 28), 564 (0x00411800, 25), 566 (0x00411870, 47), 587 (0x00412250, 112), 598 (0x00413160, 90), 599 (0x00413180, 95), 601 (0x00413250, 117) — as `remove_present_entry_for_type_<T>` wrappers over the new `remove_found_entry` seam helper.

## Excluded rows
None. All 16 rows matched the exe-derived shapes exactly; ledger traces agree with the binary on every row.

## Notes for the re-audit / flip lane
- G-G does NOT use the G-B remove-by-type seam: the wrappers gate on the flag-gated lookup first, so (a) an entry hidden behind a cleared presence flag is NOT removed, and (b) when no entry is found the presence flag is NOT cleared. Both contrasts with remove-by-type are covered by dedicated tests (`remove_if_present_respects_presence_flag_gate`, `remove_if_present_does_nothing_when_type_absent`).
- The remove-by-entry callee's flag clear (`type >> 3 < 0x12`) matches the RA-GB-proven remove-by-type clear semantics, but is only reached on the found path; all 8 G-G types pass the gate.
- The callee's delete-flag-0 branch (zero the entry's next link, keep the entry) is not exercised by any G-G row (all pass 1) and is not modelled.
- G-F type 14 is the only row reading dword 1 (+0x10); the rest read dword 0 (+0xC).
- No ledger edits, no flips by this lane.
