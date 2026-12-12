# S2-BESPOKE-6-FIX STATUS
Lane: S2-BESPOKE-6-FIX (PC implementation lane; fix the 2 RA-FAIL rows of BESPOKE-6)
Worktree: A:\Project\openfo3-s2-w65 (fresh LOCAL clone of A:\Project\openfo3-s2-w63), branch port/s2-w65, base 353a66461264cf7e3634619f8d4dcc5e6326edd9.
File: crates/fo3_gamebryo_core/src/extra_data.rs only.

## Spec (from S2-RA-BESPOKE-6-STATUS.md, binary governs)
1. L447 set_north_rotation: canon removes ONLY on the x87 equal case (value == ±0.0). NaN is unordered -> jump NOT taken -> canon set-or-creates and STORES NaN. FIX: drop is_nan() term from remove condition; fix test to assert NaN -> entry present with NaN stored, +0.0/-0.0 -> remove.
2. L381 add_run_once_pack: (a) canon PREPENDS each new element (most-recent-first); port Vec push appends. (b) canon stores low byte of second arg PER ELEMENT, rewrites it on duplicate keys; port discards it. FIX: storage becomes (pack, byte) pairs in prepend order with byte-rewrite on duplicate keys; fix test (currently pins wrong append order vec![100, 200]).
   SCOPE GUARD: census every reader/writer of the run-once pack list field before changing storage shape. If another row's proven behaviour depends on append order or FormRef-only shape -> STOP, record collision, implement ONLY L447.

## Stage log
- Status file written (early). RA + impl status files read.
- NOTE: the clone command's tool result was flagged by an execution-risk check. Per the owner's standing pre-authorization (2026-11-26 / 2026-12-04) and this lane's brief, the flag is noted here and work CONTINUES.
- Worktree: A:\Project\openfo3-s2-w65 created via git clone --local from w63; branch port/s2-w65 at 353a66461264cf7e3634619f8d4dcc5e6326edd9 (git log -1 verified); git status clean pre-edit. Telemetry pre-clone: A: 115.24 GB free, C: 32.48 GB free (both above 30 GB floor), free physical memory ~22.5 GB.
- Baseline re-measured on w65 pre-edit: **349 passed / 0 failed** (matches expectation).
- Edits applied via staged script w65-fix.ps1 (6 exact-match replacements, each asserted unique):
  1. `ExtraRunOncePacks.packs`: `Vec<FormRef>` -> `Vec<(FormRef, u8)>` (+ `new` signature, doc line).
  2. `save_size` 0x1B arm: filter now reads the pack component (`f.0 != 0`) — identical counts.
  3. `add_run_once_pack`: stores `byte_value as u8` per element; duplicate key rewrites the byte in place; new pack inserted at head (prepend). `let _ = byte_value;` gone.
  4. `set_north_rotation`: remove condition is now exactly `value == 0.0` (is_nan term dropped).
  5. L381 test: pins [(100, 1)] -> duplicate rewrite [(100, 0)] -> prepend + low-byte truncation [(200, 0xAB), (100, 0)].
  6. L447 test: adds NaN update-on-present (entry kept, NaN stored), NaN create-on-absent, and -0.0 removal.
- git diff verified by eye: exactly the 6 intended regions, 1 file, +34/-18; no other function touched; no decompiler identifiers, no canon addresses in added lines.
- Post-edit run on PC: **349 passed / 0 failed** — exactly the PRE-STATED expectation (assertions changed inside the same two test functions, no tests added/split). Both fixed rows' tests pass by name in the log.
- COMMIT (recorded immediately): **e7f2dc58bafd290d21c0ee2d9032d8d9e3cd1fbd** on branch port/s2-w65 (local only, NO push). Diff stat: 1 file (crates/fo3_gamebryo_core/src/extra_data.rs), +34/-18. Tree clean after commit.
- A:\tmp\s2t-w65 DELETED after the run (Window 50 rule) — verified absent. Final telemetry: A: 115.24 GB free, C: 32.47 GB free (both above the 30 GB floor), free physical memory ~22.1 GB.

## RESULT — lane complete
Both RA-FAIL rows fixed and committed locally as e7f2dc58bafd290d21c0ee2d9032d8d9e3cd1fbd on port/s2-w65 (base 353a664):
- L447 set_north_rotation: removal now happens exactly on value == 0.0 (covers +0.0 and -0.0); NaN set-or-creates and is stored, on both the create and present paths. Test pins all of these from the RA record.
- L381 add_run_once_pack: storage is now (pack, byte) pairs; new packs prepend (most-recent-first); the low byte of the second argument is stored per element and rewritten in place on duplicate keys. Test pins prepend order, per-element bytes, low-byte truncation, and duplicate-key byte rewrite. Scope guard census (above) found no other row depending on the old append order or FormRef-only shape; the one shared reader (save_size count) is order/shape-independent and was adapted mechanically with identical results.
- Baseline 349/0 pre-edit, post-edit 349/0 — both measured on w65 on the PC. No ledger edits. No pushes. Ready for independent RA re-audit of the two rows.

## SCOPE GUARD census — run-once pack list field (`ExtraRunOncePacks.packs`) — CLEAR, proceed with both fixes
Every reader/writer of the field, found by grep over extra_data.rs, the whole fo3_gamebryo_core crate, and the whole workspace crates tree:
- extra_data.rs:654-659 — the struct itself: `pub packs: Vec<FormRef>`, `new(Vec<FormRef>)`. (The storage being changed.)
- extra_data.rs:501-504 — `save_size` arm for this variant: counts elements whose pack != 0 and adds `2 + count + count*4` (2-byte header + 5 bytes per element = 4-byte pack + 1-byte value — corroborates the pair shape). The count depends only on which pack keys are non-zero: order-independent and byte-value-independent. Under the pair shape the filter reads the pack component and yields identical sizes on every input. Mechanical adaptation only; proven behaviour preserved.
- extra_data.rs:2539 — entry-differs arm: `(a, b) => a != b` (whole-struct compare). Text unchanged; the derived PartialEq now also covers the per-element byte, which is canon element state. No test outside this row's own constructs pack values.
- extra_data.rs:3454-3456 — `new_for_type_27` constructs the entry with an empty vec; compiles unchanged under the pair element type.
- extra_data.rs:3635-3639 — getters return the struct by reference; unchanged.
- extra_data.rs:4683-4692 — `add_run_once_pack` itself (the row being fixed).
- extra_data.rs tests 11174 / 11258 — assert only `packs.is_empty()`; compile unchanged. Test 12009-12017 is this row's own test (rewritten).
- Crate-wide and workspace-wide grep for `ExtraRunOncePacks` / `run_once_packs` / `.packs`: NO hits outside extra_data.rs. No save/load writer iterates the list (only save_size counts it); no other wrapper, getter consumer, or row reads element order.
Conclusion: the field is private to this row's semantics (plus the order/shape-independent save_size count above). No collision. Both fixes proceed.

## PRE-STATED post-edit expectation (stated BEFORE the post-edit run)
- Edits change assertions inside the SAME two test functions (no tests added or split): post-edit count expected **349 passed / 0 failed**, same total as baseline.
- L381 test will pin canon: prepend order, per-element low byte (incl. truncation of the second argument to its low byte), duplicate-key byte rewrite in place.
- L447 test will pin canon: NaN creates the entry and stores NaN; NaN updates a present entry to NaN; +0.0 and -0.0 remove.
