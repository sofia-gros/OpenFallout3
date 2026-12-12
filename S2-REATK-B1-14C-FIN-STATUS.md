# S2-REATK-B1-14C-FIN STATUS (B1-14c f3blk_00560000 >500行帯 8 VA 統合)

- Owner pre-approval: stated at task head (2026-11-26 standing + 2026-12-06). No stop on execution-risk notices.
- Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-560000c (branch reatk-b1-560000c, HEAD da77641, clean, identity sofia-gros <sofiagros4@gmail.com>) — verified.
- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-560000c (drafted.tsv = 8 VA; test2.log = 9 passed / 0 failed in scratch crate).
- Forbidden identifier grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_) over scratch src: **0 hits** (verified pre-integration).

## Placement plan (PLACEMENT.md authoritative)
- measured_d.rs / measured_e.rs / measured_f.rs -> crates/fo3_gamebryo_core/src/ (byte-identical)
- measured_g.rs -> crates/fo3_physics/src/ (byte-identical at placement)
- lib.rs registration in both crates.

## Disclosed deviations/adjustments (adjustment commit, separate from placement commit)
1. PLACEMENT.md states measured_g has "no crate:: cross-refs", but the actual draft has one: measured_g.rs:2 `use crate::measured_d::Vec3;`. Since measured_d lands in fo3_gamebryo_core and fo3_physics already depends on fo3_gamebryo_core (path dep, verified in its Cargo.toml), the adjustment commit rewrites that one line to `use fo3_gamebryo_core::measured_d::Vec3;` (src-module cross-reference rewrite; permitted per brief).
2. tests_c.rs (scratch #[cfg(test)] module, 9 tests) spans both target crates, so it is split:
   - fo3_gamebryo_core: tests_c.rs with d/e/f tests (8 tests), `crate::` refs kept as-is (B1-13-FIN lesson); only the `use crate::measured_g::*;` line and the 00574540 caster section removed.
   - fo3_physics: tests_c.rs with only the 00574540 caster test (1 test); use lines: `use crate::measured_g::*;` + `use fo3_gamebryo_core::measured_d::Vec3;` (Vec3 was previously obtained via the measured_d glob).
   Both registered as `#[cfg(test)] mod tests_c;`.

## Stages
- [x] Placement — 4 files byte-identical (cmp + sha256 verified: measured_d cf082f13…, measured_e 1d09a644…, measured_f 055dba59…, measured_g 064cd998…)
- [x] Placement commit — **1313c04** (4 src files + lib.rs registrations in both crates)
- [x] Adjustment commit — **75aa8da** (measured_g use-line rewrite; tests_c split 8+1; #[cfg(test)] mod registrations; forbidden-identifier grep on integrated files = 0)
- [x] Scoped check/test under flock — **attempt 1, all green** (run script: vm-drafts/reatk-b1-560000c-fin-run.sh; log: vm-drafts/reatk-b1-560000c-fin-test.log; flock log: vm-drafts/reatk-b1-560000c-fin-flock.log)
  - flock: requested 2026-12-06T17:05:01Z, acquired 17:05:56Z (**wait 55 s**), released 17:08:07Z.
  - Cargo.lock note: the planned temporary copy source (sibling reatk-b1-580000b/Cargo.lock) no longer existed (cp failed, recorded); cargo --offline resolved from the local cache without a pre-existing lock and all commands succeeded, so no retry was needed. Any lock generated during the run was removed by the script; clone is clean afterwards. Private target dir target-fin-b114c removed after the run.
  - `cargo check --offline --tests -p fo3_gamebryo_core` -> exit 0
  - `cargo check --offline --tests -p fo3_physics` -> exit 0
  - `cargo test --offline -p fo3_gamebryo_core` -> exit 0; **1021 passed / 0 failed** total, of which this lane = **8** (tests_c: event_normal_player_gate, event_special_child_offset, face_builder_paths, script_cache_chunks, sky_init_paths, topic_loader_chunks, water_record_branches, water_update_order — all ok per log lines)
  - `cargo test --offline -p fo3_physics` -> exit 0; **44 passed / 0 failed** total (41 unit + 1 + 2 integration), of which this lane = **1** (tests_c::caster_closest_and_alternate — ok per log line)
  - Attempts: 1 (no failures). Push: none (local commits only).

## Result
- Placement commit: **1313c04**
- Adjustment commit: **75aa8da**
- 8 VA (00575790, 00567c60, 00573170, 00573ea0, 00566170, 005669e0, 005619e0, 00574540) integrated; all 9 scratch tests pass in their target crates.
