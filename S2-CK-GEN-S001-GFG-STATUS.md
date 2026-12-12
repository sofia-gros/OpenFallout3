# S2-CK-GEN-S001-GFG — VM cargo-check pre-check

- Lane: S2-CK-GEN-S001-GFG
- Commit: 231cf08a8049c3616e7cd7b7c3b5f24fb049df6a
- Subject: GEN-S001 G-F+G-G: branched field accessors and remove-if-present wrappers
- Parent: d25330d168d89c11be3b83bd5e3619c1ba84ec54
- Branch (source): port/s2-w27
- PC worktree: A:\Project\openfo3-s2-w27
- Crate: fo3_gamebryo_core
- Changed file of interest: crates/fo3_gamebryo_core/src/extra_data.rs
- Machine: VM only (no PC builds, no code changes, no ledger edits)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gfg/
- Started: 2026-12-05 16:16 JST
- State: DONE — PASS

## Stage log
- [x] Early status written
- [x] PC commit confirmed: git log/ls-tree on A:\Project\openfo3-s2-w27 at named commit (not HEAD)
- [x] PC git archive -> A:\tmp\ck-gen-s001-gfg\s2-231cf08.tar (10,393,600 bytes, SHA256 c95e60dcd207878a8c8e35d454f4da540f8656e6a8e6cfe50859e16d1770d3a9 per certutil; a second archive run reproduced the identical size/hash)
- [x] scp single tar to VM scratch, transfer fully completed, VM SHA-256 verified == PC (c95e60dcd207878a8c8e35d454f4da540f8656e6a8e6cfe50859e16d1770d3a9, 10,393,600 bytes)
- [x] Extraction: GNU tar -xf succeeded (exit 0, 381 files = PC ls-tree -r count). Note: python tarfile sequential read and `tar -t` listing both spuriously reported EOF at docs/3.png/4.png, but a manual ustar header walk parsed all 445 headers cleanly to the terminating zero blocks, and `tar -xf` extracted all 381 files with correct sizes — archive is complete.
- [x] Identity proof (below)
- [x] cargo check (below)

## Identity proof
- git ls-tree blob for extra_data.rs: 663ce7c0c899dcf594338b4502ab2e91e6081cfe
- LF-normalized git blob SHA-1 of extracted extra_data.rs: 663ce7c0c899dcf594338b4502ab2e91e6081cfe — EXACT MATCH (raw tar file CRLF, 96,499 bytes; LF-normalized 94,539 bytes)
- All 381 files: LF-normalized sizes match PC git ls-tree -r -l, 0 mismatches

## cargo check — RESULT: PASS
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-gen-s001-gfg/target cargo check -p fo3_gamebryo_core
- Toolchain: cargo/rustc 1.99.1
- Exit code: 0
- Duration: Finished dev profile in 20.56s
- Warnings: NONE — grep "warning" over the full log returns no lines. Zero warnings in the changed file extra_data.rs, and zero warnings in any other (untouched) file in this check run. (The only "error" substring matches in the log are the crate name `thiserror`.)
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gfg/cargo-check.log

## Notes
- Implementation lane already ran scoped PC test at this commit (37/0 on extra_data filter); this lane is independent VM check only, did NOT re-run PC tests.
- No code changes, no ledger edits, no pushes.
