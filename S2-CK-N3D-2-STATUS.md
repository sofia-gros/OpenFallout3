# S2-CK-N3D-2 STATUS
Target: commit 017d71f112719e3d24727b529afe70a0895c2018 branch port/s2-w96
PC worktree: A:\Project\openfo3-s2-w96
Started: 2026-12-06 05:32 JST
State: STARTED - verifying PC HEAD/clean
- PC HEAD: 017d71f112719e3d24727b529afe70a0895c2018 branch port/s2-w96, status clean (empty porcelain)
- PC parent/log: 017d71f on top of a8a920f; HEAD commit touches only crates/fo3_nif/src/bhk_runtime_dtors.rs (+28)
- PC blob bhk_runtime_dtors.rs: b19d05bbb467a211edac3a2113609ccfcbea5790
- PC blob ni_runtime_dtors.rs: 0f14bd69104ec7c46e2a3f9ce854d2a67fbcd5a5 (identical to a8a920f, as required)
- Stage: creating PC archive
- PC archive SHA256: 8e8f35be0f29f0136bc01774f366ffbd61ee15e52f84364b68375a0fa483c818 size 16578560
- Stage: scp transfer in progress, waiting completion
- VM archive SHA256: 8e8f35be0f29f0136bc01774f366ffbd61ee15e52f84364b68375a0fa483c818 MATCH PC
- Blob check: extracted files are CRLF in archive; LF-normalized git blob hashes MATCH PC for both: bhk b19d05bbb467a211edac3a2113609ccfcbea5790, ni 0f14bd69104ec7c46e2a3f9ce854d2a67fbcd5a5 (raw CRLF hash-object: bhk 28dbfc1e5ac1e2c0220cb37907856480180e9a67, ni 9ff92abc9c960d838896493635ef2f8f5e17d4e5)
- Extracted, all mtimes reset to now.
- Stage: cargo checks under flock (4 forms)

## VERDICT: PASS
- cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-n3d-2/target
- check -p fo3_nif: EXIT 0, 0 errors, 3 warnings (fo3_esm x2: image_space.rs:32 unused import Read, dial.rs:471 unused mut; geometry.rs:1072 x1 unused_assignments world) - all pre-existing known
- check -p fo3_nif --tests: EXIT 0, 0 errors, 3 warnings (same 3) - all pre-existing known
- check -p fo3_gamebryo_core: EXIT 0, 0 errors, 3 warnings (same 3) - all pre-existing known
- check -p fo3_gamebryo_core --tests: EXIT 0, 0 errors, 6 warnings (above 3 + bs_simple_array_dtors.rs:1154/1158 x2 unused variable header, reserved_noops.rs:41 x1 fn pointer comparison) - all pre-existing known
- bhk_runtime_dtors.rs warnings: 0 in all forms; ni_runtime_dtors.rs warnings: 0 in all forms; neither target file is mentioned in any log
- No other warnings, no errors.
Logs: step2-scratch-ck-n3d-2/check_nif.log, check_nif_tests.log, check_core.log, check_core_tests.log, run_summary.log
Ledgers / STEP2-STATUS.md: NOT edited (per task)
