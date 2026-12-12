# S2-REATK-B1-15C-FIN STATUS

Lane: B1-15C-FIN (integration of B1-15c, f3blk_005a0000_o2.cpp category B, body_lines >500 band, 12 VA)
Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-5a0000c/
Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-5a0000c (branch reatk-b1-5a0000c)

## Pre-checks (measured)
- Clone: git status clean (porcelain empty), HEAD da77641 "VM draft base: snapshot tree of INI2 commit 8cd9ea5c...", branch reatk-b1-5a0000c, git identity sofia-gros / sofiagros4@gmail.com configured. Matches brief.
- Drafted: 12 VA (005a5140, 005a52a0, 005a53d0, 005a57a0, 005ac410, 005a8c70, 005bbe20, 005b97f0, 005b0ef0, 005b2560, 005b6500, 005a09d0), modules sel_a/sel_b/load_a/load_b/validate/decal_a/decal_b/decal_c + tests_a/tests_b/tests_c.
- Destination crates in PLACEMENT all exist in clone: fo3_gamebryo_core, fo3_esm, fo3_navigation, fo3_render verified present.
- Draft-side reported result: 32 passed / 0 failed (to be re-measured in clone for this lane's modules).

## Independent cross-reference verification (grep, FIN-measured, NOT taken from PLACEMENT)
PLACEMENT claimed only 2 cross-module references:
  sel_b uses crate::sel_a::Point ; decal_b uses crate::decal_a::{decode_part_id, P3}
FIN grep over all scratch src/*.rs found 10 crate:: lines:
  sel_b.rs:2  use crate::sel_a::Point;
  decal_b.rs:3 use crate::decal_a::{decode_part_id, P3};
  tests_a.rs:1-2 use crate::sel_a::*; use crate::sel_b::*;
  tests_b.rs:1-3 use crate::load_a::*; use crate::load_b::*; use crate::validate::*;
  tests_c.rs:1-3 use crate::decal_a::*; use crate::decal_b::*; use crate::decal_c::*;
=> PLACEMENT cross-reference note is UNDERSTATED (missed all 8 test-file references).

## Placement decision (consolidation, disclosed)
Splitting per PLACEMENT is incompatible with byte-identical placement:
 1. tests_b references load_a (PLACEMENT: fo3_esm) AND load_b+validate (PLACEMENT: fo3_navigation) via crate:: in one file — it cannot live as a crate-internal test module in either crate unchanged.
 2. decal_c.rs is a single file containing BOTH 005b6500 (PLACEMENT: fo3_render) and 005a09d0 (PLACEMENT: fo3_gamebryo_core) — splitting it would break byte identity.
 3. No module uses any external crate (grep: no glam/wgpu/fo3_* deps; all self-contained seam models).
Decision: place ALL 11 files byte-identical into ONE crate: fo3_gamebryo_core
 (home of sel_a/sel_b and of decal_c's 005a09d0 per PLACEMENT; central core crate).
 All crate:: references then resolve unchanged — NO path rewrites needed, so no adjustment commit is expected (any change will be disclosed separately if it arises).
 Tests are crate-internal test modules (#[cfg(test)] mod tests_* in lib.rs) whose use lines are crate:: — per B1-13-FIN E0433 lesson they are KEPT as crate:: (self-crate name reference would be E0433).
 Deferred to verification phase (hand-off): functional crate re-allocation of load_a->fo3_esm, load_b/validate->fo3_navigation, decal_a/decal_b/decal_c(005b6500 part)->fo3_render, and seam wiring.

## Hand-off note (record only, NOT resolved in this FIN)
- 005ac410 follow-type comparison uses PT_FOLLOW placeholder constant; cross-check against host enum is a verification-phase item. Placed as seam, unchanged.

## Forbidden identifiers
- Pre-placement grep over scratch src: FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = 0 hits.
- Post-placement grep: pending.

## Stages
- [x] Placement + byte-identity verification: all 11 files cmp OK vs scratch, sha256 match scratch hashes. Post-placement forbidden-identifier grep = 0 hits. lib.rs registered: pub mod sel_a/sel_b/load_a/load_b/validate/decal_a/decal_b/decal_c + #[cfg(test)] mod tests_a/tests_b/tests_c.
- [x] Placement commit: 66368ce (12 files, 1302 insertions)
- [x] Adjustment commit: NONE — consolidation made all crate:: references resolve unchanged; no path rewrites required. Crate-internal test modules kept crate:: per E0433 lesson.
- [x] Test (flock, per-crate cargo check/test): see below, attempt 1 all green.
- [x] Final commit / report: no uncommitted changes after placement commit (temporary Cargo.lock copy and private target dir removed, git status clean). No separate final commit needed.

## Test log
- Cargo.lock absent in fresh clone; temporarily copied sibling B009 Cargo.lock, removed after test. Private CARGO_TARGET_DIR=.target-fin under clone, removed after test.
- Attempt 1 (only attempt): flock requested 2026-12-06 17:51:47 UTC, acquired 2026-12-06 17:51:47 UTC (no wait). PATH export inside flock command string, CARGO_BUILD_JOBS=2.
  - cargo check --offline --tests -p fo3_gamebryo_core: CHECK_EXIT=0 (pre-existing warnings in fo3_esm/base modules only).
  - cargo test --offline -p fo3_gamebryo_core: TEST_EXIT=0. Log lines: "1045 passed; 0 failed" (lib) + doc-tests 0 passed/0 failed.
  - This lane's breakdown from log output lines: tests_a 9 ok, tests_b 12 ok, tests_c 11 ok = 32 passed / 0 failed — matches draft-side 32/0.
  - hk_string_ptr: not present / no failure observed.
  - Log file: ~/workspace/openfallout3/S2-REATK-B1-15C-FIN-test.log
- Commits: placement 66368ce; adjustment NONE (no rewrites needed). Push: not done (per brief).
