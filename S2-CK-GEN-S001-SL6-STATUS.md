# S2-CK-GEN-S001-SL6 — cargo check lane STATUS

- Lane: S2-CK-GEN-S001-SL6 (VM cargo-check)
- Started: 2026-12-05T08:55:02Z (17:55 JST)
- Scope: verify commit a865b3e on PC worktree A:\Project\openfo3-s2-w27 (branch port/s2-w27, parent 78f77cd) — GEN-S001-SL6-IMPL: +459 lines in crates/fo3_gamebryo_core/src/extra_data.rs (8 keyed/triple rows + 9 new tests)
- Code changes: none (check only, no flips)
- PC failures: 0 / 3

## Verdict: PASS

## Evidence

### 1. PC HEAD confirmation
- Worktree: `A:\Project\openfo3-s2-w27`
- Branch: `port/s2-w27`
- Full HEAD: `a865b3e559a3c765a0312000a43b6a377ac6c05c`
- Parent: `78f77cd431f4e33664d8b48da2d732e177860873` (matches expected parent 78f77cd)
- Subject: `S001 SL-6: keyed flag lists and type-15 triple windows (8 rows) in fo3_gamebryo_core::extra_data`
- `git ls-tree HEAD crates/fo3_gamebryo_core/src/extra_data.rs`:
  `100644 blob ac78a36189a32d2744a0ad192f59fd730fb79b43`

### 2. Archive (PC, `git archive -o` FILE form)
- File: `A:\tmp\s2-ck-gen-s001-sl6.tar`
- Byte size: 10588160
- SHA-256 (PC): `46A090866F1B9D042C7E3F6325823AC96E8AD315669106BDEA0EF6176C3CDCE8`

### 3. Transfer + VM SHA-256 verification
- scp of that ONE tar file only, options inline+quoted (never in a shell variable); transfer completed before verification.
- VM copy: `~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl6/s2-ck-gen-s001-sl6.tar`
- Byte size (VM): 10588160
- SHA-256 (VM): `46a090866f1b9d042c7e3f6325823ac96e8ad315669106bdea0ef6176c3cdce8`
- MATCH: YES (case-insensitive equality with PC hash)

### 4. Extraction + blob verification
- Extracted with system tar into `~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl6/src/`
- extra_data.rs raw length: 293378 bytes; CRLF→LF-normalized length: 287419 bytes
- CRLF→LF-normalized blob SHA-1: `ac78a36189a32d2744a0ad192f59fd730fb79b43`
- Equals ls-tree blob: YES

### 5. cargo check (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl6/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH
- Exit code: 0
- Duration: 16.50s cargo (`Finished dev profile ... in 16.50s`; 16.8s wall including lock/toolchain startup)
- Warning census: total 0 warnings in full log; extra_data.rs warnings: 0 (no mention of extra_data in log at all) — matches expected 0
- Log: `~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl6/cargo-check.log`

## Conclusion
PASS — commit a865b3e559a3c765a0312000a43b6a377ac6c05c verified end-to-end: HEAD/parent/branch correct, archive hashes match PC↔VM, extracted extra_data.rs blob SHA-1 matches ls-tree, and `cargo check -p fo3_gamebryo_core` exits 0 with zero warnings.
