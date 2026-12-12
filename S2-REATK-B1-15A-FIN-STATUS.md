# S2-REATK-B1-15A-FIN STATUS (B1-15a f3blk_005a0000_o2 ≤250-line band, 29 VA integration)

- Owner pre-approval: stated at task head (2026-11-26 standing + 2026-12-06 11:48). No stop on execution-risk notices on this project's own build/test/git output.
- Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-5a0000a (branch reatk-b1-5a0000a, HEAD da77641, clean, identity set) — verified by git log/status at start.
- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-5a0000a (drafted.tsv = 29 VA; scratch final test 50 passed / 0 failed per brief; test files contain exactly 50 #[test] fns — grep-verified: a8 b10 c5 d6 e8 f8 g5).
- Forbidden identifier grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_) over scratch src: **0 hits** (grep-verified pre-placement).

## Cross-reference measurement (own grep over all scratch .rs, NOT trusting PLACEMENT)
- `crate::mod_a::Point3` use lines exist in: mod_d.rs:2, **mod_e.rs:2** (PLACEMENT mentioned only mod_d in src; its claim "the only crate-internal reference is mod_d's use" is **incomplete** — measured reality wins), tests_d.rs:1, tests_e.rs:1.
- Additional cross-segment reference found by scripted def/use scan: **mod_a segment 005b4590 uses Point3**, which is defined in mod_a segment 005bd410 (mod_a.rs:44). PLACEMENT assigns 005bd410 -> fo3_navigation and 005b4590 -> fo3_gamebryo_core(/audio): a cross-crate reference PLACEMENT did not disclose.
- No other cross-segment item references (scripted scan over all pub fn/struct/enum/const names).
- 005b9140's cross-mesh helper (005b8a30, drafted by parent B1-15) is a seam closure in the draft, not a code reference — placed as-is per brief (wiring is a verification-phase task).

## Placement plan (PLACEMENT.md authoritative; per-VA segments per B1-15-FIN precedent)
Segments are verbatim excerpts starting at each `// ---------- 0x........` anchor (first segment includes the file preamble), landing in `crates/<crate>/src/reatk_b1_5a0000a/mod_<group>_<va>.rs`, registered via mod.rs + `pub mod reatk_b1_5a0000a;` in each crate's lib.rs. Reconstruction check: concatenating each source file's segments in original order reproduces the scratch file byte-identically.
- fo3_navigation (8 VA): a 005bb300/005bd410/005baff0; b 005b9140; c 005ba8d0; d 005bf8e0; e 005be450/005bf670
- fo3_gamebryo_core (17 VA): a 005a6960/005b4590; b 005ad080/005b01f0; c 005ac810/005a7860/005a4390; d 005a0330; e 005b5ea0/005a85f0; f 005abee0/005b46b0/005a6440/005af870; g 005bc9c0/005a0740(+005a0840 twin, one segment)
- fo3_script (3 VA): b 005aef00/005ae9d0; d 005ac0c0
- fo3_save (1 VA): g 005a6a10

## Disclosed interpretations / adjustments (adjustment commit, separate from placement commit)
1. 005b46b0 (PLACEMENT: "fo3_gamebryo_core / fo3_render"): resolved to fo3_gamebryo_core — subject is GameBryo scene-graph property collection, and it keeps mod_f's segments in one crate (B1-15-FIN item-1 pattern).
2. 005a6a10 (PLACEMENT: "fo3_save / fo3_script"): resolved to fo3_save — the function is package save-stream serialization.
3. 005b4590 (PLACEMENT: "fo3_gamebryo_core/audio"): placed in fo3_gamebryo_core (flat reatk_b1_5a0000a dir; no audio submodule exists in that crate). Its Point3 use cannot point at fo3_navigation (fo3_navigation depends on fo3_gamebryo_core; the reverse would be a cycle), so the adjustment commit adds a local `Point3` definition (identical fields/derives to the 005bd410 definition) at the top of the placed 005b4590 segment file, disclosed here. Its tests use that local Point3.
4. mod_d's preamble `use crate::mod_a::Point3;` sits in the first segment (005ac0c0 -> fo3_script) at placement (verbatim); the adjustment commit removes it there and adds `use crate::reatk_b1_5a0000a::mod_a_005bd410::Point3;` to the 005bf8e0 segment file (fo3_navigation, crate-internal). mod_e's preamble use line sits in its first segment 005be450 (fo3_navigation), which itself uses Point3 — rewritten in place to the same crate-internal path. (Src-module rewrites only; in-crate test modules keep `crate::` per the B1-13-FIN E0433 lesson.)
5. Tests (50) are split per test function (helper blocks travel with the following test, per B1-15-FIN precedent) and grouped by the VA's target crate: navigation 13 / gamebryo_core 26 / script 8 / save 3. Use lines rewritten to the new segment module paths with `crate::` prefix kept (all test files are in-crate test modules).

## Stages
- [x] Placement — 28 per-VA segment files (29 VA; twin 005a0740/005a0840 share one segment) + mod.rs ×4 + lib.rs registration ×4; reconstruction check passed for all 7 source files (concatenated segments byte-identical to scratch originals, sha256 verified in script output); forbidden-identifier grep on placed files = 0 (pre- and post-placement).
- [x] Placement commit — **6212a31**
- [x] Adjustment commit — **e22f2e9** (use-line rewrites per items 3-4 above; local Point3 for 005b4590 per item 3; 50 tests split per test function with per-file reconstruction verified: gb 26 / nav 13 / script 8 / save 3; forbidden grep post-adjustment = 0; no leftover `crate::mod_` references = 0)
- [x] Scoped check/test under flock — **attempt 1, all green** (run script: vm-drafts/reatk-b1-5a0000a-fin-run.sh; log: vm-drafts/reatk-b1-5a0000a-fin-test.log; flock log: vm-drafts/reatk-b1-5a0000a-fin-flock.log)
  - flock: requested 2026-12-06T17:28:05Z, acquired 17:29:36Z (**wait 91 s**), released 17:30:58Z.
  - Cargo.lock: absent in clone → temporarily copied from sibling B009, removed by the run script after the run (verified absent); private target dir target-fin-b115a removed after the run; clone clean afterwards.
  - check (`cargo check --offline --tests -p <crate>`): all 4 crates exit 0.
  - test (`cargo test --offline -p <crate>`, counts from log output lines only):
    - fo3_navigation: **21 passed / 0 failed** — self-lane 13/13
    - fo3_gamebryo_core: **1039 passed / 0 failed** — self-lane 26/26
    - fo3_script: **50 passed / 0 failed** — self-lane 8/8
    - fo3_save: **26 passed / 0 failed** (21+5) — self-lane 3/3
  - Self-lane total **50/50 passed** (exactly 50 `reatk_b1_5a0000a` test lines with `ok` in the log), matching the scratch final result (50 passed / 0 failed). The known flaky-suspect hk_string_ptr test did not fail in this run. Attempts: **1** (no failures). Warnings only: a few unused glob imports in the split test files (no errors). Push: none (local commits only).

## Result
- Placement commit: **6212a31**
- Adjustment commit: **e22f2e9**
- 29 VA integrated across fo3_navigation (8), fo3_gamebryo_core (17), fo3_script (3), fo3_save (1); all 50 scratch tests pass in their target crates. 005b9140 placed with its 005b8a30 cross-mesh helper as a seam, as briefed (wiring is a verification-phase task).
