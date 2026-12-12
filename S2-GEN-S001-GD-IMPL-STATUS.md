# S2-GEN-S001-GD-IMPL — STATUS

Lane: S2-GEN-S001-GD-IMPL (OpenFallout3 STEP 2, generation slice of ledger S001)
Scope: prep cluster G-D (GetByType→field-address), 10 rows ONLY.
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD verified **7319068** (GEN-S001-GC cap), tree clean before start.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — re-verified by this lane.

## Candidate list (BEFORE coding) — 10 rows, current ledger verdict + tree grep

All 10 rows: current ledger-S001 field-5 verdict = 関数がない未実装 (verified per row from ledger-S001.tsv). No 合格 / 現代化層 rows in the cluster; none excluded up front.
Tree grep for an existing implementation (PC, crates/fo3_gamebryo_core/src/extra_data.rs at 7319068, full `fn` census read by this lane): the module has field-value accessors (`field_for_type_*`), entry thunks (`entry_for_type_*`), remove thunks and ctors, but **no field-address accessor exists for any row — absent for every row**. Note type 102's value accessor does not exist either (G-A covered types 65/66, not 101/102); type 133 has only a ctor (`new_for_type_85` is type 85 decimal = 0x55, a different type from 0x85=133).

| ledger line | VA | type imm (exe) | field disp (exe) | verdict | tree grep |
|---|---|---|---|---|---|
| 277 | 0x0040aa10 | 104 (0x68) | 0xc | 関数がない未実装 | absent |
| 390 | 0x0040c5b0 | 56 (0x38) | 0xc | 関数がない未実装 | absent |
| 402 | 0x0040c9e0 | 82 (0x52) | 0xc | 関数がない未実装 | absent |
| 405 | 0x0040caa0 | 83 (0x53) | 0xc | 関数がない未実装 | absent |
| 410 | 0x0040cbe0 | 84 (0x54) | 0xc | 関数がない未実装 | absent |
| 413 | 0x0040cc40 | 87 (0x57) | 0xc | 関数がない未実装 | absent |
| 415 | 0x0040cd00 | 101 (0x65) | 0xc | 関数がない未実装 | absent |
| 416 | 0x0040cd20 | 102 (0x66) | 0xc | 関数がない未実装 | absent |
| 417 | 0x0040cd40 | 132 (0x84) | 0xc | 関数がない未実装 | absent |
| 418 | 0x0040cd60 | 133 (0x85) | 0xc | 関数がない未実装 | absent |

## Own exe derivation (this lane, capstone on the VM exe copy)

**10/10 rows match the G-D skeleton exactly**: `push <type>; call <by-type lookup>; test eax,eax; je → xor eax,eax; ret; add eax,0xc; ret` (fall-through order in bytes: push/call/test/je/add/ret, then xor/ret at the je target). Every call target is the by-type lookup (the G-A seam callee). Every field displacement is 0xc (payload dword 0). Types 132/133 encode the push as imm32, the other eight as imm8 — same computation. Ledger traces agree with the binary on all 10 rows (type args and +0xc offsets); no trace/binary disagreement, no D1-style defect in this cluster.

Model decision: the binary returns a raw pointer (entry+0xC) or null. In the landed Rust model the faithful vehicle is `Option<&mut u32>` — a mutable reference to the entry's payload dword 0 — via a new seam helper `ExtraDataList::get_extra_data_mut` that mirrors the lookup's observable contract exactly (flag-byte limit, presence-flag gate, first-match walk), plus `BsExtraData::payload_dword_mut`. Per-row wrappers: `field_ref_for_type_<T>_at_dword_0(&mut self) -> Option<&mut u32>`.

## Stages
- [x] Inputs read; exe MD5 verified; worktree HEAD/clean verified; candidate list + verdicts + tree grep recorded (above, before coding)
- [x] Own exe derivation: 10/10 match the G-D shape; parameters above
- [x] Implementation in extra_data.rs (+195 lines, 1 file: `get_extra_data_mut` seam + `payload_dword_mut` + `field_ref_or_none` helper + 10 `field_ref_for_type_<T>_at_dword_0` wrappers + FIELD_REF_TABLE and 5 tests)
- [x] Scoped test (PC, private target A:\tmp\s2gd-target, CARGO_BUILD_JOBS=2): `cargo test -p fo3_gamebryo_core extra_data` — **23 passed, 0 failed** (18 slice G-A/G-B/G-C tests + 5 new G-D tests; 9 filtered out). Only warning is the pre-existing one in reserved_noops.rs.
- [x] Commit + record (Improvement #19). Pre-commit process check: no cargo.exe / rustc.exe process running at all on the PC, so none against w27.

## Commit
**1479609** on branch port/s2-w27 (parent 7319068), local only, tree clean after commit.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+195 lines): the `get_extra_data_mut` seam primitive (mutable form of the lookup's observable contract), `BsExtraData::payload_dword_mut`, the `field_ref_or_none` helper, 10 `field_ref_for_type_<T>_at_dword_0` wrappers, and FIELD_REF_TABLE (10) + 5 tests.

## Implemented rows (10)
Ledger line (VA, type imm): 277 (0x0040aa10, 104), 390 (0x0040c5b0, 56), 402 (0x0040c9e0, 82), 405 (0x0040caa0, 83), 410 (0x0040cbe0, 84), 413 (0x0040cc40, 87), 415 (0x0040cd00, 101), 416 (0x0040cd20, 102), 417 (0x0040cd40, 132), 418 (0x0040cd60, 133). All field displacements 0xc.

## Excluded rows
None. All 10 rows matched the G-D skeleton exactly under this lane's own exe derivation; ledger traces agree with the binary on every row.

## Notes for the re-audit / flip lane
- The binary returns a raw pointer (found entry + 0xC) or null; the port models this as `Option<&mut u32>` to payload dword 0 — address identity and write-through behaviour are preserved, the null case is `None`. Re-audit should check the gate order in `get_extra_data_mut` against the lookup (flag-byte limit 0x12 → presence bit → first-match walk), identical to the RA-proven `get_extra_data`.
- Trace calling conventions vary (thiscall / cdecl / stdcall renderings) but all 10 bodies are byte-identical in shape with the list in ecx for the lookup call; the port models all 10 uniformly as `ExtraDataList` methods, as slices G-A/G-B did.
- No ledger edits, no flips by this lane.
