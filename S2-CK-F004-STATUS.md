# S2-CK-F004 status — VM cargo-check of registered_float_settings (a83ed73, w02)

Lane: S2-CK-F004 (VM-side only; NO PC builds/tests, NO ledger flips).
Target: commit a83ed73 on A:\Project\openfo3-s2-w02 (branch port/s2-w02) — registered_float_settings.rs integrated into fo3_ui (422 statics). Archive the NAMED commit regardless of current HEAD.
Started 2026-12-05 07:52 JST.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route (proven route)
1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   - `git rev-parse a83ed73` = a83ed738745ab41cf186efff9b8712ce86ee1d3b
   - `git log -1 --oneline a83ed73` = "a83ed73 STEP2 S2-W3-F004: add registered float settings family (f004_0, 422 rows, fo3_ui)"
   - Current HEAD also a83ed73 on branch port/s2-w02 (named commit archived regardless).
   - `git archive --format=tar -o A:\tmp\s2-archive-ck-f004.tar a83ed73`
   - PC tar: 10,332,160 bytes; PC SHA-256 (certutil): 57fef61f691d536b13276fe09f00302d450e0e59dae3e45e39a0f5397c80a77f
2. scp that ONE named file (options inline and quoted, never in a shell variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-f004/s2-archive-ck-f004.tar
   - scp exit 0, transfer waited to completion before extracting.
   - VM size: 10,332,160 bytes; VM SHA-256: 57fef61f691d536b13276fe09f00302d450e0e59dae3e45e39a0f5397c80a77f — matches PC exactly.
3. Extracted on VM to ~/workspace/openfallout3/step2-scratch-ck-f004/tree/
   - Spot check: crates/fo3_ui/src/registered_float_settings.rs present (4,411 lines); crates/fo3_ui/src/lib.rs:63 `pub mod registered_float_settings;`

## Commands (all under flock)
```
cd ~/workspace/openfallout3/step2-scratch-ck-f004/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/workspace/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-f004/target \
  bash -c 'cargo check -p fo3_ui; cargo test -p fo3_ui registered_float_settings; cargo test -p fo3_ui'
```
Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Results
- **cargo check -p fo3_ui: PASS, exit 0.** Errors: 0. Warnings: 2 distinct, both pre-existing in fo3_esm dependency (unused import `Read` at crates/fo3_esm/src/records/image_space.rs:32; variable does not need to be mutable at crates/fo3_esm/src/records/dial.rs:471; summary line `warning: fo3_esm (lib) generated 2 warnings`). **0 warnings in the new registered_float_settings module / fo3_ui.** Log: step2-scratch-ck-f004/cargo-check.log (Finished dev profile in 29.88s).
- **cargo test -p fo3_ui registered_float_settings: PASS, exit 0 — 3 passed / 0 failed** (33 filtered out in lib suite; other suites 0 passed with 1 and 2 filtered out respectively). Tests: census_counts_match_canon, spot_values_match_canon_bits, registration_routes_to_each_registry — all ok. Matches implementation claim 3/0. Log: step2-scratch-ck-f004/cargo-test-filtered.log
- **cargo test -p fo3_ui (full crate): PASS, exit 0 — 39 passed / 0 failed total** (36 lib + 1 + 2 + 0 doc/other suites; 0 ignored). Actuals reported as-is for w02 base lineage, no baseline forced. Log: step2-scratch-ck-f004/cargo-test-full.log

## Verdict
**CHECK-PASS** — commit a83ed73 type-checks and all fo3_ui tests pass on VM. No error text to report (0 errors). No ledger flips by this lane. No tool result was flagged during this lane.

## Cleanup
- Private target dir (286M) removed after runs. Kept in scratch: s2-archive-ck-f004.tar, cargo-check.log, cargo-test-filtered.log, cargo-test-full.log, extracted tree/.
