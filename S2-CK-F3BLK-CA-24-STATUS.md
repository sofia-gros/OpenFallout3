# S2-CK-F3BLK-CA-24 — VM cargo check (fo3_ui, CA-24 slice)

- Commit under test: `78def22fcc7241c222d90546d52397590f439b51`
- PC worktree: A:\Project\openfo3-s2-w05
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca-24/
- Expected: cargo check PASS; cargo test 89 passed / 0 failed (baseline parent 139738d = 87/0, +2 CA-24)
- Stage: STARTED 2026-12-05 10:01 JST — status file created early (Improvement #22)
- Stage: TRANSFER DONE — PC git archive of named commit (PC rev-parse confirmed 78def22fcc7241c222d90546d52397590f439b51); tar SHA-256 6108c0c15f1dbae1a97ab413a80157d51f55f0c3c7ffdde2055bdf2a875373d4 and size 10,414,080 bytes match on both sides; extracted 377 files via tarfile.next()+extractfile() with per-member length checks, all OK
- Stage: DONE 2026-12-05 — all stages complete
- CHECK-PASS: `cargo check -p fo3_ui` exit 0 (23.93s; only pre-existing fo3_esm warnings: unused import, unused mut)
- TEST-PASS: `cargo test -p fo3_ui` exit 0 — **89 passed / 0 failed** total (lib 86 + golden_formulas 1 + golden_real_data 2; doc-tests 0). Matches expected 89/0 (baseline 87/0 at parent 139738d, +2 CA-24). NOT 87 — no stale-binary signature.
- Commit verified: PC `git rev-parse 78def22fcc7241c222d90546d52397590f439b51` returned the full hash; archive SHA-256/size verified both sides (see transfer line above).
- Toolchain: VM cargo/rustc 1.99.1 (rustup toolchain dir on PATH), flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.
- No ledger edits, no code edits, no PC builds performed.
