# S2-REATK-B1-13A STATUS (lane B1-13a, f3blk_00600000, body_lines <= 150 band)

- Owner pre-approval: standing (2026-11-26 / 2026-12-06) — git/build/test on project worktrees pre-approved; never stop on execution-risk notices.
- Target extraction (measured): parent named_holds.tsv rows with body_lines <= 150 = **42** (targets.tsv in scratch). Parent drafted.tsv = 22 VA; overlap with the 42 = **0** (comm-12 count 0, measured).
- bodies/ reused from parent scratch; no re-fetch.
- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-600000a/ (no /tmp work files).
- Modules: band_a..band_h (band_f split into band_f + band_h for the 400-line rule), tests_a..tests_h.
- Derivation table written BEFORE first test run: MAPPING.md (self-verified from the table alone).
- Identifier grep on all self-written .rs: FUN_/DAT_/Cls_/GlobalObjectO2/lowercase fun_/dat_ = **0 hits** (comments included; only hex-address evidence comments of the form "canon 0x..." exist, which are evidence, not identifiers).
- Module sizes (lines): band_a 356, band_b 284, band_c 280, band_d 349, band_e 357, band_f 268, band_g 395, band_h 197 — all <= 400.

## Cargo runs (single flock acquisition each; log: flock.log)
- Run 1 (Window 121 checkpoint, after first module group): waited ~156 s for the lock (requested epoch 1796576304, acquired 1796576460). check_exit=101 — 5 type errors (NavNode Copy derive, Sphere Clone, fade_reset lifetimes) collected and fixed in one batch.
- Run 2: check_exit=101 — 11 errors, all in test/band_g code written after run 1 (HermitePoint Debug derive, `check` closure mut). Fixed in one batch.
- Run 3: check2_exit=0; cargo test: **42 tests run, 40 passed, 2 failed** (test.log).
- Run 4 (re-acquisition 1 of 1): both failures were test-side transcription errors, fixed from the canon constants in MAPPING.md (0x1771 = 6001 decimal, not 6129; hotkey log index off by two). No production code changed. Result: **42 passed, 0 failed** (test2.log).
- Run 5 (after band_f/band_h split): **42 passed, 0 failed** (test3.log). Private CARGO_TARGET_DIR (target_priv) deleted afterwards.
- Re-derivation tally: type-error fixes 2 batches (runs 1-2, before any test execution); test-expectation-driven fixes 1 batch (run 4: 2 assertions, both my own transcription slips re-derived from canon constants — hex conversion and log indexing — not from code output). Two further pre-run self-corrections while writing tests (0xfcc = 4044; detour drain count) never reached a test run.
- flock total wait: run 1 ~156 s; runs 2-5 acquired immediately or near-immediately per flock.log timestamps.

## Resume point
- [x] targets extracted (42), overlap 0 verified
- [x] all 42 canon bodies read
- [x] MAPPING.md derivation table + self-verification
- [x] PLACEMENT.md (BASE crates verified by listing)
- [x] modules band_a..band_h + tests, all <= 400 lines
- [x] Window 121 checkpoint check executed
- [x] full cargo test green: 42/42 (log-line evidence, test3.log)
- [x] drafted.tsv written (42 VA + header)
- [x] identifier grep 0

## Seams / hand-off notes
- Every unidentified callee/global is a named closure seam; no values invented. Cross-band canon references are seams: band_c fade_reset -> refresh seam (canon 0x0061aef0, drafted in band_g); band_e query setup -> run_search seam (canon 0x0060f3a0, drafted in band_e itself as search_step — wire them at integration); band_d terrain_update -> node_refresh / reload A / reload B seams (canon 0x00611670 band_f, 0x00610de0 band_d, 0x00610f70 band_c) and node_teardown (canon 0x00611190 band_b).
- 0x0060c2b0: side-record `previous` is the packet last in the list BEFORE this packet is appended (canon appends at the end); empty list would be canon UB — modelled as None.
- 0x0060d9f0: entries length 0 would underflow canon's unsigned GetSize()-1 (UB); model requires >= 1 entry pair. Sphere-inside scan compares in double (float Distance2 promoted).
- 0x0060d6e0: flag byte for a node whose parent load fails keeps its constructed value (model: 0); canon BoolArray allocation contents are the seam's responsibility. Division by total == 0 stays f32 arithmetic as in canon.
- 0x006197c0 Step4: canon derefs the global state unconditionally for flag=0; the model only reaches Step4 when state is Some+enabled (earlier return), so no UB case arises.
- 0x0061e5b0: elapsed uses wrapping u32 subtraction then cast to f32, as canon.
- 0x00616490: centre/corner computed in double then cast to f32 (canon promotion via the 4096.0 literal); children are produced through a factory seam — at integration the factory is this same constructor applied recursively.
- 0x0060f660: A-owner getter is evaluated the canon number of times in the observable branches (condition + value); guard ctor/dtor are seams bracketing each processed reference.
- UB recorded, not reproduced: 0x0060c2b0 empty packet list back(); 0x0060d9f0 empty entry list; 0x00605d50 negative t cast (inputs modelled >= 0).
