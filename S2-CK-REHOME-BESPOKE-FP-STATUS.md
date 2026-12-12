# S2-CK-REHOME-BESPOKE-FP — VM cargo check

- Scope: VM cargo check of REHOME-BESPOKE-FP commit fc4b831e9d18838f01e5c1a90488929834726b3f (branch port/s2-w47, PC repo A:\Project\openfo3-s2-w47)
- Changed file (only): crates/fo3_gamebryo_core/src/flag_predicates.rs (+1264/−0)
- Expected blob SHA-1: 09785e5859dfc944f077f276bb9885efc9b7a2f6
- PASS requires: cargo check -p fo3_gamebryo_core exit 0, 0 warnings in changed file, blob SHA-1 match
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-bespoke-fp/
- Machine: VM (cargo check under flock, CARGO_BUILD_JOBS=2)
- Baseline: started 2026-12-05 19:05 JST; toolchain rustup 1.99.1-x86_64-unknown-linux-gnu present

## Stages
- [x] PC git archive of fc4b831 — `git -c core.autocrlf=false archive -o A:\tmp\ck-rehome-bespoke-fp.tar`, 15,196,160 bytes, PC SHA-256 828fd0d56949e14da5fee792ded8fc833aff0da9ab51a298a1037c64196ada3c; PC-side blob rev-parse also 09785e5859dfc944f077f276bb9885efc9b7a2f6, diff stat 1 file +1264/−0
- [x] scp to VM + SHA-256 verify PC==VM — VM SHA-256 828fd0d56949e14da5fee792ded8fc833aff0da9ab51a298a1037c64196ada3c (MATCH)
- [x] Extract + blob SHA-1 verify — tarfile.next()/extractfile() chunked 64 KiB, per-member length checks OK, 456 files / 14,803,462 bytes; flag_predicates.rs len 74,412, CRLF 0, git blob SHA-1 09785e5859dfc944f077f276bb9885efc9b7a2f6 (MATCH expected)
- [x] cargo check — `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`, cargo/rustc 1.99.1, exit 0, Finished in 27.17s. Log: step2-scratch-ck-rehome-bespoke-fp/cargo-check.log
- [x] Final verdict

## Verdict: PASS

- cargo check exit code: 0
- Warnings in changed file (flag_predicates.rs): 0 (no occurrence in log)
- Other warnings (pre-existing, not in changed file): 3 distinct — fo3_esm image_space.rs:32 unused import `Read`, fo3_esm dial.rs:471 unused mut, fo3_gamebryo_core geometry.rs:907 unused assignment to `world` (fo3_gamebryo_core lib total 1 warning, in geometry.rs only)
- Blob SHA-1: 09785e5859dfc944f077f276bb9885efc9b7a2f6 — MATCHES impl record
- Archive SHA-256 PC == VM: 828fd0d56949e14da5fee792ded8fc833aff0da9ab51a298a1037c64196ada3c
- No code or ledgers edited.
