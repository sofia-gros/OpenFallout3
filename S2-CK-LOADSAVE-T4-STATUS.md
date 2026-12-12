# S2-CK-LOADSAVE-T4 — VM cargo-check pre-check

- Lane: S2-CK-LOADSAVE-T4
- Task: VM cargo-check of commit d44fcfbb41560a1d6ac6d6c79a5691f3a7896b09 (branch port/s2-w13, crate fo3_nif)
- Scope: VM-side only; no code changes, no ledger edits, no PC builds.
- Started: 2026-12-05 15:45 JST
- Status: DONE — PASS
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-loadsave-t4/
- Toolchain: rustup 1.99.1-x86_64-unknown-linux-gnu confirmed present at ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu ; ~/.cargo/bin absent as expected.

## Identity proof
- Commit: d44fcfbb41560a1d6ac6d6c79a5691f3a7896b09, parent a49578e43201b95019ff7e6eff5766e1c38c5037 (matches expected a49578e)
- Subject: fo3_nif: Load/SaveBinary Tier-4 slice (20 rows: property chain, skin/dismember, palette pair, camera load, particle modifier chain, segmented tri shape, tri-based geom data, AGD family)
- Stat (PC git show): 1 file changed, crates/fo3_nif/src/stream_load_save.rs only, 2391 insertions(+), 695 deletions(-)
- PC tar: A:\tmp\s2-ck-loadsave-t4-d44fcfb.tar, size 10352640 bytes, SHA-256 AB8AC3C02E9B7AFA25EA4D79B47012895469E3726B9357BD5DE17283B6EC6B2E
- VM tar: size 10352640 bytes, SHA-256 ab8ac3c02e9b7afa25ea4d79b47012895469e3726b9357bd5de17283b6ec6b2e — MATCH (first transfer, no truncation/retry needed)
- Extraction: Python tarfile next()+extractfile() with per-member length checks — OK, 441 members, 10021879 bytes
- Blob cross-proof: git ls-tree d44fcfb crates/fo3_nif/src/stream_load_save.rs = 100644 blob 5844a36715c802b374eeae583a2816220269b59f; LF-normalized extracted file (218677 raw bytes, CRLF present) git-blob SHA-1 = 5844a36715c802b374eeae583a2816220269b59f — MATCH exactly

## Check result
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-loadsave-t4/target cargo check -p fo3_nif (run in extracted tree, rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- Versions: rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 (5f94df478 2026-08-27)
- Exit code: 0
- Duration: 27 s (cargo reported Finished dev profile in 26.86s; checked fo3_gamebryo_core and fo3_nif)
- Log: ~/workspace/openfallout3/step2-scratch-ck-loadsave-t4/cargo-check.log
- Result: PASS

## Warnings
- None. Zero warning lines in the log; zero warnings in fo3_nif itself and zero pre-existing warnings from dependencies in this run. (grep hits for "error" were only the crate name `thiserror` in Compiling lines, not diagnostics.)
