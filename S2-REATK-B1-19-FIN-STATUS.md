# S2-REATK-B1-19 FIN STATUS (B1-19, f3blk_00780000 group 1, 38 VA)

Lane role: FIN (integration). VM only. Pre-authorized git/build/test on project worktrees (owner 2026-11-26 / 2026-12-06).

## Pre-checks (measured)
- Integration clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-780000, branch reatk-b1-780000, HEAD da77641 (BASE snapshot), clean (git status empty).
- drafted.tsv is authoritative: 38 VA rows (g1a×3? breakdown: g1a 3, g1b 3, g1c 4, g1d 4, g1e 4, g1f 4, g1g 4, g1h 2, g1i 3, g1j 3, g1k 4 = 38).
- PLACEMENT VA list vs drafted.tsv: PLACEMENT does not enumerate all 38 VA individually (it groups by module/destination); no VA-level discrepancy found — drafted.tsv used as the placement truth regardless.
- Target crates fo3_combat / fo3_save / fo3_gamebryo_core / fo3_navigation all exist in BASE clone (ls verified).

## Cross-reference verification (grep, before placement)
Measured `grep -rn "crate::" scratch/src/`:
- All modules g1a..g1k: `use crate::Id;`
- g1e: `crate::g1a::Vec3`; g1f: `crate::g1a::Vec3`, `crate::g1d::P3`; g1g: `crate::g1d::P3` (trait sigs, lines 226-227); g1h: `crate::g1g::bit` (3 call sites); g1j: `crate::g1d::P3`.
- This matches PLACEMENT's claim exactly; no other cross-references exist. PLACEMENT claim VERIFIED.

## Split -> aggregate decision
PLACEMENT's split is VA-granular, but modules are file-granular and cannot be split byte-identically:
- g1d contains the fo3_save writer (0x00799f00) plus combat/other functions in the same file.
- g1e contains fo3_save load (0x0079abd0), fo3_gamebryo_core corner bounds (0x0079fb00) and fo3_combat functions in one file.
- g1b contains fo3_navigation teleport (0x00783100) plus fo3_combat functions in one file.
- Cross-module `crate::` references (above) would become cross-crate references under a split.
=> Per FIN rule 4 (precedent), ALL modules g1a..g1k are aggregated into ONE crate: fo3_combat (the majority destination). Crate re-allocation and seam wiring are handed off to the verification phase.

## Forbidden-identifier grep (before placement)
`grep -rnE 'FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_' scratch/src/` -> 0 hits (exit 1). Hex-address-only evidence comments are not violations.

## Placement
- All 11 modules copied byte-identically to crates/fo3_combat/src/g1a.rs..g1k.rs; cmp + sha256 verified for every file (all OK).
- lib.rs: registered `pub mod g1a..g1k` and added `pub type Id = u32;` (the scratch lib-root type the modules reference via `crate::Id`).
- Path rewrites: NONE needed (aggregation keeps all `crate::` references valid in-crate). Therefore no separate adjustment commit.
- Forbidden-identifier grep AFTER placement on placed files: 0 hits.
- Placement commit: bb28241 (local only, not pushed).

## Tests (attempt 1 of 1 — passed first try, no retries)
- flock: requested 2026-12-06T18:13:21Z, acquired 18:13:21Z, released 18:13:56Z (single acquisition; log: ~/workspace/openfallout3/S2-REATK-B1-19-FIN-test.log).
- CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.fin-target (deleted after use), sibling b019 Cargo.lock temporarily copied (deleted after use; clone tree clean again).
- `cargo check --offline --tests -p fo3_combat`: CHECK_EXIT=0.
- `cargo test --offline -p fo3_combat`: TEST_EXIT=0. Crate totals from log lines: unit 175 passed / 0 failed, integration (golden_real_data) 3 passed / 0 failed, doc 0.
- Own-lane (g1a..g1k) tests counted from log lines: 26 passed / 0 failed — matches draft-side measurement (26 passed / 0 failed) exactly.
- No hk_string_ptr failure occurred. Warnings only (unused import `crate::g1a::Vec3` in one module, pre-existing `Read` warning) — not fixed, out of FIN scope.
- Final git state: HEAD bb28241 on top of da77641, working tree clean, not pushed.
