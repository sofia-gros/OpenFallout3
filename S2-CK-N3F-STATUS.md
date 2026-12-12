# S2-CK-N3F compile check
Target: f0f226f23c32a69dfcb6bbaff8bf4af278d27c04 branch port/s2-w98 parent 83c95e9
Changed: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs only
Stage: started 2026-12-06, PC verified HEAD==f0f226f clean, parent 83c95e9ee2dae5d97f978eba6fa0032d4151d62b
PC blob hash ni_runtime_dtors.rs: 7208f9083061c7fdd3e163107086e313c1a81775
PC archive SHA256: dfff5d587079fd4b8071836448b02b0898fee0650a43e4d5107d5cb612e9a35a size 16486400
VM archive SHA256: dfff5d587079fd4b8071836448b02b0898fee0650a43e4d5107d5cb612e9a35a MATCH PC
Blob LF-normalized: 7208f9083061c7fdd3e163107086e313c1a81775 MATCH PC git object (raw extracted file has CRLF, raw hash 26b63065fac5a5566ae66ce4b48803408c091fe1)
Extracted, all mtimes reset to now.
Stage: cargo checks complete

## VERDICT: PASS
- cargo 1.99.1 / rustc 1.99.1, flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch
- check -p fo3_gamebryo_core: EXIT 0, 0 errors, 3 warnings (fo3_esm x2: image_space.rs:32 unused import Read, dial.rs:471 unused mut; geometry.rs:1072 x1 unused_assignments world) - all pre-existing known
- check -p fo3_gamebryo_core --tests: EXIT 0, 0 errors, 6 warnings (above 3 + bs_simple_array_dtors.rs:1154/1158 x2 unused header, reserved_noops.rs:41 x1 fn pointer comparison) - all pre-existing known
- ni_runtime_dtors.rs warnings: 0 in both; file not mentioned in either log
- No other warnings.
Logs: step2-scratch-ck-n3f/check1.log, check2.log
