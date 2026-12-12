# S2-CK-GEN-S001-GD STATUS
Lane: S2-CK-GEN-S001-GD
Task: VM cargo-check pre-check of commit 1479609 (branch port/s2-w27, crate fo3_gamebryo_core)
Started: 2026-12-05 JST
State: STARTED - creating scratch, about to git archive from PC
Machine: VM-side check only; PC only for git archive source
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gd/
Changed file (per impl lane): crates/fo3_gamebryo_core/src/extra_data.rs
- PC commit: 1479609ee4ac03821d96c5d59a191e13c77aca80
- Subject: STEP2 S2-GEN-S001-GD-IMPL: implement the 10 field-address accessor rows of f3blk_00400000 (ledger-S001 G-D cluster) in fo3_gamebryo_core::extra_data
- Parent: 7319068511ae2138a17f9eff3666257267e8092a
- git ls-tree blob: f48c6e62e59e397d6da58876a08636791894a618 crates/fo3_gamebryo_core/src/extra_data.rs
- PC tar: A:\tmp\ck-gen-s001-gd\s2-1479609.tar size=10373120 SHA256=dd8499c78136d16179434d006dac2def1717d26e8e58d1a642ea8f7f4b2207e0
- VM tar SHA256 verified == PC: dd8499c78136d16179434d006dac2def1717d26e8e58d1a642ea8f7f4b2207e0 size=10373120
- Extraction: Python tarfile next()+extractfile(), 444 members, 0 length mismatches
- Blob cross-proof: LF-normalized git blob SHA-1 of extra_data.rs = f48c6e62e59e397d6da58876a08636791894a618 == git ls-tree 1479609 blob EXACT MATCH (raw tar file has CRLF, 70525 bytes)
State: identity proven, cargo check next

## RESULT: PASS
- cargo check command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core (rustc/cargo 1.99.1 toolchain bin on PATH)
- Exit code: 0
- Duration: 21s (cargo reported Finished in 21.29s)
- Warnings: NONE — grep "warning" over full log returns no lines. Zero warnings in the changed file extra_data.rs, and zero warnings in any other file in this check run. (Note: the impl lane's PC scoped *test* run reported a pre-existing warning in reserved_noops.rs; that warning did not appear in this VM cargo-check run.)
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gd/cargo-check.log
- No code changes, no ledger edits, no PC builds/tests performed.
State: DONE PASS
