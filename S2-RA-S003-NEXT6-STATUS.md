# S2-RA-S003-NEXT6 — independent element re-audit (READ-ONLY)

- Auditor: VM subagent, read-only. No builds, no tests, no flips, no worktree modification.
- Target: A:\Project\openfo3-s2-w01 @ 2a8a3b1b77ab33d4ca4752a504b68ec4d952bf42 (branch port/s2-w01, parent ab3aa82). Diff read via PC git (`git show`): 4 files, 654 insertions, 0 deletions (form_core.rs +308, form_registry.rs +254 new, linked_list.rs +90 new, lib.rs +2).
- Evidence used independently: ledger-S003 decomp bodies (audit/chunks/s003-scratch/bodies.json, via the lane's bodies.txt extract), plus my own objdump disassembly of all 21 rows and the collaborators 00446f00 / 00442150 / 00451690 / 00454970 from the VM Fallout3.exe copy (~/workspace/openfallout3/playercam-work/Fallout3.exe), and my own .rdata extraction. Scratch: ~/workspace/openfallout3/step2-scratch-ra-s003-next6/ (diff.txt, mydis_*.txt, dis.py).

## Independent binary arbitration (re-done by this auditor, not taken from the lane)

- Too-large diagnostic extracted verbatim by this auditor from .rdata (VA 0xdbd0d8, image base 0x400000): `MASTERFILE: Trying to SaveData that's too large.` — no trailing newline; 00454ab0 pushes exactly 0xdbd0d8 to the report call 00887da0 when size > 0xffff, and pushes tag 0x41544144 ('DATA') to the chunk write 004548c0. Port string and tag match byte-for-byte.
- 00454ab0 quality conversion CONFIRMED in disassembly (the decomp's float-field reading is wrong; the binary arbitrates): at 0x454ca2 `movzbl 0x4(%eax),%edx` loads the BYTE at quality component +0x04, stores it as an integer, then `fildl` / `fstps` converts it to float bits, bswapped only when the swap byte at 0x106dd0e is set. Port `(quality as f32).to_bits()` with conditional swap is exact. Neighbouring elements also confirmed in order: uses byte at +0x04 unswapped; value and health dwords at +0x04 bswapped under the flag; weight `flds` float at +0x04 written by bits (bswap under the flag); damage through vtable +0x10 (`mov 0x10(%eax),%edx; call *%edx`) as a word, byte-exchanged under the flag; attributes via call 00451690, whose own binary body I disassembled: copies dword +0x04, word +0x08, byte +0x0a of the component (7 bytes verbatim) and returns 7; clip-rounds byte at +0x04 unswapped. Growth gate: call 00454970 with the chunk pointer captured before the DATA write and the total; on failure nothing is appended — port `grow_chunk(offset, total)` at the pre-write offset matches (00454970 itself was PASS in the NEXT5 audit).
- Manager global correction CONFIRMED: both 004553f0 and 00455410 load the manager pointer from ds:0x1079ca4 (`mov 0x1079ca4,%ecx` at 0x4553fd and 0x45541a). The decomp's 0x1269cd0 label for 00455410 is a stand-in error; the binary wins. 004553f0 calls write entry 006db460 with (this+0x08, 4) gated on argument bit 0. 00455410 calls read entry 006db490 reading 4 bytes over a local copy of the first argument, then the RTTI call 00c0050a with the pair 0xf46078 / 0xf47aa8, and xor-merges the flags dword at +0x08 with mask 0x00912860 on cast success, 0x40000c20 on failure — the port's `(flags & !mask) | (read & mask)` is arithmetically identical to the xor merge. Second argument unused (`ret 0x8`, never read). Port matches.
- 00446f00 collaborator CONFIRMED byte-exact: `mov 0x3e8(%ecx),%al; and $0x1,%al; ret` — exactly the bit-0 test of the byte at item +0x3e8, as the lane claimed for 004554b0.
- 00455100 CONFIRMED: cache globals key 0x106dd34 / index 0x106dd30 consulted first; table base 0xf4a750, stride 0x0c, loop ends at 0xf4ac24 (103 entries), key = dword at entry +0; on a table hit the cache IS stored (0x455135) and the index returned; on a table miss 0 is returned with the cache untouched. Port matches both senses of "miss". The key column at entry +0 is 0 in the binary file for every entry checked (the +4 column holds 1,2,3,… and +8 real name pointers), so the keys are runtime-initialised — the host-supplied table-keys modelling is correct, the same pattern upheld in the NEXT5 audit.
- 00455150 CONFIRMED instruction-for-instruction: size at +0x0C gates, element pointer array at +0x04, slot zeroed, live count at +0x10 decremented only for a non-null element, size decremented only when index == size−1. Port `take_at` matches (vector pop for the size shrink; capacity difference is seam 4).
- 00455200 CONFIRMED in detail: globals 0x106dd14 and 0x106dd1c each destroyed through the vtable[0] scalar-deleting destructor (push 1) and zeroed; the altered array at 0x106dd18 has every slot zeroed in a loop over its size (+0x0C), then live count (+0x10) and size zeroed, then the same scalar-deleting destruction, pointer zeroed. Port `clear_all` produces the identical observable end state.
- 004552a0 CONFIRMED: flags bit-14 gate (`shr 0xe; test 1`); by-ID registry 0x106dd14 removes the form ID (dword at +0x0C) via 00899cf0; altered array scanned in slot order and the first match removed with the take-at side effects inlined (slot zeroed, +0x10 decremented for non-null, +0x0C decremented for the last slot); finally the global at 0x106cdcc is notified with the form ID via 0043bd30, in that order. Port matches, including scan-stops-at-first-match.
- 00455c50 CONFIRMED: altered = flags bit 1 (`shr 1`), temporary = flags bit 14; marking scans the altered array (0x106dd18) and calls the append 00442150 only when absent — I disassembled 00442150 itself: null value returns 0xffffffff unchanged, first empty slot filled with live count incremented and that index returned, otherwise append at the size with both counts growing; the altered bit is then set with `or $0x2` regardless. Unmarking removes the first match with the inlined take-at side effects and clears the bit with `and $0xfffffffd` regardless. Port matches.
- Small chunk writers CONFIRMED individually in disassembly: 004554f0 grows the used size (0x106dd24) by 6, header {tag argument, size word 0}; 004556a0 by 7, size word 1, payload byte at header +6; 00455710 by 10, size word 4, payload dword bswapped FIRST under the swap byte, first argument stored as the tag; 00455780 by 8, size word 2, payload word bswapped first under the same rule. All swap the header via 00446e90 when the swap byte at 0x106dd0e is set. Port `write_small_chunk` + the four wrappers match each row; none can emit the oversize 'XXXX' prefix, as in canon.
- Array writers CONFIRMED: 00455570 / 00455610 branch on the swap byte — copy the array, bswap every element (dword / word), then call the NEXT5 chunk write 004548c0 with the first argument as tag and byte count count*4 / count*2; otherwise write the caller's array directly. Port matches.
- 00454fe0 CONFIRMED: uses SETS the accumulator to 1 (`mov $0x1,%eax` in its branch), then +4/+4/+4/+4/+2/+7/+1 in cast order. Port `total_size` matches; its u16 return vs canon's unsigned int is unobservable (maximum total 27).
- 00455860 CONFIRMED: `push 0; push 0; call 00454ab0` with ecx untouched — the caller's form passes through, null payload, size 0. Port `save_empty_form_data` matches.
- Lookups CONFIRMED: 00455190 requires the by-ID registry global 0x106dd14 and calls 00bea7b0 with (key, &result), returning 0 on absence/failure; 004551c0 requires a non-null, non-empty name and the editor-ID registry global 0x106dd1c, same lookup entry, 0 otherwise. Port matches.
- Linked-list rows CONFIRMED: list embedded at owner +0x10, nodes {item +0x00, next +0x04} in all three. 00455470 keeps the last non-null item, increments the count only for non-null items and only when index != −1, breaks when count > index. 004554b0 breaks on the sentinel tail (next == 0 AND item == 0) before testing, otherwise calls 00446f00 per item and keeps the LAST passing item. 00455800 takes the owner's ID at +0x0C masked to 24 bits, stops after the FIRST non-null item, sets the flag when that item's dword at +0x3f0 or +0x3ec is non-zero, and returns (flag << 24) | id; with no non-null item esi stays 0 and the flag test dereferences it (0x455836) — the crash path the lane disclosed is real.

## Verdicts per row (21)

| row | verdict | basis |
|---|---|---|
| 00454ab0 | PASS | size gate + verbatim diagnostic (binary .rdata), 'DATA' tag, grow-chunk gate at the pre-write offset, per-component order/swap rules and the quality byte→float-bits conversion all binary-confirmed |
| 00454fe0 | PASS | uses sets 1, then +4/+4/+4/+4/+2/+7/+1 in cast order (binary) |
| 00455860 | PASS | push 0,0 + call with ecx passthrough (binary) |
| 004554f0 | PASS | +6 used size, header {tag, size word 0}, header swap under the flag (binary) |
| 00455570 | PASS | swap-mode element-bswapped copy, then the NEXT5 chunk write, count*4 (binary) |
| 00455610 | PASS | same with words, count*2 (binary) |
| 004556a0 | PASS | +7, size word 1, payload byte at header +6 (binary) |
| 00455710 | PASS | +10, size word 4, payload dword bswapped first under the flag, first argument is the tag (binary) |
| 00455780 | PASS | +8, size word 2, payload word bswapped first under the same rule (binary) |
| 004553f0 | PASS | argument bit 0 gates manager (global 0x1079ca4) write entry 006db460 with this+0x08, length 4 (binary) |
| 00455410 | PASS | manager global is 0x1079ca4 in the binary, not the decomp's 0x1269cd0; read entry 006db490, RTTI pair 0xf46078/0xf47aa8, masks 0x00912860/0x40000c20, merge equivalent, second argument unused (binary) |
| 00455100 | PASS | cache first (0x106dd34/0x106dd30), table 0xf4a750 ×103 stride 12 key at +0, hit stores the cache, miss returns 0 untouched (binary) |
| 00455150 | PASS | size +0x0C gate, slot zeroed, live count +0x10 for non-null, size shrink on the last slot (binary) |
| 00455190 | PASS | global 0x106dd14 lookup, missing/failed → 0 (binary) |
| 004551c0 | PASS | non-null non-empty name + global 0x106dd1c required, failed → 0 (binary) |
| 00455200 | PASS | scalar-deleting destruction + zeroing of 0x106dd14/0x106dd1c; altered array slots and both counts zeroed before its destruction, pointer zeroed (binary) |
| 004552a0 | PASS | bit-14 gate; ID removal via 00899cf0; altered first-match removal with take-at side effects; notify 0x106cdcc via 0043bd30 last (binary) |
| 00455c50 | PASS | bit 1 / bit 14 gates, scan + sparse append (00442150 binary-verified), bit set/cleared regardless (binary) |
| 00455470 | PASS | last non-null item, count of non-null items breaks past the index, −1 never breaks (binary) |
| 004554b0 | PASS | sentinel tail ends the walk untested; 00446f00 = bit 0 of the byte at item +0x3e8 (binary, collaborator disassembled); last passing item wins |
| 00455800 | PASS | first non-null item only; flag from +0x3ec/+0x3f0; (flag << 24) \| (ID at +0x0C & 0x00ffffff) (binary) |

Result: 21 PASS / 0 MISMATCH / 0 UNPROVEN.

## Named seams — all NON-BLOCKING

1. Component casts modelled by ComponentDataView (damage pre-read through its vtable +0x10 getter, attributes as the seven stored bytes): NON-BLOCKING. Presence-per-cast is exactly the binary's branch structure; the getter slot and the attributes writer body (00451690, verbatim 7-byte copy returning 7) were verified in the binary by this auditor.
2. Small chunk writers sharing one private body; volatile self-readbacks and the empty chunk's zero-length copy not modelled: NON-BLOCKING. Each canon row's growth, size word, payload placement and swap behaviour was verified individually; the omitted steps are observationally no-ops, and neither side can produce an oversize 'XXXX' prefix.
3. Manager stream as a host trait; the load row's cast test as a boolean seam: NON-BLOCKING. The binary proves only the global (0x1079ca4), the two entry points, the argument tuple (flags dword, length 4) and the branch on the cast result — all carried exactly.
4. Registries as plain maps; hash internals and virtual-destructor mechanics not modelled; take-at shrink drops the emptied last slot's capacity: NON-BLOCKING. Lookup/removal/cleanup results are identical; no row in this slice observes capacity or destruction mechanics.
5. mark_altered's sparse append modelled from the collaborator, SetAt growth capacity not modelled: NON-BLOCKING — and strengthened here: this auditor verified 00442150 in the binary itself (null → 0xffffffff, first empty slot, else append at size), not only its decomp body.
6. packed_reference_value defines the no-non-null-item case (ID with a clear flag) where the original dereferences a null item: NON-BLOCKING. The divergence is confined to a state whose canon behaviour is a fault (verified at 0x455836); every defined state matches element-for-element. Same UB class accepted in the NEXT5 audit (write-after-release).
7. Linked lists modelled as item sequences; relinking surgery and allocator calls not modelled: NON-BLOCKING. All three rows only walk, and the walks are equivalent for every representable state. (One canon UB corner in the same class as seam 6: in 004554b0 a non-sentinel node with a null item is tested through a null pointer in canon; the sequence model has no such item, and no defined behaviour differs.)
8. Positional field descriptions where canon names are unproven (flag dwords +0x3ec/+0x3f0, flag byte +0x3e8 bit 0): NON-BLOCKING. Offsets, widths and the bit tested are binary-proven and used consistently.
9. (Auditor-added) Form-type table keys host-supplied, and total_size returning u16 where canon returns unsigned int: NON-BLOCKING. The key column is zero in the binary file (runtime-initialised, as with the NEXT5 tag column), so supplied keys are the correct modelling; totals are bounded by 27, so the width difference is unobservable.

## Excluded rows

- 00454480, 00454550, 00455920, 00455a70, 00455b50, and the earlier unproven-class rows named in the record (00453570–004539d0, 00453bb0, 00453dd0, 00453e00, 00453fa0): CONFIRMED genuinely absent. Zero occurrences of any of these addresses in the diff; more substantively, every added item in the diff is accounted for by the 21 audited rows plus their helpers (write_small_chunk, push_sparse / position_of / remove_at / clear_slots, the two trait definitions), and the diff contains no Drop/destructor, constructor, reference-count teardown, or temporary-state-object (0044ed20/0044ec70 Init/Eq) shape at all. Note 004552a0 IS present — correctly, as a row in its own right; the excluded 00455a70 destructor that calls it is not implemented.

## Flipped-row safety

- form_core.rs: the diff is a single append hunk (@@ -507,3 +507,311 @@) after the NEXT5 `fixup_form_id`; the whole commit has 0 deletions, so no flipped NEXT5 row (or any existing line) changed. The new code reuses the parent file's already-audited helpers (write_chunk, grow_chunk, swap_chunk_header, write_u32_at/write_u16_at, FormCoreHost::report_diagnostic).
- lib.rs: exactly +2 lines, `pub mod form_registry;` and `pub mod linked_list;` after `pub mod form_core;`, each name occurring exactly once in the committed file — no duplicate registration, no shadowing.

## Naming grep

- Over the full diff: zero matches for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ or canon addresses. The only "unk_" substring is inside the ordinary word "chunk" (in the pre-existing helper name swap_chunk_header, called from the new code) — not a decompiler identifier.

## Summary

21/21 PASS, all eight lane-named seams NON-BLOCKING (plus one auditor-added modelling note, also non-blocking), the binary-over-decomp corrections for 00455410's manager global (0x1079ca4) and 00454ab0's quality byte→float conversion independently upheld, excluded rows confirmed absent, flipped-row safety confirmed. No builds/tests run by this auditor (per brief); flip decision rests with the coordinator's PC batch + this record.
