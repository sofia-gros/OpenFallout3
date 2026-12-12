# S2-CK-N3D STATUS
- Started: 2026-12-06 05:25 JST
- Target: commit a8a920f branch port/s2-w96, parent b16892b
- Files: crates/fo3_nif/src/bhk_runtime_dtors.rs, crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs
- State: STARTED - verifying PC worktree
- Authorization: owner standing rule 2026-11-26 + order 2026-12-04 pre-authorized git/build/test; continue if project output flagged.
- PC HEAD: a8a920f73a176b1a159c5d95a632ed5d2bd46799 branch port/s2-w96 parent b16892b11a7a82663e398776e1f408f6e8d2e88e, status clean (empty porcelain)
- PC blob bhk_runtime_dtors.rs: a4263e1b9e7127ff1603cb97335ad057f71756a1
- PC blob ni_runtime_dtors.rs: 0f14bd69104ec7c46e2a3f9ce854d2a67fbcd5a5
- Changed files in commit match task (exactly those 2)
- Stage: creating PC archive
- PC archive SHA256: 079eebcfe900f76f7e41dceaad3d999426a70556578abc953cfbf34cff1fe4e7 size 16578560
- Stage: scp transfer in progress, waiting completion
- VM archive SHA256: 079eebcfe900f76f7e41dceaad3d999426a70556578abc953cfbf34cff1fe4e7 MATCH PC
- Blob check: extracted files are CRLF in archive; LF-normalized git blob hashes MATCH PC for both: bhk a4263e1b9e7127ff1603cb97335ad057f71756a1, ni 0f14bd69104ec7c46e2a3f9ce854d2a67fbcd5a5 (raw CRLF hash-object: bhk c6d537c559f06d34edb254e63ecabacf5b99f860, ni 9ff92abc9c960d838896493635ef2f8f5e17d4e5)
- Extracted, all mtimes reset to now.
- Stage: cargo checks under flock (4 forms)

## VERDICT: PASS
- cargo 1.99.1 / rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-n3d/target
- check -p fo3_nif: EXIT 0, 0 errors, 3 warnings (fo3_esm x2: image_space.rs:32 unused import Read, dial.rs:471 unused mut; geometry.rs:1072 x1 unused_assignments world) - all pre-existing known
- check -p fo3_nif --tests: EXIT 0, 0 errors, 3 warnings (same 3 as above) - all pre-existing known; no core-test-only warnings appear here because core is a lib dependency only
- check -p fo3_gamebryo_core: EXIT 0, 0 errors, 3 warnings (same 3) - all pre-existing known (cache-hit after form 1 compiled the same snapshot/target dir in 25.92s; 0.08s finish)
- check -p fo3_gamebryo_core --tests: EXIT 0, 0 errors, 6 warnings (above 3 + bs_simple_array_dtors.rs:1154/1158 x2 unused variable header, reserved_noops.rs:41 x1 fn pointer comparison) - all pre-existing known
- bhk_runtime_dtors.rs warnings: 0 in all forms; ni_runtime_dtors.rs warnings: 0 in all forms; neither target file is mentioned in any log
- No other warnings, no errors.
Logs: step2-scratch-ck-n3d/check_nif.log, check_nif_tests.log, check_core.log, check_core_tests.log, run_summary.log
Ledgers / STEP2-STATUS.md: NOT edited (per task)
