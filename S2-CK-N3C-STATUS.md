# S2-CK-N3C compile check
Target: b16892b11a7a82663e398776e1f408f6e8d2e88e branch port/s2-w93 base 83c95e9
Changed: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs
Stage: started 2026-12-06, creating PC archive
PC blob hash ni_runtime_dtors.rs: a10e8dc8e612bf3ccb36844f9f8291916a1b36fe
PC archive SHA256: 0d0b68578d20cd570c0dac3c698c0a2584db683e7c447f058cda252add174f78 size 16496640
Stage: scp transfer in progress, waiting completion
VM archive SHA256: 0d0b68578d20cd570c0dac3c698c0a2584db683e7c447f058cda252add174f78 MATCH PC
Blob LF-normalized: a10e8dc8e612bf3ccb36844f9f8291916a1b36fe MATCH PC git object
Extracted, all mtimes reset to now.
Stage: cargo checks under flock

## VERDICT: PASS
- cargo 1.99.1 / rustc 1.99.1, flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch
- check -p fo3_gamebryo_core: EXIT 0, 0 errors, 3 warnings (fo3_esm x2: image_space.rs unused import Read, dial.rs unused mut; geometry.rs x1 unused_assignments world) - all pre-existing known
- check -p fo3_gamebryo_core --tests: EXIT 0, 0 errors, 6 warnings (above 3 + bs_simple_array_dtors.rs x2 unused header at 1154/1158, reserved_noops.rs x1 fn pointer comparison) - all pre-existing known
- ni_runtime_dtors.rs warnings: 0 in both; file not mentioned in either log
- No other warnings.
Logs: step2-scratch-ck-n3c/check1.log, check2.log
