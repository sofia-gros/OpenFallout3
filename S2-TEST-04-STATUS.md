# S2-TEST-04 STATUS — test-leg finisher for RA-50 (b010_shader)

Started: 2026-12-07 18:21 JST. Role: test-leg finisher lane TEST-04 (precedents TEST-01/02/03). Owner approval on record: 2026-12-07 14:57 「進めてよい」 — running this project's own scoped tests in its own clones is pre-authorized. Do NOT stop for an execution-risk notice on this project's own test output; record it and continue.

Task: In the existing clone prepared by RA-50, run ONE scoped test suite and report the measured result only. No code changes, no commits, no verdicts.

- Clone (from S2-RA-50-STATUS.md): ~/workspace/openfallout3/ra-50/clone
- Commit: ead1bfa (branch nextwave-b010-draft, vv-34 lineage)
- Command: cargo test -p fo3_gamebryo_core b010_shader
- VM cargo discipline: PATH=/home/hatch/workspace/.cargo/bin:$PATH, RUSTUP_HOME=/home/hatch/workspace/.rustup, CARGO_HOME=/home/hatch/workspace/.cargo; flock -w 1800 ~/workspace/.cargo-build.lock; CARGO_BUILD_JOBS=2; CARGO_TARGET_DIR=~/workspace/openfallout3/ra-50/target-test04 (private, deleted after run)

Context: RA-50 judged bsdistanttreeshader.cpp rows 00b382c0 and 00b38ba0 PASS on element comparison; this independent test leg completes those rows' flip conditions. Third row 00b38710 remains a hold pending INV-08 — no merge follows from this alone.

## Run log
- Clone verified before run: ~/workspace/openfallout3/ra-50/clone at ead1bfa, working tree clean.
- Run executed 2026-12-07 ~18:22–18:27 JST with the exact discipline above (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/ra-50/target-test04). Full output tee'd to ~/workspace/openfallout3/test04-run.log. Cargo exit code: 0 (EXIT_PIPESTATUS=0).
- No execution-risk block encountered by this lane; the run completed normally.
- Private target dir DELETED after the run (verified: path no longer exists). Clone working tree verified clean afterwards, still at ead1bfa. No files edited, no commits made.

## RESULT (measured, verbatim from cargo output)
```
running 10 tests
test b010_shader_b::tests::alpha_boundary_resets_work ... ok
test b010_shader_b::tests::blood_key_and_record_cap ... ok
test b010_shader_b::tests::lighting_absent_inputs_leave_state_untouched ... ok
test b010_shader_b::tests::distant_tree_program_codes ... ok
test b010_shader_b::tests::lighting_fog_and_light_paths ... ok
test b010_shader_b::tests::lighting_normalise_below_threshold_zeroes_direction ... ok
test b010_shader_b::tests::lighting_mode15_uses_default_for_ambient_pair ... ok
test b010_shader_b::tests::particle_fill_literals ... ok
test b010_shader_b::tests::particle_max_cache_first_call_wins ... ok
test b010_shader_b::tests::pass_list_rules ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1036 filtered out; finished in 0.00s
```
- **Tests run: 10 / passed: 10 / failed: 0** (1036 filtered out by the `b010_shader` filter). Build warnings only (pre-existing, unrelated: unused imports/mut, function-pointer comparisons); no failures, no failure output to quote.
- This completes the test leg RA-50 could not run, for rows 00b382c0 and 00b38ba0 (their tests `distant_tree_program_codes`, `particle_fill_literals`, `particle_max_cache_first_call_wins` are among the 10 passing). No verdicts issued by this lane — measured result only. Row 00b38710 remains a hold pending INV-08; no merge follows from this alone.

Finished: 2026-12-07 18:27 JST.
