# S2-REATK-B1-16A-FIN STATUS

Lane: B1-16A-FIN (integration of B1-16a scratch, f3blk_00940000_o2.cpp, body_lines ≤500, 12 VA)
Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-940000a/
Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-940000a (branch reatk-b1-940000a)

## Pre-checks (measured 2026-12-07)
- Clone HEAD da77641, branch reatk-b1-940000a, git status clean, identity sofia-gros / sofiagros4@gmail.com. ✓
- Target crates exist in clone: fo3_physics, fo3_gamebryo_core. ✓
- fo3_physics has NO existing common.rs / Vec4 / Quat / QsTransform definitions (grep) — no merge needed; common.rs placed fresh.

## Cross-reference verification (own grep, NOT PLACEMENT-trusted)
Measured `crate::common` references in scratch crate/src:
- band_a.rs: `use crate::common::QsTransform;` (L2) + inline `crate::common::Vec4` (L12). Quat count = 0.
- band_b.rs: `use crate::common::{Quat, QsTransform, Vec4};` (L3). ✓ all three.
- band_c.rs: `use crate::common::Vec4;` (L2) only. ✓ matches PLACEMENT.
- band_d.rs: `use crate::common::Vec4;` (L3) only. Quat count = 0, QsTransform count = 0.
- tests_a..d: `crate::band_*` + `crate::common::...` (crate-internal test modules).
- No other cross-module references (no super::, no extern crate, no other crate:: paths).

### DISCREPANCY vs PLACEMENT.md (measured wins, disclosed)
PLACEMENT claims "band_a, band_b and band_d use crate::common::{Vec4, Quat, QsTransform}".
Measured: only band_b uses all three. band_a uses {QsTransform, Vec4} (no Quat);
band_d uses {Vec4} only (no Quat, no QsTransform). PLACEMENT note is incomplete/wrong
for band_a and band_d. No functional impact on placement (all bands still depend on common).

## Placement decision (disclosed)
PLACEMENT routes band_c -> fo3_gamebryo_core, common+bands a/b/d -> fo3_physics.
But dependency direction is one-way: fo3_physics depends on fo3_gamebryo_core
(fo3_physics/Cargo.toml), and fo3_gamebryo_core does NOT depend on fo3_physics.
Placing common in fo3_physics + band_c in fo3_gamebryo_core would require a
gamebryo_core -> physics dependency = circular dependency. Not viable byte-identical.
DECISION (precedent route): consolidate ALL modules (common, band_a..band_d, tests_a..tests_d)
into fo3_physics, byte-identical, zero path rewrites. Crate re-distribution of band_c
(to fo3_gamebryo_core / fo3_render) and seam connection are handed over to the
verification phase as an open item.

## Forbidden-identifier grep
- Scratch (pre-placement): grep -rn 'FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_' over all .rs = 0 hits.
- Post-placement: (recorded below)

## Placement
- Files placed into crates/fo3_physics/src/: common.rs, band_a.rs, band_b.rs, band_c.rs,
  band_d.rs, tests_a.rs, tests_b.rs, tests_c.rs, tests_d.rs (9 files).
- sha256 verified byte-identical for all 9 (scratch vs placed): all OK.
  common 3cddf683…, band_a 44d6faa1…, band_b aa343823…, band_c 90e0f13b…,
  band_d 91237f9d…, tests_a 74bdbfb5…, tests_b e91d87dc…, tests_c 51a10ed0…, tests_d 03558eda…
- lib.rs: registered pub mod band_a/band_b/band_c/band_d/common + #[cfg(test)] mod tests_a..tests_d.
- Path rewrites: NONE. All modules consolidated into one crate, so every `crate::common::` /
  `crate::band_*` reference (src modules AND crate-internal test modules) stays valid as-is.
  Per B1-13-FIN lesson, crate-internal test modules keep `crate::` — satisfied trivially.
- Forbidden-identifier grep post-placement: 0 hits.
- PLACEMENT COMMIT: 94ab085 (10 files, +1487).
- Adjustment commit: none so far (no rewrites needed); created only if tests force a fix.

## Tests
- Attempt count: 1 (first try all green; plus 1 filtered recount run for lane-only numbers).
- Setup: clone had no Cargo.lock -> temporarily copied sibling clone B009's Cargo.lock,
  deleted after use. Private CARGO_TARGET_DIR=.fin-target (workspace-local), deleted after use.
- Run 1 (flock requested 2026-12-06 17:33:33 UTC, acquired inside same invocation,
  released 17:36:07 UTC; CARGO_BUILD_JOBS=2; PATH export inside flock command):
  - `cargo check --offline --tests -p fo3_physics` -> exit 0 (warnings only, pre-existing).
  - `cargo test --offline -p fo3_physics` -> exit 0. From log output lines:
    lib tests 66 passed / 0 failed; tests/cell_unload_test.rs 1 passed;
    tests/world_object_debug_strings_test.rs 2 passed; doc-tests 0. Total 69 passed / 0 failed.
- Run 2 (filtered recount, `cargo test --offline -p fo3_physics --lib tests_`):
  26 passed / 0 failed, 40 filtered out. Lane-only breakdown from log lines:
  tests_a 4, tests_b 8, tests_c 7, tests_d 7 = 26 — matches scratch-side 26 passed / 0 failed.
- hk_string_ptr: not present in this crate's results; no failure observed.
- No adjustment commit needed (no path rewrites, no fixes). Final git status: clean.
- FINAL HEAD: 94ab085 (placement commit; no further commits). Not pushed.
