# S2-RA-GEN-S001-SL2 — STATUS / DELIVERABLE (independent element-level re-audit)

Lane: S2-RA-GEN-S001-SL2 (RA, VM, read-only). Target: GEN-S001-SL2-IMPL @ 911ef3156f8d3f83cc241c4a5784f66b3a61e22b on port/s2-w27 (stacked on f2f96d5), one file crates/fo3_gamebryo_core/src/extra_data.rs, +610 (diff stat re-verified on PC: 1 file, 610 insertions, 0 deletions).
Exe verified: playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓.
Port blob identity verified: fetched extra_data.rs at 911ef31 via PC git show + scp; LF-normalised git blob SHA-1 = e6e6b5b41af7f99a963e92830c0731b1234b7f1b = `git rev-parse 911ef31:crates/fo3_gamebryo_core/src/extra_data.rs` on the PC ✓ (file arrived LF-only, 4229 lines).
Ledger: all 22 VAs confirmed 関数がない未実装 in audit/chunks/ledger-S001.tsv (own VA lookup) ✓.
Scratch: step2-scratch-ra-gen-s001-sl2/ (disasm.py, disasm.txt — own capstone listings of all 22 bodies + lookup 0x40a4c0 + add 0x40a320 + remove-by-type 0x40a3f0 + entry-remove 0x40ecb0 + ctors 41d410/41e400/41df60/41d580/41d030/421810/41fc20 + alloc 0x86b930; add-dispatch tables decoded from raw bytes).

## Method
Script-assisted: capstone re-disassembly of every body/callee/ctor from the real exe; mechanical element extraction per row (branch order, type immediate, store width, payload displacement, ctor identity, alloc size, link position from the add body's raw dispatch tables); port methods read element-by-element against those extractions. Judgement concentrated on the seams and the three disclosed items.

## Binary facts re-derived by this lane (not taken from the impl record)
- Add body 0x40a320 dispatch decoded from raw tables (jump table @0x40a3c0 = {0x40a351 head, 0x40a3a4 tail}; byte table @0x40a3c8, index = type−12): **head-insert set = {12, 13, 14, 21, 43} exactly**; types <12 or >43 fall through (ja) to the tail path. Confirms R46 type-13 create = HEAD, R17 type-14 create = HEAD, every other SL-2 create (25/29/38/47/55/58/63/78/92/93/95/111/114/118/119/123/139) = TAIL.
- R51 zero test (both rows, identical sequence): `fldz; fcomp [arg]; fnstsw ax; test ah,0x44; jp store-path` — parity analysis: value==0.0 (incl. −0.0, C3=1, test result 0x40, odd parity → jp not taken) → remove branch; arg≠0 (test result 0 or 0x01-bit only → even parity → jp taken) → store path; NaN (C0=C2=C3=1, test result 0x44, even parity → jp taken) → store path. **Remove is taken exactly when value == 0.0**; Rust `value == 0.0` reproduces it exactly (NaN≠0, −0.0==0). Branch order is **value-tested-first**: the zero branch calls remove-by-type 0x40a3f0 directly with NO preceding lookup; the non-zero branch then looks up.
- R50 bodies: lookup 0x40a4c0 gate, present → call **0x40a3f0** (remove-by-type), absent → nothing (flag untouched). Port gates `remove_extra_data` on `get_extra_data` — same observable contract.
- R2 bodies (all 5, no SEH): lookup → present → entry-remove 0x40ecb0(entry, 1) → arg==0 test → done / alloc 0x10 + inline stores (type byte, next=0, payload dword = arg at raw+0xc) → add. Remove happens BEFORE the arg test in canon; port order identical.
- Ctors re-read: 41d410 t38 byte@+0xc; 41e400 t78 byte@+0xc; 41df60 t63 dword@+0xc; 41d580 t13 dword@+0xc + zero dword@+0x10 (alloc 0x14); 41d030 t14 byte 1@+0xc + zero dword@+0x10 (alloc 0x14); 421810 t95 (alloc 0x30): word 0@+0xc, dword −1@+0x10, 0@+0x14, −1@+0x18, byte 0@+0x1c, **vtable 0xdb72a0@+0x20**, 0@+0x24/+0x28/+0x2c; 41fc20 t139 (alloc 0x28): 0@+0xc, globals [0x108ec68/6c/70]→+0x10/+0x14/+0x18, 0@+0x1c/+0x20/+0x24. All match the landed/port ctor models store-for-store (payload dwords: t95 port [0, MAX, 0, MAX, 0, 0, 0, 0, 0] — dword 5 is disclosed item 1; t139 port [0;7] — dwords 1–3 are disclosed item 2).

## Per-row verdicts (22)

| Ledger | VA | Grp | Elements proven (binary → port) | Verdict |
|---|---|---|---|---|
| L318 | 0x40b510 | R18 | lookup t13 first; present → dword store raw+0x10; absent → nothing. Port set_field_dword(13, 0x10) via gated get_extra_data_mut | **PASS** |
| L361 | 0x40bd90 | R18 | t25, dword @+0x14. Port (25, 0x14) | **PASS** |
| L362 | 0x40bdb0 | R18 | t25, dword @+0x10. Port (25, 0x10) | **PASS** |
| L367 | 0x40be50 | R19 | t25, byte (arg low byte) @+0x18 only. Port set_field_byte(25, 0x18), set_payload_byte preserves sibling bytes | **PASS** |
| L377 | 0x40c280 | R19 | t47, byte @+0x10. Port (47, 0x10) | **PASS** |
| L389 | 0x40c590 | R19 | t55, byte @+0x10. Port (55, 0x10) | **PASS** |
| L394 | 0x40c6d0 | R50 | t58: lookup gate → 0x40a3f0. Port gated remove_extra_data (see seam judgement) | **PASS** |
| L466 | 0x40dd90 | R50 | t29: same. Port (29) | **PASS** |
| L313 | 0x40b200 | R45 | t38: present → byte @+0xc; absent → alloc 0x10 + ctor 41d410 + add TAIL. Port set_or_create_byte(38, new_for_type_38=[v], add_entry_at_tail). Item 3 non-blocking | **PASS** |
| L436 | 0x40d220 | R45 | t78: same with ctor 41e400. Port (78, new_for_type_78) | **PASS** |
| L315 | 0x40b3d0 | R46 | t63: present → dword @+0xc; absent → alloc 0x10 + ctor 41df60 + TAIL. Port set_or_create_dword(63, new_for_type_63, at_head=false). Item 3 non-blocking | **PASS** |
| L317 | 0x40b480 | R46 | t13: present → dword @+0xc; absent → alloc 0x14 + ctor 41d580 (payload [arg, 0]) + **HEAD** (dispatch byte idx 1 = 0 → 0x40a351, re-decoded). Port (13, new_for_type_13=[value,0], at_head=true → add_entry) | **PASS** |
| L458 | 0x40db80 | R51 | t92: value-first zero test (proof above) → 0x40a3f0 ungated; present → float @+0xc; absent → alloc 0x10 + inline stores + TAIL. Port set_or_create_float_with_zero_remove(92): `value == 0.0` → remove_extra_data, else store bits / BsExtraData::new + tail. Item 3 non-blocking | **PASS** |
| L460 | 0x40dc20 | R51 | t93: identical, vt/type differ only. Port (93) | **PASS** |
| L573 | 0x411ca0 | R2 | t111: lookup → 0x40ecb0 remove → arg==0 done / create payload=arg + TAIL. Port replace_pointer(111). Item 3 non-blocking (see below) | **PASS** |
| L574 | 0x411d10 | R2 | t118: same. Port (118) | **PASS** |
| L576 | 0x411e00 | R2 | t119: same. Port (119) | **PASS** |
| L577 | 0x411e70 | R2 | t123: same. Port (123) | **PASS** |
| L586 | 0x4121e0 | R2 | t114: same. Port (114) | **PASS** |
| L310 | 0x40b050 | R17 | t14: present → return it; absent → alloc 0x14 + ctor 41d030 + **HEAD** + return new. Port get_or_create(14, new_for_type_14=[1,0], at_head=true). Item 3 non-blocking | **PASS** |
| L495 | 0x40e500 | R17 | t95: absent → alloc 0x30 + ctor 421810 + TAIL + return new; ctor stores match port except payload dword 5 (item 1, non-blocking) and the canon-unstored high half of dword 0 / bytes 1–3 of dword 4 (no defined value in canon; port 0 — not a divergence). Port get_or_create(95, new_for_type_95, tail) | **PASS** |
| L509 | 0x40e760 | R17 | t139: absent → alloc 0x28 + ctor 41fc20 + TAIL + return new; ctor stores match port except payload dwords 1–3 (item 2, non-blocking). Port get_or_create(139, new_for_type_139=[0;7], tail) | **PASS** |

**Total: 22 PASS / 0 FAIL.**

## The three disclosed items — explicit judgements

1. **Type 95 embedded vtable dword modelled 0 — NON-BLOCKING (affects L495 only).** The dword at raw+0x20 (payload dword 5) is the embedded sub-object's vtable pointer (0xdb72a0). No element of L495's trace (lookup → alloc → ctor stores → add → return entry) reads it as a payload value; it is dispatch substrate for the sub-object, the same class as the entry's own vtable dword at raw+0, which the BsExtraData model likewise never represents. This follows the PARTICLE scalar-deleting-destructor adjudication pattern: vtable/destructor substrate sits inside the modernisation carve-out. Port comment discloses it at the ctor. Does not block L495.
2. **Type 139 global-triple dwords modelled 0 — NON-BLOCKING (affects L509 only).** Proven from the binary's section table: 0x108ec68–0x108ec74 lies in .data (VA 0xf46000, raw size 0x126800, virtual size 0x23579c) at section offset 0x148c68 — beyond the raw data, i.e. in the zero-filled region; its load-time value is 0. No element of L509's trace writes those dwords; the ctor's copy is their only read in the row, and the value it copies in the defined initial state is 0, which is what the port models. (Any later mutation would have to come from functions outside this row's element set.) Does not block L509.
3. **Alloc-failure add-null tails not modelled — NON-BLOCKING (affects L313, L436, L315, L317, L458, L460, L573, L574, L576, L577, L586, L310, L495, L509 — 14 rows).** Per-row reasoning: in R2 (all 5 rows) the failure path executes `mov [eax+0xc], edi` with eax=0 — a store through a null pointer — before the add call is even reached. In R45/R46/R51/R17 the failure path passes null to the add body 0x40a320, whose second element dereferences the entry (`movzx eax, byte ptr [edi+4]`) — a load through null. Every variant faults immediately; there is no defined result and no observable post-state. Under the owner ruling of 2026-12-05 07:17, canon behaviour with no defined result is outside the match universe. The port's allocation is infallible, so the branch is unreachable there. Does not block any of the 14 rows.

## Seam judgements
- `remove_extra_data` vs 0x40a3f0: **match** — chain walk with no flag gate, first type match unlinked and destroyed, flag bit cleared when flag-byte index < 0x12 whether or not a match was found. This is exactly what R51's ungated zero path and R50's gated wrapper both require.
- `remove_found_entry` vs 0x40ecb0 (R2): **match** — caller passes only a lookup-found entry; predecessor relink, destroy (arg 1), flag clear < 0x12. Port re-walks by type and removes the same first chain match the lookup returned.
- `get_extra_data`/`get_extra_data_mut` vs 0x40a4c0: **match** on the observable contract (flag gate with 0x12 byte limit, first chain match). The canon body's TLS result-cache fast path (0x40a1a0/0x40a1f0) is consistency substrate, not modelled — landed convention, no element of any SL-2 row distinguishes it in a consistent list state.
- `add_entry` (head) / `add_entry_at_tail` vs 0x40a320: **match** for every SL-2 type, per the raw dispatch tables decoded above; head path preserves the entry's ctor-set next when the list is empty, as canon does. (Head path's flag set in the port is bounded by the flags array length 21 rather than 0x12; for all SL-2 types the flag-byte index is ≤17 < 0x12, so no observable difference in this slice.)
- Landed ctors reused by R45/R46/R17 (new_for_type_38/78/63/13/14): re-verified store-for-store against 41d410/41e400/41df60/41d580/41d030 above — **match**, including t13's second zero dword and t14's byte-1 + zero dword.
- New seam `set_payload_byte`: byte-granular store preserving sibling bytes — matches canon byte stores (R19, R45 present path).
- Naming grep over the fetched file: **clean** — no FUN_/DAT_/Cls_/GlobalObjectO2 identifiers and no canon addresses in the new code, tests, or comments (only 0x42-style test constants).

## Test assessment (10 new tests; impl-reported run 100 passed / 0 failed at 911ef31, baseline 90)
Discriminating (would fail on a wrong implementation):
- `dword_setters_store_only_when_present` — present: only the target dword changes; absent: no entry created. Covers all 3 R18 rows via table whose (type, offset) pairs I verified against the binary.
- `byte_setters_store_one_byte_only_when_present` — exactly one byte changes, siblings preserved; absent no-op. All 3 R19 rows.
- `remove_by_type_if_present_removes_only_when_found` — present/absent **and the flag-gated case** (entry in chain with flag clear → NOT removed): genuinely discriminates the gated R50 seam from an unconditional remove-by-type.
- `set_or_create_byte_stores_or_creates_at_tail` — tail position, present byte-only store (t78 multi-byte payload), create payload.
- `set_or_create_dword_stores_or_creates_with_type_link_position` — t63 tail vs t13 head, t13's 2-dword ctor payload, present store, and **value 0 does NOT remove** (discriminates R46 from the zero-remove family).
- `float_set_or_create_removes_on_zero_and_creates_otherwise` — the strongest test: zero removes, **−0.0 removes**, absent+zero creates nothing, **NaN takes the store/create path with NaN bits stored**, tail creation, in-place store. Covers both R51 rows.
- `replace_pointer_removes_old_and_creates_new_at_tail` — all 5 R2 rows × present+nonzero (old gone, new at tail, payload=arg), present+0 (remove only), absent+nonzero, absent+0.
- `get_or_create_returns_existing_or_creates_with_ctor_payload` — t14 head + payload [1,0], second call returns the same entry (mutation persists, no duplicate), t95 tail + full ctor payload, t139 tail + 7 zeros, existing entry not overwritten.
Weak (named explicitly):
- `setter_tables_cover_every_row` and `replace_pointer_table_covers_every_row` — **bookkeeping only**: they assert table lengths (3/3/5) and pairwise distinctness of (type, offset) pairs. They do not themselves verify any value against canon; their worth is only that the behavioural tests iterate the same tables. Not vacuous, but they carry no trace-discrimination on their own.
- Within `get_or_create_returns_existing_or_creates_with_ctor_payload`, the t95/t139 payload assertions assert the **disclosed modelled values** (0 for the vtable dword / global triple) — necessarily self-consistent with respect to disclosed items 1–2; they cannot discriminate those two elements. That is inherent to the disclosure, not a test defect, and items 1–2 are judged above on binary evidence.

## Stage log
- [17:16] Stage 0: status created (scope + method), impl record + plan read, ledger 22/22 未実装 confirmed by VA.
- [17:2x] Stage 1: exe MD5 verified; all 22 bodies + 4 callees + 7 ctors + alloc disassembled (own capstone); add dispatch decoded from raw tables; R51 x87 sequence parity-analysed; ctor139 globals proven zero-fill via section arithmetic.
- [17:3x] Stage 2: port file fetched from PC, blob SHA-1 verified identical; all new methods + reused seams + landed ctors compared element-by-element; naming grep clean; 10 tests assessed.
- DELIVERABLE COMPLETE: **22 PASS / 0 FAIL**; three disclosed items all judged non-blocking with reasons; two weak bookkeeping tests named. No code changes, no flips.
