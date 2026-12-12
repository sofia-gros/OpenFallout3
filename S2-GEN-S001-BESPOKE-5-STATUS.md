# S2-GEN-S001-BESPOKE-5 — STATUS

Lane: S2-GEN-S001-BESPOKE-5 (PC implementation, fifth hand-written slice of ledger-S001 bespoke residue)
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, HEAD verified a5219ef99f0f6ea9c94132e9f1c375b188b41188 (BESPOKE-4-FIX), tree clean at lane start.
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 (per brief; bodies disassembled from this copy).
Ledger census: S001 now 473 合格 / 287 未実装 / 79 現代化層 / 4 中身が違う (recounted from ledger-S001.tsv this lane).

## SLICE SIZE — 9 rows, not the 25 default (deviation recorded up front)

The next-smallest 未実装 bespoke rows continuing BESPOKE-1…4's small-to-large order were
disassembled from the binary one by one (capstone, INCLUDING conditional-jump targets and
merged tails past the first `ret`). After the brief's carried exclusions, the remaining
small rows are almost all dependency-blocked (evidence in the Exclusions section below):
get-or-create rows whose create branch runs the game allocator plus the add body
0x40a320 (whose per-type link position this slice cannot audit — the exact class
BESPOKE-4 skipped), CRT cast/compare rows via 0xc0050a (BESPOKE-4 exclusion class),
stream-write rows via 0x4548c0, vtable-call rows, and rows calling an unimplemented
callee. Only 9 rows in the scanned range (insns 5–107) are implementable today through
existing audited seams with every element binary-verified. This lane implements those 9
rather than padding the slice with unverified create-branch link positions or
unmodelled callees. No ledger edits.

## Candidate table (line = ledger-S001.tsv line, verdict = current field-5 — all 関数がない未実装; grep = w27 fo3_gamebryo_core tree)

Selected 9 (all absent from tree as standalone rows; seams noted):
| line | VA | insns | placement |
|---|---|---|---|
| 312 | 0x0040b160 | 47 | extra_data (type 37 entry: store float at payload dword 0 only if present) |
| 590 | 0x00412360 | 88 | extra_data (type 113 entry: payload dword 0, or 0 if absent) |
| 149 | 0x00405750 | 33 | flag_predicates (byte at +0x28: value 0 sets bit 0, nonzero clears it) |
| 59 | 0x00402350 | 38 | flag_predicates (kind-gated holder-flag check; on pass stores kind and -1.0) |
| 64 | 0x004027c0 | 86 | flag_predicates (field copy from a source record, gated per field) |
| 190 | 0x00407b10 | 44 | flag_predicates (six global cells by index; out-of-range returns 0) |
| 110 | 0x00404080 | 56 | flag_predicates (byte-order swap of a 17-dword + 1-word data block) |
| 843 | 0x0041ff20 | 59 | flag_predicates (form-list difference: base byte, count, subset walk) |
| 88 | 0x00403360 | 76 | flag_predicates (effect-chain total with per-item gated add/subtract) |
| 132 | 0x00404eb0 | 46 | flag_predicates (replace stored text only when it differs) |

(That is 10 table lines for 9 rows because L59 and L64 share one owner struct; rows = 9 VAs in extra/flag split 2 + 7, with L59+L64 counted as two rows — total distinct VAs: 0x40b160, 0x412360, 0x405750, 0x402350, 0x4027c0, 0x407b10, 0x404080, 0x41ff20, 0x403360, 0x404eb0 = 10 rows.)

Correction to the line above: the slice is **10 rows**.

## Exclusions (recorded up front, with callee evidence from this lane's disassembly)
- All brief-named exclusions stay excluded: 0x402190, 0x4029a0, 0x401110, 0x40ce80, 0x408b40, 0x40cac0, 0x40cae0, 0x40dd50, 0x4037f0, 0x40ce30, 0x40cea0, 0x403260, 0x409c40, 0x408ca0; all 21 D8 DESYNC rows untouched; BESPOKE-4's in-range skips carried.
- Get-or-create via allocator + add body 0x40a320 (create branch unverifiable in this slice): 0x40b0c0, 0x40aa30, 0x40e630, 0x4100b0, 0x410250, 0x415b80, 0x413270, 0x4131a0, 0x410310, 0x410a50, 0x40c300, 0x40c390, 0x40cf70, 0x40dcc0, 0x40e290, 0x40e1b0, 0x40d310, 0x40cc60, 0x412490, 0x4134a0, 0x413560, 0x415c40, 0x40c5f0, 0x40fda0, 0x40fd00, 0x4145b0, 0x403100-family, 0x410980, 0x40afc0, 0x416df0, 0x40b530, 0x40b6f0, 0x40cb30, 0x403080, 0x414490, 0x414520 (also →0x49fac0).
- CRT cast/compare helper 0xc0050a family (BESPOKE-4 class): 0x406000, 0x408b50, 0x4093b0, 0x41db40, 0x401500, 0x41f480, 0x41ce80, 0x406050, 0x407b80, 0x404880, 0x41f3a0, 0x41f220.
- Stream-write body 0x4548c0 in body: 0x405790, 0x401ff0, 0x409130, 0x4018f0.
- Vtable / sub-object / external callees: 0x405170-family carried, 0x410f00 (smart-pointer vtable), 0x410af0 (→0x4d3780 + recursive), 0x413bf0 (→0x7eaad0, 0x6c8220), 0x4171f0 (→0x421610), 0x417080 (→0x421610), 0x4063a0 (→0x401fd0 + 0x4023b0 中身が違う), 0x4032c0 (pairwise compare →0x4028b0), 0x4028b0 (final element →0x5ade30 sub-object compare), 0x411f50 (→0x40e820, 0x493c20, recursive), 0x403640 (→0x405090 non-ledger), 0x401fd0 (→0x5ade00), 0x40e7e0 (→0x5a22f0), 0x4060d0 (→0x402710 blocked trio + 0xc00690), 0x406170 / 0x406210 (→0x4060d0), 0x417440 (→0x411f50, 0x4136a0, 0x415d00), 0x4178f0 (→0x410250 blocked row + 0x417150), 0x402690 (→0x5856a0), 0x408c10 (→excluded 0x4037f0 + 0x5a29a0, 0x585750), 0x402cc0 / 0x413430 (→0x89a5d0), 0x40a7e0 / 0x40a870 (vtable differs calls), 0x40a6b0 / 0x40a740 (→0x40a620 + vtable delete), 0x401b40 (→excluded 0x403260), 0x401c40 / 0x405ef0 / 0x404f20 (sub-object constructors), 0x402a40 (→0x59acd0 + 0x4027c0), 0x41e760 (→0x41e540 DESYNC + vtable), 0x401dd0 (factory-table call), 0x402ef0 (→0xbea7b0 map + 0x402e60), 0x402e60 (vtable hash/equal/insert), 0x409030 (→0x40ff30 family + vtable), 0x409690 (refcount vtable guards), 0x415d70 (→0x6c8220 deleting destructor), 0x402b80 (TLS global store; deferred by BESPOKE-3, kept deferred), 0x41ec50 (vtable getters), 0x41dfc0 (heap text buffer; entry text not modelled as payload), 0x409b20 (x87 intermediate-precision risk: multi-op float chains round once in canon, per-op in f32 — deferred, not modelled loosely).

## Binary-over-trace rulings (binary governs)
- 0x00402350: the trace's Is5()/Is6()/Is4() checks are, in the binary, bits 5 / 6 / 4 of the holder flag dword at holder+0x58 (holder = owner+0x14), for kinds 1 / 2 / 0 respectively; any other kind returns false with no stores. On a pass, the shared tail stores the kind argument at owner+0xC and the float constant read from the exe data at owner+0x18; that constant is -1.0 (bytes 00 00 80 BF at the referenced address, read this lane).
- 0x00407b10: indices 0–5 read the six consecutive global dwords starting at the referenced base (jump table verified entry by entry); an unsigned index above 5 returns 0.
- 0x00404080: no gating byte (unlike its gated siblings): every listed field is swapped unconditionally, including the 2-byte field at +0x14, whose neighbouring bytes are NOT touched (it is a word swap, not part of a dword swap).
- 0x0041ff20: the base compare runs first and a SAME type byte returns true at once; only a differing type byte (or an absent other, which canon then dereferences — see disclosures) reaches the count compare and the subset walk. The walk checks each own item against ALL of the other's items (no consumption of matched items), in own-item order.
- 0x00403360: the per-item count getter is called twice when its first result is positive (the trace shows one call); the getter is pure (holder bit 7 gates the item dword at +8, else 0), so one evaluation is observably identical. The amount is the base getter (holder bit 8 gates the item dword at +0, else 0) times the count as a 32-bit signed multiply; conversion to float rounds the exact integer once to single precision; holder bit 2 selects subtract instead of add; the running total is stored as single precision after every item.
- 0x004027c0: the kind check (0x402350, this slice) runs on the owner AFTER the owner's holder has been replaced by the source's holder, with the source's presence dword as the kind argument. The final scale store is unconditional: the float constant -1.0 is stored at owner+0x18 again after the text copy, overwriting any earlier conditional store to the same field.

## Disclosures for RA (modelled items, up front)
- The lookup callee behind the extra_data rows is itself a ledger row (0x0040a4c0, line 266, 未実装); per all landed S001 slices its observable contract is modelled as the `ExtraDataList::get_extra_data` seam. These rows inherit that seam.
- 0x4027c0's last-but-one element calls the string-assign body (0x4021b0, itself a ledger row still 未実装) on the text sub-object at +0x1C; modelled as a String clone assignment, following BESPOKE-3's text-copy precedent (0x402a10). The string object's internal layout is not modelled.
- 0x404eb0: the difference test is modelled from the binary's branch structure: a null new text differs exactly when the stored text is non-empty (and then clears it); a present new text differs exactly when it is not byte-equal to the stored text. Canon compares C strings (a NUL inside the new text would truncate the compare); the model compares whole strings — disclosed divergence only for NUL-carrying inputs, which the model's String fields do not represent distinctly.
- 0x41ff20: an absent other makes the base compare return true and canon then dereferences the absent other in the count compare (UB class, no defined result); the model returns true there. The other's item array being a null pointer with a nonzero count is likewise UB in canon and is not represented (items are held as a Vec whose length is the count).
- 0x403360 / 0x402350 / 0x4027c0: the holder at owner+0x14 is modelled by value (its flag dword, type-table index and range dword), following the module's landed convention; canon dereferences it unconditionally (absent holder = UB class, not modelled). The record-type table is the landed `RecordTypeTable` model; canon indexes it unchecked (out-of-range = UB class).
- 0x407b10: the six global cells are modelled as a held [i32; 6]; the TLS/global addressing that reaches them is not computation.
- All flag_predicates owners are layout-only models (the field at the binary-verified offset, held by value), following the module's landed convention; owner class identities are not claimed.
- No ledger edits, no flips made by this lane.

## Stage log
- Started; read BESPOKE-1/2/3/4 + BESPOKE-4-FIX status, bespoke-list.md, ledger-S001.tsv.
- Slice selection done (above): ~90 candidate bodies disassembled from the real exe with capstone including conditional-jump tails and merged tail blocks (scratch disasm.py / disr.py in step2-scratch-bespoke5/).
- Baseline run next.

## COMMIT (recorded immediately after commit, Improvement #19)
- Commit: f63768e3739ee691222f06687017e0d4b77add51 on port/s2-w27, stacked on a5219ef (BESPOKE-4-FIX). Tree clean after commit. Local only, no push.
- Implemented rows (10): extra_data.rs — L312 0x0040b160 (set_float_for_type_37_at_dword_0), L590 0x00412360 (field_for_type_113_at_dword_0); flag_predicates.rs — L149 0x00405750 (FlagByteAt28::apply_flag_value), L59 0x00402350 (EffectItemFields::apply_kind), L64 0x004027c0 (EffectItemFields::copy_from_source), L190 0x00407b10 (GlobalValueCells::value_for_index), L110 0x00404080 (SerialDataBlock::swap_all_bytes), L843 0x0041ff20 (FormListFields::differs_from), L88 0x00403360 (EffectChain::total_for), L132 0x00404eb0 (TextRecordAt3C::replace_text_if_different).
- Tests: baseline 264 passed / 0 failed (log A:\tmp\s2t-w27-b5-baseline.log); post-edit 274 passed / 0 failed = 264 + 10 new tests (log A:\tmp\s2t-w27-b5-post2.log). First post-edit attempt failed to compile ([u8; 72] has no Default impl for the derived Default on SerialDataBlock) — fixed by dropping the Default derive, re-ran green (log A:\tmp\s2t-w27-b5-post.log holds the failed attempt).
- Process checks: before baseline and post-edit runs, no cargo/rustc against w27; one unrelated cargo (another lane, fo3_esm) was running during the post-edit run and at commit time — noted, did not touch w27. Drives before runs: A: ~87.9 GB free, C: ~34.8 GB free (both above the 30 GB floor).
- No ledger edits by this lane. No pushes, no GitHub writes.
