# S2-CK-GEN-S001-SL2 — VM cargo-check lane

## Verdict: PASS

- Lane: S2-CK-GEN-S001-SL2
- Scope: cargo check ONLY (no code changes, no flips) for S001 slice SL-2 implementation
- Commit under test: 911ef3156f8d3f83cc241c4a5784f66b3a61e22b on port/s2-w27 (stacked on f2f96d5)
- Changed file (single): crates/fo3_gamebryo_core/src/extra_data.rs
- Machine: VM (auxiliary, light cargo check under flock, CARGO_BUILD_JOBS=2)

## Stages
- [done] Early status written
- [done] PC archive + transfer + SHA-256 verify
- [done] Extract + blob-identity proof
- [done] cargo check
- [done] Final verdict

## Evidence

### PC source
- PC worktree A:\Project\openfo3-s2-w27 HEAD = 911ef3156f8d3f83cc241c4a5784f66b3a61e22b (matches named commit)
- Log: 911ef31 S001 SL-2 on top of f2f96d5 S001 SL-1
- PC `git ls-tree 911ef31 crates/fo3_gamebryo_core/src/extra_data.rs` blob: e6e6b5b41af7f99a963e92830c0731b1234b7f1b

### Transfer (single tar, SHA-256 verified both sides)
- PC archive: A:\tmp\s001-sl2-911ef31.tar, size 10506240 bytes
- PC SHA-256: DE8595F0E9661CBA9A3C5FDD32B3E34D688F56D76C6F07DB562523B284B736CB
- VM SHA-256: de8595f0e9661cba9a3c5fdd32b3e34d688f56d76c6f07db562523b284b736cb (identical, case-insensitive)
- VM size: 10506240 bytes — transfer waited to full completion before extracting
- VM tar: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl2/s001-sl2-911ef31.tar
- Extracted to: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl2/src/ (plain tar extract succeeded, no fallback needed)

### Blob-identity proof
- Extracted extra_data.rs: raw length 207590 bytes, contains CRLF; raw git-blob SHA-1 9ec4f33e44e1e8a0faa369bfec48ee95df11dea9
- CRLF-normalized (CRLF -> LF): length 203361 bytes, git-blob SHA-1 e6e6b5b41af7f99a963e92830c0731b1234b7f1b
- That normalized blob SHA-1 EQUALS the PC `git ls-tree` blob e6e6b5b41af7f99a963e92830c0731b1234b7f1b — identity proven

### cargo check
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl2/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo 1.99.1 / rustc 1.99.1 (rustup toolchain dir, as ~/.cargo/bin shims absent on this VM)
- Exit code: 0
- Finished `dev` profile in 16.92s
- Warning count total: 0
- Warnings in changed file extra_data.rs: 0 (expected 0 — met; no "extra_data" string appears in the log at all)
- Full log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl2/cargo-check.log

## Log
- 2026-12-05 17:16 JST lane start, early status written.
- PC HEAD and blob verified; archive created; scp completed and SHA-256 matched.
- Extract + blob proof matched; cargo check exit 0, 0 warnings. PASS.
