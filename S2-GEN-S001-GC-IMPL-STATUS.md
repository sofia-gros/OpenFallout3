# S2-GEN-S001-GC-IMPL — STATUS

Lane: S2-GEN-S001-GC-IMPL (OpenFallout3 STEP 2, generation slice 3 of ledger S001)
Scope: prep clusters G-C1 (ExtraData ctor, no-arg, 22 rows) + G-C2 (ExtraData ctor, 1-arg, 20 rows) = 42 rows of canon file f3blk_00400000 (ledger S001).
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD verified **291d55f**, tree clean before start.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — re-verified by this lane.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-s001-gc/ (derive.py, derive.json, listings.txt).

## Candidate list (BEFORE coding) — 42 rows, current ledger verdict + tree grep

All 42 rows: current ledger-S001 field-5 verdict = 関数がない未実装 (verified per row from ledger-S001.tsv). No 合格 / 現代化層 rows in either cluster.
Tree grep for an existing implementation (PC, crates/fo3_gamebryo_core/src/extra_data.rs at 291d55f, full `fn` census): the only constructor is the generic `BsExtraData::new(data_type, payload_dwords)`; **no per-type constructor exists for any row — absent for every row**. No row is already implemented; none excluded up front.

### G-C1 (no-arg ctor, 22 rows)
| ledger line | VA | verdict | tree grep |
|---|---|---|---|
| 224 | 0x00409390 | 関数がない未実装 | absent |
| 226 | 0x00409420 | 関数がない未実装 | absent |
| 228 | 0x00409490 | 関数がない未実装 | absent |
| 229 | 0x004094b0 | 関数がない未実装 | absent |
| 232 | 0x00409550 | 関数がない未実装 | absent |
| 675 | 0x0041cc80 | 関数がない未実装 | absent |
| 735 | 0x0041db20 | 関数がない未実装 | absent |
| 737 | 0x0041dbb0 | 関数がない未実装 | absent |
| 739 | 0x0041dc20 | 関数がない未実装 | absent |
| 740 | 0x0041dc40 | 関数がない未実装 | absent |
| 745 | 0x0041dd60 | 関数がない未実装 | absent |
| 747 | 0x0041ddc0 | 関数がない未実装 | absent |
| 749 | 0x0041de20 | 関数がない未実装 | absent |
| 750 | 0x0041de40 | 関数がない未実装 | absent |
| 761 | 0x0041e120 | 関数がない未実装 | absent |
| 763 | 0x0041e180 | 関数がない未実装 | absent |
| 765 | 0x0041e1e0 | 関数がない未実装 | absent |
| 767 | 0x0041e240 | 関数がない未実装 | absent |
| 769 | 0x0041e2a0 | 関数がない未実装 | absent |
| 770 | 0x0041e2c0 | 関数がない未実装 | absent |
| 771 | 0x0041e2e0 | 関数がない未実装 | absent |
| 785 | 0x0041e740 | 関数がない未実装 | absent |

### G-C2 (1-arg ctor, 20 rows)
| ledger line | VA | verdict | tree grep |
|---|---|---|---|
| 215 | 0x004091b0 | 関数がない未実装 | absent |
| 216 | 0x004091d0 | 関数がない未実装 | absent |
| 218 | 0x00409240 | 関数がない未実装 | absent |
| 220 | 0x004092b0 | 関数がない未実装 | absent |
| 222 | 0x00409320 | 関数がない未実装 | absent |
| 672 | 0x0041cb70 | 関数がない未実装 | absent |
| 676 | 0x0041cca0 | 関数がない未実装 | absent |
| 685 | 0x0041cf30 | 関数がない未実装 | absent |
| 687 | 0x0041cfb0 | 関数がない未実装 | absent |
| 691 | 0x0041d0a0 | 関数がない未実装 | absent |
| 692 | 0x0041d0c0 | 関数がない未実装 | absent |
| 694 | 0x0041d130 | 関数がない未実装 | absent |
| 696 | 0x0041d1a0 | 関数がない未実装 | absent |
| 698 | 0x0041d210 | 関数がない未実装 | absent |
| 721 | 0x0041d710 | 関数がない未実装 | absent |
| 728 | 0x0041d990 | 関数がない未実装 | absent |
| 731 | 0x0041da20 | 関数がない未実装 | absent |
| 734 | 0x0041db00 | 関数がない未実装 | absent |
| 756 | 0x0041df60 | 関数がない未実装 | absent |
| 773 | 0x0041e310 | 関数がない未実装 | absent |

## Own exe derivation (scratch derive.py → derive.json / listings.txt)

This lane re-derived every row from the exe (capstone, boundaries = next scope VA). **42/42 rows match exactly one of two shapes; no calls in any body** (prep defect D1 confirmed for these clusters: the traces' base-ctor initialiser is the inline store sequence itself — there is no call to follow):

- **G-C1 shape (22/22)**: `mov eax,ecx; xor ecx,ecx; mov byte [eax+4],<type>; mov [eax+8],ecx; mov [eax],<vtable>; mov [eax+0xC],ecx; ret` — __thiscall, no args, returns this. Stores: type byte at +0x4, next=0 at +0x8, vtable at +0x0, payload dword 0 = 0 at +0xC.
- **G-C2 shape (20/20)**: `mov eax,ecx; mov ecx,[esp+4]; mov byte [eax+4],<type>; mov [eax+8],0; mov [eax],<vtable>; mov [eax+0xC],ecx; ret 4` — __thiscall, one dword stack arg, returns this. Only difference from G-C1: payload dword 0 = the argument.

True shape census: exactly 2 shapes (the prep's two clusters are real). All 42 type bytes are distinct, and every row's vtable was RTTI-resolved by this lane (complete-object-locator at vtable−4 → type descriptor name): each vtable belongs to a distinct derived entry kind whose identity the landed model represents by its type byte (the landed `BsExtraData` carries no vtable field; type identity is the type byte, per slices 1–2). Per-row parameters (type byte + derived kind) are in the implementation table below and in scratch derive.json. No row needed exclusion on vtable grounds.

## Stages
- [x] Inputs read; exe MD5 verified; candidate list + verdicts + tree grep recorded (above, before coding)
- [x] Own exe derivation: 42/42 match the two shapes; D1 phantom base-ctor call absent from all 42 bodies; vtables RTTI-resolved per row
- [x] Implementation in extra_data.rs (generated from derive.json by scratch generate.py; +319 lines, 1 file): 42 per-type constructors `BsExtraData::new_for_type_<T>` (22 no-arg → payload dword 0 = 0; 20 one-arg → payload dword 0 = argument), each returning the constructed entry (the binary's this return). Type identity follows the landed model (type byte; the module carries no vtable field).
- [x] Scoped test (PC, private target A:\tmp\s2gc-target, CARGO_BUILD_JOBS=2; telemetry first: RAM free 61.3%, A: 104.6 GB free, C: 30.9 GB free): `cargo test -p fo3_gamebryo_core extra_data` — **18 passed, 0 failed** (14 slice-1+2 tests + 4 new ctor tests; 9 filtered out; full-crate total 27 vs baseline 23 at 291d55f).
- [x] Commit + record (Improvement #19). Pre-commit process check: running cargo/rustc processes belonged to other lanes (fo3_esm test; a w33-target fo3_gamebryo_core build) — **none against w27**.

## Commit
**7319068** on branch port/s2-w27 (parent 291d55f), local only, tree clean after commit.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+319 lines): 42 constructors + NOARG_CTOR_TABLE (22) / ARG_CTOR_TABLE (20) + 4 tests.

## Implemented rows (42)
G-C1 no-arg ctors (22) — ledger line (VA, type byte): 224 (0x00409390, 140), 226 (0x00409420, 3), 228 (0x00409490, 9), 229 (0x004094b0, 5), 232 (0x00409550, 11), 675 (0x0041cc80, 73), 735 (0x0041db20, 20), 737 (0x0041dbb0, 116), 739 (0x0041dc20, 18), 740 (0x0041dc40, 130), 745 (0x0041dd60, 59), 747 (0x0041ddc0, 81), 749 (0x0041de20, 137), 750 (0x0041de40, 60), 761 (0x0041e120, 68), 763 (0x0041e180, 103), 765 (0x0041e1e0, 99), 767 (0x0041e240, 98), 769 (0x0041e2a0, 57), 770 (0x0041e2c0, 66), 771 (0x0041e2e0, 61), 785 (0x0041e740, 85).
G-C2 one-arg ctors (20) — ledger line (VA, type byte): 215 (0x004091b0, 4), 216 (0x004091d0, 7), 218 (0x00409240, 129), 220 (0x004092b0, 8), 222 (0x00409320, 89), 672 (0x0041cb70, 16), 676 (0x0041cca0, 41), 685 (0x0041cf30, 43), 687 (0x0041cfb0, 44), 691 (0x0041d0a0, 21), 692 (0x0041d0c0, 32), 694 (0x0041d130, 33), 696 (0x0041d1a0, 34), 698 (0x0041d210, 35), 721 (0x0041d710, 77), 728 (0x0041d990, 28), 731 (0x0041da20, 26), 734 (0x0041db00, 12), 756 (0x0041df60, 63), 773 (0x0041e310, 70).

## Excluded rows
None. All 42 rows matched one of the two exe-derived shapes exactly; every vtable RTTI-resolved to a distinct derived entry kind representable by its (unique) type byte in the landed model, so no row hit the vtable-exclusion rule.

## Notes for the re-audit / flip lane
- Per-row vtable VAs and RTTI kind names are in scratch derive.json / listings.txt (canon data for the audit; deliberately not in port code, per the no-canon-VA rule — the port represents each kind by its type byte, as slices 1–2 did).
- D1 confirmed on all 42: no body contains any call; the base initialisation is the inline store sequence (vtable, type byte, next=0, payload).
- G-C2's argument is a raw dword stored verbatim at payload +0xC (pointer-valued for most kinds, scalar for e.g. rank) — modelled as u32, matching the landed payload model.
- No ledger edits, no flips by this lane.
