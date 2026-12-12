# S2-REATK-B1-29-FIN STATUS

Task: integrate scratch B1-29 ("(VA not in FUNCTION-INVENTORY)" bucket, 32 newly drafted VAs) into clone vm-drafts/reatk-b1-unbucket, byte-identical placement. VM only, no PC, local commit only.

- Started: 2026-12-07 04:57 JST
- Markers: [ ] placement / [ ] commit / [ ] test

## Pre-checks (measured)
- Clone: branch reatk-b1-unbucket, HEAD da77641, clean, identity sofia-gros <sofiagros4@gmail.com> — verified by git status/log/config.
- drafted.tsv authority: 32 VAs (dispatch_a 8, extras 3, sound_pages 5, save_write 5, os_msg 4, actor_flags 7). landed_overlap.txt = 103 rows (collation memo, NOT placed). named_holds.tsv = 4 rows (empty VA, 00b9c020, 00e2d6c0, 11060712, NOT placed). 103+32+4=139 = bucket total. ✓
- Scratch test evidence (test2.log): 31 passed / 0 failed.

## PLACEMENT claim verification (grep-measured before placement)
- Claim "modules do not reference each other; grep `use crate::` = 0 hits outside lib.rs": MEASURED TRUE — `grep -rn 'use crate::' crate/src` = 0 hits; `grep -rn 'crate::'` total = 0 hits. Tests use `use super::*;` only (5 modules). No path rewrite needed anywhere.
- Claim "suggested split across fo3_save/fo3_ui/fo3_gamebryo_core/fo3_esm/fo3_combat": the split cuts through single module files (e.g. dispatch_a spans fo3_save+fo3_ui+fo3_gamebryo_core), so it is NOT compatible with byte-identical placement. Per precedent (B1-E0000F etc.), aggregated into ONE crate: fo3_gamebryo_core, under src/reatk_b1_unbucket/. Reason disclosed here.
- Forbidden identifiers grep on scratch sources (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_, code+comments): 0 hits.

## Mutual-call wiring judgement
- Canon mutual calls (004338f0→004e21b0/0047b940, 00433910→004d7460/0047b9c0, 00433950→0047b740) are written in data-modelled (default) note form in the drafts. PLACEMENT itself states "FIN does not rewrite data-modelled calls." No callable seam with preserved inputs exists in the placed code for these (they are seam/env-modelled). => NO wiring performed; rewriting would be fabrication.

## 006b7a70 formatting rounding check
- Draft uses Rust `format!("A{}{:.1}{:.1}", name30, a1c, a20)` for canon sprintf %.1f.
- Measured: compiled equivalent Rust `{:.1}` vs C `%.1f` (glibc) — 14 boundary/tie values (1000.0, 0.25, 0.35, 2.25, 999.95, ...) all SAME, plus a 200,000-value pseudo-random f32 sweep in [-1000,2000]: diff = 0 lines. Both round the exact binary value, ties-to-even. No rounding difference found on this platform; MSVC modern CRT (canon binary) uses the same correct rounding, so no draft change needed. Evidence: ~/workspace/openfallout3/fin-b1-29-scratch/{fmt_check,sweep}.{rs,c}.

## Placement
- [x] Placed: crates/fo3_gamebryo_core/src/reatk_b1_unbucket/{dispatch_a,extras,os_msg,save_write,sound_pages,actor_flags}.rs + mod.rs (scratch lib.rs), lib.rs tail += `pub mod reatk_b1_unbucket;`
- Byte-identical: cmp 6/6 modules + mod.rs OK; sha256 pairs all match (recorded in fin log). NO path rewrites were needed (no `crate::` references exist; tests use `use super::*`), so there is no separate adjustment commit — the only non-draft edit is the lib.rs module registration, in the placement commit.
- Forbidden identifiers grep AFTER placement on placed dir: 0 hits.
- Markers: [x] placement / [x] commit / [x] test

## Commit
- bcab07f (on base da77641), local only, no push. Single placement commit; no adjustment commit needed (no path rewrites existed).

## Test (attempt 1, success)
- flock: requested 2026-12-06T19:58:50Z, acquired same second (wait 0s), log fin-flock.log in clone. CARGO_BUILD_JOBS=2, PATH export inside the flock'd script, private CARGO_TARGET_DIR (fin-target, deleted after). No Cargo.lock existed; offline resolution succeeded WITHOUT the yanked pin-project-lite problem, so no sibling lock copy was needed (cargo-generated Cargo.lock deleted after).
- cargo check --offline --tests -p fo3_gamebryo_core: CHECK_EXIT=0.
- cargo test --offline -p fo3_gamebryo_core: TEST_EXIT=0. Totals from fin-test.log "test result:" lines: 1044 passed / 0 failed. B1-29 subset (reatk_b1_unbucket::*): 31 passed / 0 failed — exactly matches scratch measurement 31/0. No hk_string_ptr failure, no fo3_vfs failures (crate not in scope).

## Hand-off notes (申し送り)
- UB records from MAPPING (3 items, recorded only, not fixed): (1) 004e8bc0 f4-branch derefs pick unconditionally — canon UB on null, modelled with expect; (2) 006e5130 msg 0x200 derefs pointer args unconditionally — same; (3) 004e8de0 second provider call returning None after Some is a canon null deref — modelled as keeping 0 + note.
- 006b7a70 {:.1} vs %.1f: no difference found (see rounding section).
- Mutual calls remain data-modelled by design (see wiring judgement). Named holds (4) and landed-overlap memos (103) were NOT placed.
