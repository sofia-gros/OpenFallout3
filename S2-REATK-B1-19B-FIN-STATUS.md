# S2-REATK-B1-19B FIN STATUS (B1-19b, f3blk_00780000 remainder, 7 VA)

Lane role: FIN (integration). VM only. Pre-authorized git/build/test on project worktrees (owner 2026-11-26 / 2026-12-06).

## Pre-checks (measured)
- Integration clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-780000b, branch reatk-b1-780000b, HEAD da77641 (BASE snapshot), clean (git status empty).
- drafted.tsv is authoritative: 7 VA rows — g2a: 00783900, 00782bd0; g2b: 00791ca0, 0078f410; g2c: 0078de60, 00787580; g2d: 00788350.
- PLACEMENT VA list vs drafted.tsv: PLACEMENT enumerates the same 7 VA with the same module assignment (g2a..g2d); no discrepancy found. drafted.tsv used as placement truth regardless.

## Cross-reference verification (grep, before placement)
Measured `grep -rn "crate::" scratch/src/`:
- g2a.rs:2 `use crate::Id;`, g2b.rs:3 `use crate::Id;`, g2c.rs:2 `use crate::Id;`, g2d: none, lib.rs: none.
- This matches PLACEMENT's claim exactly ("only crate::Id (lib root) and g2b internal crate::Id; g2c defines its own P2/P3, no import from g2a/g2b"). PLACEMENT claim VERIFIED.
- Scratch lib.rs: `pub type Id = u32;` + `pub mod g2a..g2d`.

## Split -> aggregate decision
PLACEMENT's split is VA-granular, but modules are file-granular and cannot be split byte-identically:
- g2a contains fo3_save resolve-after-load (00783900) and fo3_navigation fast travel (00782bd0) in one file.
- g2c contains fo3_combat sound sweep (0078de60) and fo3_gamebryo_core set-parent-cell (00787580) in one file.
- Parent B1-19-FIN precedent (S2-REATK-B1-19-FIN-STATUS.md): ALL modules aggregated into fo3_combat, the majority destination; this lane follows it for consistency.
=> ALL modules g2a..g2d aggregated into ONE crate: fo3_combat. Crate re-allocation and seam wiring are handed off to the verification phase.

## Forbidden-identifier grep (before placement)
`grep -rnE 'FUN_|DAT_|Cls_|GlobalObjectO2'` and case-insensitive variants on scratch/src/ -> 0 hits. Hex-address-only evidence comments are not violations.

## FIN notes handed off to verification phase (NOT expanded/reordered in this FIN — placed byte-identical with seams/markers intact)
- 00788350 (g2d): middle segments (aim_update, movement_integration, action_block, etc.) are seam-compressed with named segments; expand in canon order in verification phase.
- 00791ca0 (g2b): canon order is unk68/pkg clear BEFORE the i<count28 gated block; draft runs gated block first — reorder in verification phase. List-loop stale-actor else branches preserved as seam.
- 0078f410 (g2b): list-loop vf2c0 gating uses stale i; draft passes Some(2) marker — expand gate marker in verification phase.
- g2a: actor-list unlink semantics vs live-list model (guard cap in code).
- g2c: 00787580 region-array delete modelled as clear; corner Contains calls route via Region.corners from host.

## Placement
- All 4 modules copied byte-identically to crates/fo3_combat/src/g2a.rs..g2d.rs; cmp + sha256 verified for every file (all OK):
  - g2a 9952cb94b82aaf76af8c8d8166dfe29a5d661317b3fc8055bf59f3cc8dc50a85
  - g2b dae351c772eb5d209c6d4f15c2857d20712be2783aac9a8054e296fe1dd8d158
  - g2c a1e511d24409e8c9ea6cf8ce44b4ac0c40c9e0bb6606bb561cff196190f17a85
  - g2d fc5208c2f1f4e48fe24cab8ef838b1e7730bf9240f6805a39e8f15cd397fa9e0
- lib.rs: registered `pub mod g2a..g2d` and added `pub type Id = u32;` (the scratch lib-root type the modules reference via `crate::Id`).
- Path rewrites: NONE needed (aggregation keeps all `crate::` references valid in-crate). Therefore no separate adjustment commit.
- Forbidden-identifier grep AFTER placement on placed files: 0 hits.
- Placement commit: e8df6e4 (local only, not pushed). Adjustment commit: none (no path rewrites needed).

## Tests (attempt 1 of 1 — passed first try, no retries)
- flock: requested 2026-12-06T18:17:15Z, acquired 18:17:15Z, released 18:18:01Z (single acquisition; log: ~/workspace/openfallout3/S2-REATK-B1-19B-FIN-test.log).
- CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.fin-target (deleted after use), sibling b019 Cargo.lock temporarily copied (deleted after use; clone tree clean again).
- `cargo check --offline --tests -p fo3_combat`: CHECK_EXIT=0.
- `cargo test --offline -p fo3_combat`: TEST_EXIT=0. Crate totals from log lines: unit 160 passed / 0 failed, integration (golden_real_data) 3 passed / 0 failed, doc 0.
- Own-lane (g2a..g2d) tests counted from log lines: 11 passed / 0 failed (g2a 4, g2b 1, g2c 2, g2d 4) — matches draft-side measurement (11 passed / 0 failed) exactly.
- No hk_string_ptr failure occurred.
- Final git state: HEAD e8df6e4 on top of da77641, working tree clean, not pushed.
