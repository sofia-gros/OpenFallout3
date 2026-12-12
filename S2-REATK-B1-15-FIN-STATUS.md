# S2-REATK-B1-15-FIN STATUS (B1-15 f3blk_005a0000 第1群 41 VA 統合)

- Owner pre-approval: stated at task head (2026-11-26 standing + 2026-12-06 11:48). No stop on execution-risk notices.
- Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-5a0000 (branch reatk-b1-5a0000, HEAD da77641, clean, identity sofia-gros <sofiagros4@gmail.com>) — verified.
- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-5a0000 (drafted.tsv = 41 VA; test.log = 56 passed / 0 failed).
- Forbidden identifier grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_) over scratch src: **0 hits** (verified pre-integration; hex addresses only in comments = evidence).
- Cross-reference measurement (grep over all scratch src, NOT trusting PLACEMENT notes):
  - `crate::measured_a::{scaled_value, ScaleSeams}` in measured_c.rs:4 — used only inside segment 005a1b70 (line 48).
  - `crate::av_table::AV_REGISTRATIONS` + `crate::measured_b::{register_actor_value, ActorValueInfo}` in measured_d.rs:4-5 — used only inside segment 005a3000 (lines 382-383).
  - measured_f's span delegation to 005b3b10 is via the AttachModelSeams::span_of seam trait method, NOT a code cross-reference (verified by grep: no max_span call in measured_f.rs).

## Placement plan (PLACEMENT.md authoritative; per-VA segments per B1-14A-FIN precedent)
Segments are verbatim excerpts starting at each `// ---- 0x........` anchor, landing in `crates/<crate>/src/reatk_b1_5a0000/measured_<group>_<va>.rs`, registered via mod.rs + `pub mod reatk_b1_5a0000;` in each crate's lib.rs. Reconstruction check: concatenating each source file's segments in original order reproduces the scratch file byte-identically.
- fo3_gamebryo_core (29 VA): a 005a8440/005bdde0/005a1a10/005b8e40/005baf30/005b5d80/005be830/005af5a0; b 005a2f20/005aa240/005ab640/005baec0/005b08c0; c 005a1b70/005b3d10/005b5070/005b3900/005a6f80/005b4ef0/005b3b10; d 005b05f0/005a0210/005b3be0/005aca90; e 005a4b00/005ad900/005b3740; f 005b4a00; g 005b60e0
- fo3_navigation (6 VA): b 005b8a30/005be260; c 005becd0/005b8bc0; d 005beb00; e 005ba540
- fo3_script (3 VA + av_table): d 005a3000 (+ av_table.rs whole); f 005a0140/005ade90
- fo3_render (2 VA): d 005b5110; f 005b5b50
- fo3_esm (1 VA): g 005b0340

## Disclosed interpretations / adjustments (adjustment commit, separate from placement commit)
1. PLACEMENT gives 005a1b70 as "fo3_gamebryo_core / fo3_script": resolved to fo3_gamebryo_core, so its scaled_value reference stays crate-internal (fo3_script has no fo3_gamebryo_core dependency; adding one for this segment alone is unnecessary).
2. PLACEMENT names no crate for span recursion 005b3b10: assigned to fo3_gamebryo_core (subject crate of measured_c's majority and of the measured_f attach segment that consumes it via seam).
3. 005a3000 lands in fo3_script per PLACEMENT, but calls register_actor_value (fo3_gamebryo_core segment 005a2f20). Adjustment commit rewrites its use lines to `crate::reatk_b1_5a0000::av_table::AV_REGISTRATIONS` (same crate) and `fo3_gamebryo_core::reatk_b1_5a0000::measured_b_005a2f20::{register_actor_value, ActorValueInfo}`, and adds the path dependency fo3_gamebryo_core to fo3_script's Cargo.toml (no cycle: fo3_gamebryo_core depends only on fo3_esm). This is a src-module cross-reference rewrite, permitted per brief; in-crate test modules keep `crate::` (B1-13-FIN lesson).
4. measured_d's preamble use lines sit in the first segment (005b05f0, fo3_gamebryo_core) at placement (verbatim); the adjustment commit removes them there and adds the correct use lines to the 005a3000 segment.
5. measured_c's preamble use line (in segment 005a1b70) is rewritten in the adjustment commit to `crate::reatk_b1_5a0000::measured_a_005a1a10::{scaled_value, ScaleSeams}`.
6. Tests (56) are split per test function (helper blocks travel with the following test, per B1-14C precedent) and grouped by the VA's target crate: gb 37 / nav 11 / render 4 / script 3 / esm 1. Use lines rewritten to the new segment module paths, `crate::` prefix kept except the script tests_d file, which needs ActorValueInfo from fo3_gamebryo_core (extern path, valid there because tests_d in fo3_script is still an in-crate module but the type itself lives in another crate — the use names the owning crate, as in B1-14C's fo3_physics tests_c).

## Stages
- [x] Placement — 41 per-VA segment files + av_table; reconstruction check passed for all 7 source files (concatenated segments byte-identical to scratch originals, sha256 verified in script output); forbidden-identifier grep on placed files = 0.
- [x] Placement commit — **32bd790**
- [x] Adjustment commit — **56e38b8** (use-line rewrites per items 3-5 above; fo3_script Cargo.toml dep; 56 tests split per test function with per-file reconstruction verified: gb 37 / nav 11 / render 4 / script 3 / esm 1; forbidden grep post-adjustment = 0). Note: first adjust script run failed on tests_e.rs reconstruction (trailing blank line after last test not covered by the chunker) — fixed by extending the last chunk to end-of-file, generated test files were deleted and regenerated cleanly; recorded as a tooling hiccup, not a test attempt.
- [x] Scoped check/test under flock — **attempt 1, all green** (run script: vm-drafts/reatk-b1-5a0000-fin-run.sh; log: vm-drafts/reatk-b1-5a0000-fin-test.log; flock log: vm-drafts/reatk-b1-5a0000-fin-flock.log)
  - flock: requested 2026-12-06T17:19:14Z, acquired 17:19:14Z (**wait 0 s**), released 17:23:29Z.
  - Cargo.lock: absent in clone → temporarily copied from sibling B009, removed by the run script after the run (verified absent); private target dir target-fin-b115 removed after the run; clone clean afterwards.
  - check (`cargo check --offline --tests -p <crate>`): all 5 crates exit 0.
  - test (`cargo test --offline -p <crate>`, counts from log output lines only):
    - fo3_gamebryo_core: **1050 passed / 0 failed** — self-lane 37/37
    - fo3_navigation: **19 passed / 0 failed** — self-lane 11/11
    - fo3_script: **45 passed / 0 failed** — self-lane 3/3
    - fo3_render: **77 passed / 0 failed** (76+1) — self-lane 4/4
    - fo3_esm: **396 passed / 0 failed** — self-lane 1/1
  - Self-lane total **56/56 passed**, matching scratch test.log (56 passed / 0 failed). The known flaky-suspect hk_string_ptr test did not fail in this run. Attempts: **1** (no failures). Push: none (local commits only).

## Result
- Placement commit: **32bd790**
- Adjustment commit: **56e38b8**
- 41 VA integrated across fo3_gamebryo_core (29), fo3_navigation (6), fo3_script (3 + av_table), fo3_render (2), fo3_esm (1); all 56 scratch tests pass in their target crates.
