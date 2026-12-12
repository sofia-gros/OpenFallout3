# S2-CK-LOADSAVE-T4-FIX — VM cargo-check pre-check

- Lane: S2-CK-LOADSAVE-T4-FIX
- Task: VM cargo-check of commit 3707fef975246753a82a29d19b9d3416ab8b61f3 (branch port/s2-w13, crate fo3_nif)
- Scope: VM-side only; no code changes, no ledger edits, no PC builds. Independent check only (PC scoped test 106/0 already run by impl lane — not re-run).
- Started: 2026-12-05 15:59 JST
- Status: DONE — PASS
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-loadsave-t4-fix/
- Toolchain: rustup 1.99.1-x86_64-unknown-linux-gnu at ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu

## Identity proof
- Commit: 3707fef975246753a82a29d19b9d3416ab8b61f3, parent d44fcfbb41560a1d6ac6d6c79a5691f3a7896b09 (matches impl lane base)
- Subject: fo3_nif: model LoadObjectSizeTable tails as StreamCall in DynamicEffect/SkinInstance/Camera loads
- Stat (PC git show): 1 file changed, crates/fo3_nif/src/stream_load_save.rs only, 158 insertions(+), 37 deletions(-)
- PC tar: A:\tmp\s2-ck-loadsave-t4-fix-3707fef.tar, size 10352640 bytes, SHA-256 59FFB0536D0622F65189D1DA587582341038417EA4C560366FE193BE1E6351EF
- VM tar: size 10352640 bytes, SHA-256 59ffb0536d0622f65189d1da587582341038417ea4c560366fe193be1e6351ef — MATCH
- Extraction: Python tarfile next()+extractfile() with per-member length checks — OK, 441 members, 10026779 bytes
- Blob cross-proof: git ls-tree 3707fef crates/fo3_nif/src/stream_load_save.rs = 100644 blob 87ed87091799537044652c4b5503f7f060dd5536; LF-normalized extracted file (223577 raw bytes, 6025 CRLF) git-blob SHA-1 = 87ed87091799537044652c4b5503f7f060dd5536 — MATCH exactly

## Check result
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-loadsave-t4-fix/target cargo check -p fo3_nif (run in extracted tree, rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- Versions: rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 (5f94df478 2026-08-27)
- Exit code: 0
- Duration: ~26 s (cargo reported Finished dev profile in 25.95s; checked fo3_gamebryo_core and fo3_nif)
- Log: ~/workspace/openfallout3/step2-scratch-ck-loadsave-t4-fix/cargo-check.log
- Result: PASS

## Warnings
- None. Zero warning lines in the log; zero warnings in the changed file stream_load_save.rs and zero pre-existing warnings from dependencies/untouched files in this run.
