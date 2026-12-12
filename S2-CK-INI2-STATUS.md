# S2-CK-INI2 — Clean-check of INI2 snapshot — STATUS
Lane: S2-CK-INI2 | Subject: INI2 commit 8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f (port/s2-w120)
File under check: crates/fo3_ui/src/setting_collection.rs
Expected committed sha256: begins 15b37b8f, ends e638477 (full per RA-INI2: 15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477)
Started: 2026-12-06 08:30 JST

## Plan
1. On PC (windowless ssh, light git only): git -c core.autocrlf=false archive --format=tar (uncompressed tar, raw-blob form — autocrlf CRLF artifact per CK-TJ) from A:\Project\openfo3-s2-w120 @8cd9ea5, transfer to VM, record SHA-256.
2. Extract on VM; verify extracted file count == git ls-tree -r count; verify setting_collection.rs byte-identical to committed blob.
3. Reset ALL extracted files' mtimes to NOW, build on VM under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, rustup 1.99.1: cargo test -p fo3_ui. Expect 453 passed / 0 failed, zero warnings in setting_collection.rs. NOTE arbitrated exception: the two hk_string_ptr tests in this base are OLD versions, known to fail on VM for literal-alignment parity (GD-CK-ARB, CK-TJ). If exactly those two fail, report precisely as "met except the arbitrated environment-dependent pair".
4. Verdict with measured values. No code/ledger/STEP2 edits.

## Progress
- 08:30 JST: lane started; read RA-INI2 (PASS 107/107, impl fo3_ui 453/0 on PC, 0 warnings in touched file).
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ini2/
- PC: HEAD == 8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f; git ls-tree -r count = 481; blob id for setting_collection.rs = 6524932fa4214e60441c392632a6d3bb224cf118.
- PC archive form: `git -c core.autocrlf=false archive --format=tar` (uncompressed tar, raw-blob form, stated per brief / CK-TJ autocrlf artifact). PC SHA-256 (certutil) = 4b4d9a37af62242ff22b6f290af5c9c4c5cf9cf88d10faf2977f7ee0b8f5ea95, 17,868,800 B.
- PC committed blob content (git show > file, certutil): SHA-256 = 15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477, 1,213,157 B — matches RA-INI2 audited hash exactly.
- Transfer (scp, options inline+quoted, explicit paths only): VM archive SHA-256 == PC (4b4d9a37..., 17,868,800 B) ✓; VM blob copy SHA-256 == 15b37b8f...e638477 ✓.
- Note: one extraction attempt during the still-running scp transfer read a partial tar and reported EOF; after transfer completion, re-extraction was clean. Transfer artifact of this lane, not a snapshot/archive defect (final VM hash == PC hash).
- Extraction (clean): 481 files == git ls-tree -r count 481 ✓ (tar entries total 545 incl. 64 dirs; non-dir 481). setting_collection.rs = 1,213,157 B, sha256 15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477, cmp byte-identical to committed blob file ✓✓.
- All 481 extracted files' mtimes reset to NOW (find -exec touch {} +; verified 481 files newer than 5 min before build).

## Build on VM (extract, mtimes reset to NOW, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ini2/target-ck-ini2, rustc/cargo 1.99.1)
Log: step2-scratch-ck-ini2/cargo-test-nofailfast.log (`cargo test -p fo3_ui --no-fail-fast`; exit 0 — with zero failures, fail-fast behaviour is moot).
- lib suite: 450 passed / 0 failed
- golden_formulas: 1 passed / 0 failed
- golden_real_data: 2 passed / 0 failed
- doc-tests: 0 passed / 0 failed
- TOTAL measured on VM = 453 passed / 0 failed — EXACTLY the expected 453/0 ✓✓
- The arbitrated hk_string_ptr pair: BOTH PASSED in this run (hk_string_ptr::tests::assign_stores_the_exact_pointer ok; hk_string_ptr::tests::reassign_replaces_the_stored_pointer ok; all 8 hk_string_ptr tests ok). The known VM literal-alignment parity failure did NOT occur in this binary layout, so no exception needs to be invoked — the criterion is met outright, not "met except the pair".
- Warnings: ZERO in setting_collection.rs (0 mentions of the file path in the log; no warning attributable to it) ✓. The only warnings in the run are pre-existing other-crate ones: fo3_bsa lib 1 warning (crates/fo3_bsa/src/hash.rs:64), fo3_esm lib 2 warnings (crates/fo3_esm/src/records/image_space.rs:32, dial.rs:471). No fo3_ui warnings at all.

## VERDICT: PASS — all criteria met outright
- Archive: form = `git -c core.autocrlf=false archive --format=tar` (uncompressed tar, raw-blob form) of 8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f from A:\Project\openfo3-s2-w120 (port/s2-w120); SHA-256 = 4b4d9a37af62242ff22b6f290af5c9c4c5cf9cf88d10faf2977f7ee0b8f5ea95 (17,868,800 B), PC certutil == VM sha256sum ✓.
- Byte-identity: PASS — 481/481 extracted files == git ls-tree -r count 481; setting_collection.rs sha256 15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477 (1,213,157 B), cmp-identical to the committed blob (blob id 6524932fa4214e60441c392632a6d3bb224cf118), exactly what RA-INI2 audited ✓.
- Test counts: PASS outright — VM measured 453 passed / 0 failed (450 lib + 1 golden_formulas + 2 golden_real_data + 0 doc), matching the PC impl record 453/0; the arbitrated hk_string_ptr pair passed this time, so no exception was needed.
- Zero warnings in touched file: PASS.
No implementation, ledger, or STEP2-STATUS.md edits were made. Scratch only under step2-scratch-ck-ini2/.
