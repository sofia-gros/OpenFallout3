# S2-CK-TESOBJREFR-FIX-DEBUGSTR STATUS

- Lane: VM-side cargo-check for commit eadebd7 (branch port/s2-w23, worktree A:\Project\openfo3-s2-w23 on PC)
- Started: 2026-12-05 20:17 JST
- PC HEAD verified: eadebd7077d4ba6c07088783625fd4bca036f43d on port/s2-w23, clean
- Archive SHA-256 PC=VM: 437c7d78a28124cbdbbdd32c7460d5c3c97435105b3648d80fd2535af86f08c7 (9,973,760 bytes)
- Extracted: 378 files via Python tarfile per-member chunked reads
- Blob refr_runtime.rs: extracted git hash-object = 70d53979c4c168f2622e17de9c93df0501c138f7 == PC git rev-parse eadebd7:crates/fo3_physics/src/refr_runtime.rs (no CRLF). Note: PC PowerShell `git show | git hash-object --stdin` gave a2fabc72... due to pipeline transcoding; rev-parse tree blob is canonical and matches.
- Stage: DONE
- Package: fo3_physics (cargo check -p fo3_physics)
- Result: PASS — exit 0, 0 warnings, finished in 2m15s (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, cargo/rustc 1.99.1)
- Log: ~/workspace/openfallout3/step2-scratch-ck-tesobjrefr-fix/cargo-check.log
