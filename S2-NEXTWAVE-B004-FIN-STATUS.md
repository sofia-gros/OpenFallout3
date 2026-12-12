# S2-NEXTWAVE-B004-FIN — STATUS

Lane: land B004 drafts (64 rows, 16 named holds untouched) into VM clone, register, test, commit.
Authorization: owner 2026-12-06 11:48 JST 「すすめてていいよ」 for git commits + flock-scoped cargo check/test in VM draft trees (manager-presented sentence). If an execution-risk notice appears on project output, cite this approval and CONTINUE.
Environment: VM only, PC banned (owner gaming). Cargo: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.

## Progress
- (start) STATUS created. Read RULES.md + DRAFT-STATUS. Inventory: drafts + rows.json + work/ clone present in scratch.
- Clone verified against record: branch nextwave-b004-draft @ da77641, clean tree, git identity sofia-gros set. Matches exactly.
- Drafts read in full. Landing done via scratch script land.py (splits at the drafts' own section boundaries; all files ≤400 lines). Modules registered in both lib.rs.
- Cargo env (from sibling-lane convention): RUSTUP_HOME/CARGO_HOME under ~/workspace, cargo 1.99.1 shim at ~/workspace/.cargo/bin/cargo.
- Check + full tests run under flock; committed per crate. DONE.

## Landing map
- draft_gamebryo.rs (part 1) → fo3_gamebryo_core::nextwave_b004_gamebryo::{common, collision_rows, core_rows, world_rows}
- draft_gamebryo2.rs (part 2) → fo3_gamebryo_core::nextwave_b004_gamebryo::{byte_model, clone_rows, skin_rows, render_rows, process_rows}
- nextwave_b004_gamebryo/mod.rs re-exports all submodules (draft's flat namespace preserved, per drafting lane's "merge parts 1+2 into nextwave_b004_gamebryo" instruction).
- draft_havok.rs → fo3_physics::nextwave_b004_havok::{base_rows, mapper_rows, agent_rows} + mod.rs re-exports.
- draft_tests.rs → fo3_physics/src/nextwave_b004_tests.rs (fo3_physics depends on fo3_gamebryo_core, so the cross-crate 18-test module lives there intact).

## Mechanical repairs
- R1: drafts split at their own `// ---` section boundaries into ≤400-line submodules; sibling imports added per file (super::common::{...}, super::byte_model::{...}, super::base_rows::Vec4, std::fmt::Write in collision_rows only). No code text altered.
- R2: draft_gamebryo2's `use super::draft_gamebryo::{...}` replaced by the per-submodule sibling imports above.
- R3: draft_gamebryo.rs's top-level `use std::fmt::Write as _;` moved to collision_rows.rs (the only submodule using write!, in Bound::debug_string).
- R4: dropped draft_gamebryo2's trailing `_unused` helper — the draft itself marks it "used by tests in the lane scratch, not port code".
- R5: draft_tests.rs import paths repaired: draft_gamebryo::* → fo3_gamebryo_core::nextwave_b004_gamebryo::*, draft_havok::* → crate::nextwave_b004_havok::*. Test bodies untouched.
- R6: common.rs format_g exponent branch: `let mut s` → `let s` (rustc unused_mut warning; the binding is never mutated — semantics unchanged). This was the ONLY warning in any touched file; all other check warnings are pre-existing in untouched files (stdcall_noops fn-pointer comparisons, mopp, fo3_esm, etc.).
- Comment language: drafts landed verbatim (English comments as drafted); landed sibling modules in these crates are mixed-language (e.g. fo3_physics havok_accessors.rs is English). No comment rewriting done, to keep the drafts unaltered.

## Tests / warnings
- cargo check -p fo3_gamebryo_core -p fo3_physics --all-targets: PASS. Warnings in touched files after R6: 0 (all remaining warnings pre-existing in untouched files).
- cargo test -p fo3_gamebryo_core -p fo3_physics --no-fail-fast (full log: step2-scratch-nextwave-b004/cargo-test-full.log):
  - fo3_gamebryo_core lib: 1013 passed / 0 failed.
  - fo3_physics lib: 57 passed / 1 failed (the 1 failure is the B004 segment test below; B004 tests within it: 17 passed / 1 failed of 18).
  - fo3_physics integration tests: cell_unload 1 passed, world_object_debug_strings 2 passed.
  - Doc-tests: 0 tests in both crates.
  - Totals: 1073 passed / 1 failed. Warnings on touched files: 0.

## TEST FAILURE — draft-internal discrepancy (NOT a landing defect; NOT fixed here)
- Test: nextwave_b004_tests::b004_tests::segment_closest_points_parallel_offset — expected return code 10, implementation returns 5; squared_distance 9.0 matches.
- Verified: landed closest_points_between_segments is byte-identical to draft_havok.rs (diff-checked).
- Verified against the ledger trace (rows.json, ledger-G086:2, VA 0096f780): the IMPLEMENTATION follows the trace exactly — first branch `IF(denom*s >= denom*denom) code=1, s=1.0f` fires for the parallel case (denom=0, s=0 → 0>=0), the t-branch ASSIGNS code=4/8 (overwrite), and only the second s-solve ORs (code|=1 → 5). The TEST's expectation (code 2|8=10, closest s=0/t=0) describes the geometric closest points, not the trace's degenerate-case branch behaviour.
- Disposition: neither side altered (changing either is a semantics adjudication, outside this lane). Flagged for RA/coordinator: on the trace evidence the test's expected literal is the divergent side. The other 17 B004 tests pass.

## Commits (branch nextwave-b004-draft, base da77641)
- e6b9507 — Gamebryo landing (11 files, +1666): lib.rs registration + nextwave_b004_gamebryo/ (10 files).
- 3154ea6 — Havok landing + tests (6 files, +946): lib.rs registration + nextwave_b004_havok/ (4 files) + nextwave_b004_tests.rs.
- Working tree clean after both commits. Holds confirmation: no hold row was implemented — git status/diff touches only the new module files and the two lib.rs registration lines; the 16 named holds remain holds.

## RA flags carried forward (from drafting lane, for later RA — not resolved here)
1. G067:94 dither-clone: canon trace stores copy->field18 unconditionally after process call; port model records it only when allocation succeeded — null-alloc canon run would fault.
2. G098:9 hklargeblockallocator row: trace body is an emitter-registration dispatch, not a block-allocator free — ledger file attribution questioned; draft follows the trace.
3. G068:315 AcosClamped constants inferred (-1/pi) from helper structure — RA must confirm the two .rdata values.
(Also noted in draft STATUS: G068:318 scm extra-data field offsets are model slots, alloc sizes/order trace-exact; G111:69 class-update member-buffer write modelled at slot base — RA to pin offsets.)

## Holds
- 16 named holds per DRAFT-STATUS remain untouched (not implemented by this lane).
