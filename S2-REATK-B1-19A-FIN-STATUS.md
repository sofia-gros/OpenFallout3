# S2-REATK-B1-19A FIN STATUS (B1-19a, f3blk_00780000 remainder, 12 VA)

Lane role: FIN (integration). VM only. Pre-authorized git/build/test on project worktrees (owner 2026-11-26 / 2026-12-06).

## Pre-checks (measured)
- Integration clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-780000a, branch reatk-b1-780000a, HEAD da77641 (BASE snapshot), clean (git status empty), git identity sofia-gros set.
- drafted.tsv is authoritative: 12 VA rows — a1: 007923d0, 00790d80; a2: 00790720; a3: 0078fe50, 00786560; a4: 007834f0; a5: 007932d0; a6: 007841a0; a7: 0079b040; a8: 00781080; a9: 00784c40; a10: 00787f00.
- PLACEMENT VA list vs drafted.tsv: PLACEMENT names the same VAs with the same module assignment (a3 dispatch 00786560, a4 007834f0, a6 007841a0, a9 00784c40, a10 00787f00 explicitly; rest by module role). Each VA was also grep-located in exactly its drafted module file. No discrepancy; drafted.tsv used as placement truth regardless.

## Cross-reference verification (grep, before placement)
Measured `grep -rn "crate::" scratch/src/`:
- a1/a3/a4/a5/a7: line 2 `use crate::Id;`
- a2/a8/a9/a10: line 2 `use crate::{Id, V3};`
- a6: line 2 `use crate::{Id, V3, V4};`
- lib.rs: no crate:: refs. No tests/ dir in scratch. No module-to-module references.
- This matches PLACEMENT's claim exactly ("only crate::Id and crate::{Id, V3} / crate::{Id, V3, V4} (lib-root shared types); no module-to-module references"). PLACEMENT claim VERIFIED.
- Scratch lib.rs defines lib-root shared types: `pub type Id = u32;`, `pub struct V3` (with sub/add/scale/len/sq_len), `pub struct V4` (with sub/add).

## Split -> aggregate decision
PLACEMENT proposes a split (a4/a10 -> fo3_save, a6/a9 physics via fo3_physics, a3 dispatch possibly fo3_gamebryo_core), but the split is VA-granular while modules are file-granular and cannot be split byte-identically:
- a3 contains both the fo3_combat notify part (0078fe50) and the dispatch part (00786560) in one file.
- Modules share the lib-root seam types Id/V3/V4 via `crate::`; splitting across crates would require path rewrites and duplicating the seam types.
- Precedent: parent B1-19-FIN and sibling B1-19B-FIN both aggregated ALL modules into fo3_combat (the majority destination). This lane follows both precedents for consistency.
=> ALL modules a1..a10 aggregated into ONE crate: fo3_combat. Crate re-allocation and seam wiring (fo3_save / fo3_physics / fo3_gamebryo_core routing) are handed off to the verification phase.

## Forbidden-identifier grep (before placement)
`grep -rniE 'FUN_|DAT_|Cls_|GlobalObjectO2'` (case-insensitive, covers lowercase variants) on scratch/src/ -> 0 hits. Hex-address-only evidence comments are not violations.

## FIN notes handed off to verification phase (NOT fixed/expanded in this FIN — placed byte-identical)
- 007923d0 (a1): canon calls the candidate score twice in the best-scan (compare + assign); draft preserves both calls.
- 0078fe50 (a3): chain iterator starts null; body runs once per form — must NOT be "fixed" into a chain walk.
- 007834f0 (a4): >=0x63 list loop starts with a null cursor and never iterates in canon as written; preserved literally.
- 007841a0 (a6): three seam helper maths (clamp/blend at 0x0090d870 / 0x00401e20 / 0x00475740) modelled plainly as clamp_seam/blend_seam; expand against canon in verification. Canon fetches the field-3C root three times in the tail; draft preserves the three fetches.
- 00781080 (a8): state-loop index re-examination (canon --i after add) modelled as snapshot iteration; verify against real state-list mutation semantics of the add call.
- 00784c40 (a9): pick-data filter group is set on the pick struct in canon; draft passes filter info + group to the host pick call — confirm no observable difference.

## Placement
- All 10 modules copied byte-identically to crates/fo3_combat/src/a1.rs..a10.rs; cmp + sha256 verified for every file (all OK):
  - a1 643b9dfecfce9355b747c352dcea6971628ba694e4492573cf067620a8fd172c
  - a2 6577b8cad7009de80e25281d6d541486c0323cfe3acc010be1de9696d9655505
  - a3 df2d16d57a491858884c34032fc509818ec89684734c30ca6dedeb8c7904cbc9
  - a4 aaef13188b7218634bfa668fdc41eb205fda351997f4204bd837ee04dba751e2
  - a5 d5687d43d1a4a872ad89813bf19f482ab7eabc248a4b7ce371ad35b6fef83c2f
  - a6 59714a35c795745a03c44bc087bcf1d5cb463639b0f50953472a04b9b229c3fa
  - a7 1be395fd8c57f0818657732ce3094c97a60e64f897108b7f615e6beedb097c9d
  - a8 0c74d133f1aef67acbb94ba4491d3714cee0dd092af302d4d725154404635c99
  - a9 fd78570950eb1afc963ea366bd666099c759cd9d769f6cd318e62f9ee153b9af
  - a10 7df36f01ddd71d18ce46e1e1fc5c647430b793ea2b77396866738bbf27f9c372
- lib.rs: registered `pub mod a1..a10` and added the lib-root shared seam types the modules reference via `crate::` (`pub type Id = u32;`, `pub struct V3` + impl, `pub struct V4` + impl, definitions copied from scratch lib.rs). No name collisions with existing fo3_combat items (grep verified before edit).
- Path rewrites: NONE needed (aggregation keeps all `crate::` references valid in-crate). Therefore no separate adjustment commit.
- Forbidden-identifier grep AFTER placement on the placed files (a1..a10): 0 hits. (Pre-existing BASE lib.rs doc comments contain FUN_ references from earlier work; those are not this lane's files and were left untouched.)
- Placement commit: f7fa063 (local only, not pushed). Adjustment commit: none (no path rewrites needed).

## Tests (attempt 1 of 1 — passed first try, no retries)
- flock: requested 2026-12-06T18:20:20Z, acquired 18:20:20Z, released 18:20:51Z (single acquisition; log: ~/workspace/openfallout3/S2-REATK-B1-19A-FIN-test.log; run script: ~/workspace/openfallout3/S2-REATK-B1-19A-FIN-run.sh).
- CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.fin-target (deleted after use), sibling b019 Cargo.lock temporarily copied (deleted after use; clone tree clean again).
- `cargo check --offline --tests -p fo3_combat`: CHECK_EXIT=0.
- `cargo test --offline -p fo3_combat`: TEST_EXIT=0. Crate totals from log lines: unit 172 passed / 0 failed, integration (golden_real_data) 3 passed / 0 failed, doc 0.
- Own-lane (a1..a10) tests counted from log lines: 23 passed / 0 failed — matches draft-side measurement (23 passed / 0 failed) exactly.
- No hk_string_ptr failure occurred.
- Final git state: HEAD f7fa063 on top of da77641, working tree clean, not pushed.
