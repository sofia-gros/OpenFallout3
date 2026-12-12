# S2-VV-20 STATUS — verification lane VV-20 (persistent, fresh checking)

- File: src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp
- Ledger: audit/chunks/ledger-G072.tsv — exactly 15 queue rows (関数がない未実装). File also has 3 合格 / 3 中身が違う / 1 現代化層 rows — out of queue, untouched.
- Canon: f3_decomp/src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp (read in full).
- Evidence chain: ledger-G072.tsv rows → census step2-scratch-nextwave-b057/rows.json (ledger-trace copies only, NO draft pointers) → traced to actual draft code: vm-drafts/b057 @ 4cafbd4, crates/fo3_gamebryo_core/src/b057_strip_data.rs (+ tests in b057_tests.rs, wiring lib.rs:333 `pub mod b057_strip_data;`).
- Clone: ~/workspace/openfallout3/vm-drafts/vv-20 (git clone --local from b057, branch nextwave-b057-draft @ 4cafbd4; origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; git identity sofia-gros <sofiagros4@gmail.com>; never push).
- Started: 2026-12-07 16:07 JST. VM only; no PC use.

## Element-v1 comparison (canon trace vs draft code)

Canon object model (from canon source): table pointer at this+0x7c points to 32-byte entries
{+0x00 data ptr, +0x04 u16, +0x06 u16, +0x08 i32, +0x0c i32, +0x10 i32, +0x14 i32, +0x18 i32, +0x1c f32};
each entry's data is an array of 0x84-byte slot records. Fields at this+0x80 (u16), +0x84 (f32), +0x88 (f32), +0x8c (u8).

### (a) matched as drafted — 7 rows
- 00ac53b0 entry_u16: canon RET *(u16*)((u8*)*(ptr@+0x7c) + 4 + idx*32); draft entry_u16 off=4+idx*32 LE u16. Match.
- 00ac53e0 GetEntryFloat: canon RET *(f32*)(table + 0x1c + idx*32); draft entry_f32 same offset/width. Match.
- 00ac5400 GetSlotData: canon RET table[t].data_ptr + slot*0x84; draft slot_data_offset = entries[t].data_offset + slot*0x84. Match (offset = port pointer substitute).
- 00ac5470 GetElementField: canon base=table; pElem=*(ptr)(base+idx*32); RET pElem + sub*0x84 + 0xc; draft element_field_offset same formula. Match.
- 00ac5490 FUN_00c25e90: canon RET (char*)arr[idx].ptr + b*0x84 + 0x48; draft element_field_offset_48 same. Match.
- 00ac54b0 FUN_00c25eb0: canon RET 1.0f/((f32)*(u16*)(table + (idx<<5) + 6) - 1.0f); draft reciprocal_from_entry identical (off=(idx<<5), u16 at +6). Match.
- 00ac5540 PopRecord: canon idx=(u16)arg; IF entry.m04>1: r=(m14+1)%m10 (i32 %, adjust +m10 if r<0), m14=r, m04=(u16)(m04-1), (*&m0c)--, RET &m0c; ELSE last=m50-1, CALL remove seam (FUN_00c24cc0(idx)) BEFORE compare, IF idx!=last swap whole 32B records via tmp. Draft pop_record: same order/ops (v04>1 branch, modulus adjust, v04-=1, v0c wrapping_sub(1), Ring; else seam counter incremented before swap check, entries.swap, Swapped/LastOnly). Canon else-branch has no return statement (value unused/UB) — draft enum outcome is the port representation. Match.

### (b) fixed by me — needs independent re-audit
- 00ac46e0 ctor FUN_00c24c90, 00ac5340 ResetEntry, 00ac5420 GetInnerValue, 00ac5440 FUN_00c25e40,
  00ac5600 CloneStrip, 00ac5b90 SaveBinary (FUN_00c26570), 00ac5c50 GetViewerStrings (FUN_00c26630),
  00c25ee0 RTTI accessor — see Fixes section (filled in as done).

### (c) named holds
- none yet.

## Fixes (all in vv-20 clone, crates/fo3_gamebryo_core/src/b057_strip_data.rs + b057_tests.rs)
1. 00ac46e0 ctor: draft StripData had NO fields for the four canon-zeroed locations (+0x70 i32, +0x74 i32, +0x78 i16, +0x7a i16); new_strip_data() was a bare Default. Added v70/v74/v78/v7a fields and explicit zero assignments in new_strip_data (initializer-order 70,74,78 then body 7a, per canon). Base-class ctor is a separate ledger row in another file (0085a380, nipsysdata_o2_variant.cpp) — out of this file's queue.
2. 00ac5340 ResetEntry: draft read the fill value from a separate `filter_value` field that no loader ever writes — canon reads *(u16*)(this+0x80), the same field the stream loader stores (draft alias f80). reset_entry now reads d.f80 as u32. Assignment order/values already matched (04=0, 06=0, 10=f, 1c=-FLT_MAX [draft -f32::MAX = bit pattern 0xff7fffff = kNegMax], 14=-1, 18=0, 0c=f, 08=f). Test updated to set f80.
   Note: draft StripData carries three aliases for +0x80 (filter_value / max_point_count / f80) from the different canon shells; reset now uses the loader's alias. filter_value field remains in the struct (pub, unused by reset).
3. 00ac5420 GetInnerValue + 00ac5440 FUN_00c25e40: canon reads DIFFERENT f32 fields of the 0x84-byte slot record — GetInnerValue at slot+0x7c, FUN_00c25e40 at slot+0x80. Draft had a single inner_value over &[Vec<f32>] that conflated both. Split into byte-based inner_value (off inner*0x84+0x7c) and inner_value_tail (off inner*0x84+0x80), operating on the entry's data bytes. New test asserts the two offsets read different values.
4. 00ac5600 CloneStrip: draft omitted the FIRST canon element, CALL base CopyMemberData (FUN_00c24f20 trace head). Added base_copy_calls seam counter incremented before the field copies (same seam style as draft pop_record). Also removed the draft's discarded max_point_count computation (canon count n = base +0x08 field; port representation = entries.len(), now documented). Field copy order (1c,04,06,0c,08,10,14,18), alloc = copied v10*0x84, copy len = src v04*0x84 (draft min-guards against short data — canon reads exactly v04*0x84; guard only differs where canon would read out of bounds), dest->table assigned last — all already matched.
5. 00ac5b90 SaveBinary: draft omitted the FIRST canon element, CALL base SaveBinary (FUN_00c25560). Added base_save_calls seam counter incremented before the writes. Write sequence already matched: reload stream ctx per write, sizes 2 (m_80), 4 (m_84), 4 (m_88), 1 (m_8c), accumulating written count. Test updated + seam asserted.
6. 00ac5c50 GetViewerStrings: draft (i) omitted the FIRST canon element, CALL base GetViewerStrings (FUN_00c255b0) — now takes base_strings and prepends them; (ii) formatted +0x84/+0x88 as integer bits, but canon formats them via the FLOAT helper (FUN_00a7d550) — now f32::from_bits formatted as float. Helper sequence otherwise matched canon: RTTI-name helper, then u16 field (uint helper), two float fields, u8 field (char helper), each followed by Add. Residual: the literal format templates (canon data-table strings) are not present in the decompiled source, so the draft's "m84 = {}" template text itself is unverifiable from canon source — helper choice/order/argument types are trace-exact after this fix.
7. 00c25ee0 RTTI accessor: canon RET &g_01202680 (the BSStripPSysData RTTI object). Draft strip_rtti_name() returned only the name string. Replaced with strip_rtti() returning &'static RttiObject = &BS_STRIP_P_SYS_DATA_RTTI (rtti_objects.rs:1171, name "BSStripPSysData", base NiPSysData — already in the base tree).

No decompiler identifiers (FUN_/DAT_/Cls_) in any changed code (grep verified).

## Tests (VM, vv-20 clone, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.vv20-target, deleted afterwards)
- cargo test -p fo3_gamebryo_core b057 → 29 passed, 0 failed (includes 3 new tests: inner-value offsets, clone seam, viewer strings/RTTI; plus updated reset/save tests).
- cargo test -p fo3_gamebryo_core (full crate) → 1042 passed, 0 failed.
- Working tree clean after commit; private target deleted.

## Commit
- e21edfe "VV-20 verification fixes: bsstrippsysdata.cpp strip data traces" (local only, never pushed; parent 4cafbd4 = b057 draft).

## Final classification (15 queue rows)
- (a) matched as drafted, flip-ready: 7 rows — 00ac53b0, 00ac53e0, 00ac5400, 00ac5470, 00ac5490, 00ac54b0, 00ac5540.
- (b) fixed/implemented by VV-20, needs independent re-audit (NOT flip-ready): 8 rows — 00ac46e0, 00ac5340, 00ac5420, 00ac5440, 00ac5600, 00ac5b90, 00ac5c50, 00c25ee0.
- (c) named holds: 0. Residual note on 00ac5c50: literal viewer-string format templates live in canon data tables absent from the decompiled source; helper sequence/order/argument types are trace-exact after the fix, template text unverifiable from canon source.
- File NOT fully flip-ready: the 3 中身が違う rows of this file (00ac52d0 IsEqual, 00ac59c0 Clone, 00ac5a20 LoadBinary) were out of this lane's queue and untouched (load_strip's entry-init uses f32::NEG_INFINITY where canon LoadBinary sets -FLT_MAX — that belongs to row 00ac5a20's verification, flagged here for that lane).

## Commit
(pending)
