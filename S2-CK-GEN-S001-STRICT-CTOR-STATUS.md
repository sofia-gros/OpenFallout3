# S2-CK-GEN-S001-STRICT-CTOR — VM cargo-check pre-check

- Lane: S2-CK-GEN-S001-STRICT-CTOR
- Target commit: d4b9d74bc7a62b799da742ecbf34515bf8fdfc62 (branch port/s2-w27)
- PC source tree: A:\Project\openfo3-s2-w27
- VM scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-strict-ctor/
- Check: `cargo check -p fo3_gamebryo_core` under flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR
- Started: 2026-12-05 16:51 JST (status written within first minutes)

## Stages
- [x] Status file created (early report)
- [x] PC git archive of d4b9d74 → single tar (10,455,040 bytes, PC SHA-256 7A5F56B5076B6E01D6C1D81875ECC74F32C16C54FA1E536EDD85677C93019DDE)
- [x] scp tar to VM scratch + SHA-256 verify + wait for full transfer (VM SHA-256 7a5f56b5076b6e01d6c1d81875ecc74f32c16c54fa1e536edd85677c93019dde == PC, size 10,455,040)
- [x] Extract (plain tar -xf succeeded, no truncation)
- [x] Blob identity PROVEN: extracted extra_data.rs (157,299 raw bytes, 3,235 CRLF) LF-normalized git-blob SHA-1 = e5b069c9684c08f5786e946396271b18bab46ba0 == PC `git rev-parse d4b9d74:crates/fo3_gamebryo_core/src/extra_data.rs` = e5b069c9684c08f5786e946396271b18bab46ba0
- [x] cargo check run — exit 0, 16.41s compile (flock, CARGO_BUILD_JOBS=2, private target dir, cargo/rustc 1.99.1)
- [x] Verdict: **PASS**

## Result
- cargo check -p fo3_gamebryo_core: **exit code 0**
- Warnings: **0 total** (no 'warning' text anywhere in log; 0 in changed file extra_data.rs, as expected)
- Errors: 0
- Blob identity: **PROVEN** — LF-normalized git-blob SHA-1 of extracted extra_data.rs = e5b069c9684c08f5786e946396271b18bab46ba0 == git blob of d4b9d74 for that path (from PC git rev-parse)
- Tar integrity: SHA-256 VM == PC (7a5f56b5076b6e01d6c1d81875ecc74f32c16c54fa1e536edd85677c93019dde), 10,455,040 bytes
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-strict-ctor/cargo-check.log
- No code changes, no flips, no pushes. PASS.

## Notes
- Owner pre-authorization noted (2026-11-26 standing + 2026-12-04 23:33): git/build/test on project worktrees pre-authorized; local only, no pushes. Execution-risk flags on project's own output: note and continue.
- VM toolchain: rustup toolchain 1.99.1-x86_64-unknown-linux-gnu present at ~/.rustup/toolchains/; ~/.cargo/bin shims absent — will put toolchain bin on PATH.
