# S2-CK-S003-NEXT23 — VM cargo check/test pre-check

- Lane: S2-CK-S003-NEXT23 (VM)
- Target commit: 96e656f156dae3e2d8d3db99bc2051fad693c582
- Source worktree (PC): A:\Project\openfo3-s2-w01
- Scope: fo3_esm, NEXT23 cast_components
- Expected: check PASS; lib 231/0, integration 37/0, total 268/0 (parent 63596b7 baseline 222/37/259; +9 new lib tests)

## Stages
- [done] Stage 1: git archive on PC of named commit -> single tar (PC HEAD verified = 96e656f156dae3e2d8d3db99bc2051fad693c582)
- [done] Stage 2: scp tar to VM scratch — size 10741760 bytes, SHA-256 238a71a39ed1c47ba561f5a6082272aa367e20b57b09c22fa6a2941733bc7807 — MATCHES PC values
- [done] Stage 3: extract via Python tarfile.next()+extractfile() — 405 files, 0 per-member length mismatches
- [done] Stage 4: cargo check -p fo3_esm — PASS (exit 0, 28.16s, 2 warnings only: unused import in image_space.rs, unused mut in dial.rs)
- [done] Stage 5: cargo test -p fo3_esm — PASS (exit 0)
- [done] Stage 6: final verdict

## Results
- Commit verified: PC worktree HEAD = 96e656f156dae3e2d8d3db99bc2051fad693c582; tar SHA-256 and size match PC-side values exactly.
- CHECK-PASS
- Lib tests: **231 passed / 0 failed** (expected 231/0 — NOT the stale-binary 222 signature)
- Integration tests: **37 passed / 0 failed** (suites: 9+1+6+8+5+6+2 = 37; plus one 0-test suite)
- Total: **268 passed / 0 failed** — matches expected 268/0 exactly (parent baseline 259 + 9 new lib tests)
- Toolchain: VM cargo/rustc 1.99.1 (rustup toolchain dir on PATH), flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.
- No ledger edits, no code edits, no PC builds performed by this lane.
