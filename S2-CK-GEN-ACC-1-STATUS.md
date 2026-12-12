# S2-CK-GEN-ACC-1 STATUS

Lane: S2-CK-GEN-ACC-1 (VM-side cargo-check pre-check, read-only verdict lane)
Subject: commit 853c0cb1037da0acf33d1911a1b2aeb04d557742 on branch port/s2-w31 (PC worktree A:\Project\openfo3-s2-w31)
Crate: fo3_esm
Changed files (per brief): crates/fo3_esm/src/chunk_ids.rs (new) + lib.rs (1 line)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-acc-1/
No code changes, no ledger edits, no PC builds.

## Stages
- [x] Stage 0: status file created, scratch dir created (2026-12-05 14:59 JST start)
- [x] Stage 1: git archive of named commit on PC + scp to VM scratch + SHA-256 both sides
- [x] Stage 2: tarfile member-iteration extract + identity cross-proof (LF-normalized hash + git blob SHA-1)
- [x] Stage 3: cargo check -p fo3_esm under flock, CARGO_BUILD_JOBS=2, private target dir
- [x] Stage 4: verdict recorded

## VERDICT: PASS

- cargo check -p fo3_esm exit code 0 (cargo/rustc 1.99.1, flock ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=step2-scratch-ck-gen-acc-1/target). Finished dev profile in 31.29s.
- Identity proof recorded above (archive SHA-256 both sides match; LF-normalized git blob SHA-1 of both changed files == commit blobs).
- Errors: none.
- Warnings in fo3_esm: 2, both PRE-EXISTING (in files untouched by this commit — commit changed only chunk_ids.rs + lib.rs; no log line mentions chunk_ids). Verbatim:
  1. `warning: unused import: Read` at crates/fo3_esm/src/records/image_space.rs:32:29 — `use std::io::{self, Cursor, Read};`
  2. `warning: variable does not need to be mutable` at crates/fo3_esm/src/records/dial.rs:471:13 — `let mut finish_response = ...`
  Summary line: `warning: fo3_esm (lib) generated 2 warnings`.
- Dependency-crate warnings: none in log.
- Check log: ~/workspace/openfallout3/step2-scratch-ck-gen-acc-1/cargo-check.log

## Log
- VM toolchain dir present: ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu
- PC commit verified: git rev-parse 853c0cb OK; git show --stat matches brief (chunk_ids.rs +33 new, lib.rs +1).
- Archive: A:\tmp\s2-ck-gen-acc-1-853c0cb.tar, 14,766,080 bytes, PC SHA-256 D0330D5E9CBF8E5F387253312062865B220C0E56205472A1203A560CDAE26AE7.
- VM copy SHA-256 d0330d5e9cbf8e5f387253312062865b220c0e56205472a1203a560cdae26ae7 — MATCH, size match. Transfer fully complete before extract.
- Extract (tarfile.next()+extractfile(), per-member length checks): 440 files, 14,383,578 bytes, no length mismatches.
- Identity cross-proof PASS (tar members carry CRLF from Windows git archive; LF-normalized hashes match the commit):
  - crates/fo3_esm/src/chunk_ids.rs: git blob SHA-1 (LF) f40698e24b85f8b95fa326314b7b839c7bc097a1 == commit blob f40698e24b85f8b95fa326314b7b839c7bc097a1; SHA-256(LF) bcd24c95a544036b4a2e498134ec218ba633f4b4c605d43f0f75678ba85177d6
  - crates/fo3_esm/src/lib.rs: git blob SHA-1 (LF) 354acb7d8bd1ce457a190e4a2b665b8e53559df9 == commit blob 354acb7d8bd1ce457a190e4a2b665b8e53559df9; SHA-256(LF) 262936e3659bc7e1bfde2ec796ee08045183abccf915683ba7f7141ad998fadf
  - lib.rs line 13: `pub mod chunk_ids;` present in extracted tree.
