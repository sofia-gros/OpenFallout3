# S2-GEN-S001-GE-IMPL — STATUS

Lane: S2-GEN-S001-GE-IMPL (OpenFallout3 STEP 2, generation slice of ledger S001)
Scope: prep cluster G-E (set-or-create, SEH form), 10 rows ONLY.
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD verified **1479609ee4ac03821d96c5d59a191e13c77aca80** (GEN-S001-GD cap), tree clean before start.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — re-verified by this lane.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-s001-ge/ (derive.py, derive2.py, derive3.py, derive.json, listings.txt).

## Candidate list (BEFORE coding) — 10 rows, current ledger verdict + tree grep

All 10 rows: current ledger-S001 field-5 verdict = 関数がない未実装 (verified per row from ledger-S001.tsv). No 合格 / 現代化層 rows in the cluster; none excluded up front.
Tree grep for an existing implementation (PC, crates/fo3_gamebryo_core/src/extra_data.rs at 1479609, full `fn` census read by this lane): the module has field-value accessors, field-address accessors, entry/remove thunks, ctors, and the `get_extra_data` / `get_extra_data_mut` / `remove_extra_data` seams, but **no set-or-create setter exists for any row — absent for every row**.

| ledger line | VA | type imm (exe) | verdict | tree grep |
|---|---|---|---|---|
| 384 | 0x0040c440 | 55 (0x37) | 関数がない未実装 | absent |
| 396 | 0x0040c710 | 3 | 関数がない未実装 | absent |
| 398 | 0x0040c800 | 59 (0x3b) | 関数がない未実装 | absent |
| 401 | 0x0040c910 | 81 (0x51) | 関数がない未実装 | absent |
| 433 | 0x0040d040 | 60 (0x3c) | 関数がない未実装 | absent |
| 443 | 0x0040d3d0 | 11 (0xb) | 関数がない未実装 | absent |
| 449 | 0x0040d6d0 | 68 (0x44) | 関数がない未実装 | absent |
| 451 | 0x0040d7c0 | 116 (0x74) | 関数がない未実装 | absent |
| 453 | 0x0040d8b0 | 103 (0x67) | 関数がない未実装 | absent |
| 455 | 0x0040d9a0 | 99 (0x63) | 関数がない未実装 | absent |

## Own exe derivation (this lane, capstone on the VM exe copy)

**10/10 rows share one exact shape** (SEH prologue/epilogue is a vehicle — the handler only unwinds the frame, no observable computation; the stack-cookie check likewise):
1. Load the dword argument; **test it first**: if the value is **zero**, call the remove-by-type callee with the type already pushed (the G-B seam callee, modelled by `remove_extra_data`) and return. (The prep cluster label says "set-or-create"; the binary shows the zero case is a remove — the ledger traces agree with the binary on this.)
2. If nonzero: call the by-type lookup (the G-A seam callee) with the type. If an entry is found, store the value at entry+0xC (payload dword 0) and return.
3. If not found: allocate the entry size from the game heap, call the per-type no-arg constructor on it, store the value at +0xC, then call the list-add function with the entry and return.

Per-row parameters (all from the exe): value displacement is **+0xC for all 10 rows**; allocation size 0x10 for nine rows, **0x14 for type 55**; constructors (all the G-C1 no-arg shape: type byte, next=0, vtable, payload dword 0 = 0; type 55's constructor additionally zeroes the byte at +0x10):
- type 55 → ctor at 0x0041dd00 (type byte 0x37, alloc 0x14, extra zero byte at +0x10)
- type 3 → ctor at 0x00409420; type 59 → 0x0041dd60; type 81 → 0x0041ddc0; type 60 → 0x0041de40; type 11 → 0x00409550; type 68 → 0x0041e120; type 116 → 0x0041dbb0; type 103 → 0x0041e180; type 99 → 0x0041e1e0.
Nine of the ten constructors are already in the tree as G-C `new_for_type_<T>` functions. Type 55's constructor is **not** in the tree (its extra +0x10 byte store put it outside the G-C1 skeleton); this slice does NOT claim that constructor's own ledger row — the type-55 setter expresses its construction inline (payload dword 0 = 0, payload dword 1 = 0, which covers the zeroed +0x10 byte; the remaining bytes of the second dword are uninitialised heap in the original and carry no defined value).

**List-add contract** (callee disassembled by this lane): a switch on the entry's type selects the link strategy; types outside the switch's 12..43 range — **all 10 types of this slice** — take the tail branch: walk the chain to the last entry and link the new entry after it (or make it the head when the chain is empty), the entry's own next link untouched. Afterwards, if the type's flag-byte index is below the same 0x12 limit, the type's presence-flag bit is set. All 10 types pass that gate. The lock enter/leave around it is the same unmodelled coherence seam as the lookup cache. Port model: `ExtraDataList::add_entry_at_tail` expressing exactly this branch, distinct from the construction helper `add_entry` (head link).

**Allocation-failure path**: when the heap allocation returns null, the original still stores the value through the null pointer and calls list-add with null — an unconditional null dereference (crash). There is no defined-behaviour outcome on that path; in the port, allocation failure aborts the process inside the allocator, the same observable class. No defined path is lost; nothing extra is modelled.

## Stages
- [x] Inputs read; exe MD5 verified; worktree HEAD/clean verified; candidate list + verdicts + tree grep recorded (above, before coding)
- [x] Own exe derivation: 10/10 match the set-or-create/remove shape; list-add tail branch and per-row parameters derived
- [x] Implementation in extra_data.rs (+239 lines, 1 file: `add_entry_at_tail` list-add seam + `set_or_create_value` helper + `construct_entry_for_type_55` + 10 `set_or_remove_value_for_type_<T>` wrappers + SET_OR_CREATE_TABLE and 6 tests)
- [x] Scoped test (PC, private target A:\tmp\s2ge-target, CARGO_BUILD_JOBS=2): `cargo test -p fo3_gamebryo_core extra_data` — **29 passed, 0 failed** (23 slice G-A/G-B/G-C/G-D tests + 6 new G-E tests; 9 filtered out)
- [x] Commit + record (Improvement #19). Pre-commit process check: one cargo.exe running (`cargo test -p fo3_esm`, another lane) — **none against w27**.

## Commit
**d25330d** on branch port/s2-w27 (parent 1479609), local only, tree clean after commit.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+239 lines).

## Implemented rows (10)
Ledger line (VA, type imm): 384 (0x0040c440, 55), 396 (0x0040c710, 3), 398 (0x0040c800, 59), 401 (0x0040c910, 81), 433 (0x0040d040, 60), 443 (0x0040d3d0, 11), 449 (0x0040d6d0, 68), 451 (0x0040d7c0, 116), 453 (0x0040d8b0, 103), 455 (0x0040d9a0, 99). All value displacements +0xC.

## Excluded rows
None. All 10 rows matched the exe-derived set-or-create/remove shape exactly; ledger traces agree with the binary on every row (including the zero-value remove branch the prep label did not name).

## Notes for the re-audit / flip lane
- The zero-value branch calls the remove-by-type callee (G-B seam), modelled by the existing `remove_extra_data` — including its unconditional presence-flag clear below the 0x12 flag-byte limit.
- Created entries are linked at the **tail** of the chain by the list-add callee for all 10 types (they fall outside its 12..43 head-insert switch range); this is modelled by the new `add_entry_at_tail` seam, NOT by the pre-existing head-link construction helper `add_entry`. Re-audit should check the tail walk and the post-link flag set (gate: flag-byte index < 0x12).
- Type 55's constructor (its own ledger row, outside this slice) is not in the tree; the type-55 setter expresses its construction inline via `construct_entry_for_type_55` (payload dword 0 = 0, payload dword 1 = 0 covering the constructor's zeroed byte at +0x10; the dword's remaining bytes are uninitialised in the original). The standalone constructor row remains for its own lane.
- Allocation failure in the original dereferences null unconditionally (crash, no defined outcome); the port's allocator aborts on failure — same observable class, nothing modelled.
- The SEH frame and stack cookie in each body are vehicles only; the handler performs no observable computation.
- No ledger edits, no flips by this lane.
