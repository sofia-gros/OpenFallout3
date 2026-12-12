# S2-CK-N3A STATUS (compile check) — DONE
- Lane: S2-CK-N3A, VM-side only
- Target commit: 36905dfb1f9c90d0d4381869347e4d5f590c6bce (branch port/s2-w94, PC worktree A:\Project\openfo3-s2-w94; base 83c95e9)
- Changed file: crates/fo3_nif/src/bhk_runtime_dtors.rs only
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-n3a/
- Started: 2026-12-06 05:06 JST

## Hashes
- PC HEAD verified = 36905dfb1f9c90d0d4381869347e4d5f590c6bce, git status clean
- PC archive: A:\tmp\s2-ck-n3a.tar, 16517120 bytes
- Archive SHA256 PC: 62134033ef71aeb5b95bef2c55adc3c09790a9b840dcd00b8f095e6caf3b96a5
- Archive SHA256 VM: 62134033ef71aeb5b95bef2c55adc3c09790a9b840dcd00b8f095e6caf3b96a5 — MATCH, scp exit 0 (transfer completed before extraction)
- PC git blob bhk_runtime_dtors.rs: 5507b65972122d80dfa81b21104eaf09da781180
- VM LF-normalized blob: 5507b65972122d80dfa81b21104eaf09da781180 — MATCH
- Extracted to step2-scratch-ck-n3a/tree/, all mtimes reset to now before building

## Checks
Toolchain: cargo 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch (removed after, was 182M)
- cargo check -p fo3_nif: EXIT 0, 0 errors, 3 actual warning diagnostics (5 warning: lines incl. 2 cargo summary lines): fo3_esm x2 (image_space.rs:32 unused import Read, dial.rs:471 unused mut) + geometry.rs:1072 x1 unused_assignments world — all known pre-existing. bhk_runtime_dtors.rs warnings: 0, file not mentioned. Log: step2-scratch-ck-n3a/check1.log (27.35s)
- cargo check -p fo3_nif --tests: EXIT 0, 0 errors, 3 actual warning diagnostics (same set as above). bhk_runtime_dtors.rs warnings: 0, file not mentioned. No other warnings. Log: step2-scratch-ck-n3a/check2.log (3.42s)

## VERDICT: PASS
Archive + blob hashes match, both check forms exit 0, no new warnings attributable to bhk_runtime_dtors.rs.
