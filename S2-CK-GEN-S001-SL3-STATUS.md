# S2-CK-GEN-S001-SL3 — VM cargo-check lane

## VERDICT: PASS

- Scope: cargo check ONLY for S001 slice SL-3 implementation @ b90c0b173f8b5e0e8417b8589761aa87ab568b6e on port/s2-w27 (stacked on 911ef31)
- Changed file (one): crates/fo3_gamebryo_core/src/extra_data.rs
- Machine: VM (agent VM) — cargo check, flock-serialized, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl3/
- Deliverable: PASS/FAIL with evidence. No code changes, no flips, no pushes. None made.

## Stages
- [x] Status file created (early)
- [x] PC git archive of b90c0b1 from A:\Project\openfo3-s2-w27
- [x] scp single tar to VM scratch, SHA-256 verify both sides
- [x] Extract (plain tar succeeded, no fallback needed)
- [x] Blob-identity proof
- [x] flock cargo check -p fo3_gamebryo_core
- [x] Report PASS/FAIL

## Evidence

### PC source verification
- PC worktree HEAD: b90c0b173f8b5e0e8417b8589761aa87ab568b6e (matches target commit)
- git log: b90c0b1 "S001 SL-3: extra-list SEH mutators (22 rows) in fo3_gamebryo_core::extra_data" on 911ef31 (SL-2) on f2f96d5 (SL-1)
- git ls-tree blob for crates/fo3_gamebryo_core/src/extra_data.rs @ b90c0b1: **b33ce4d28a79cc1720adbbc77f8512204e22e127**

### Transfer (single tar, SHA-256 both sides)
- PC: git archive --format=tar -o A:\tmp\s001-sl3-b90c0b1.tar b90c0b1…
- PC SHA-256: 72AACA0A090378643D63BCA1A8E44A734E3FB6328B601ACFA9F90C3199DE2679, size 10,547,200 bytes
- VM SHA-256: 72aaca0a090378643d63bca1a8e44a734e3fb6328b601acfa9f90c3199de2679, size 10,547,200 bytes
- MATCH. Transfer waited to full completion before extraction. scp options inline/quoted; no key material accessed.

### Blob-identity proof
- Extracted extra_data.rs: raw 244,339 bytes, CRLF line endings (4,972 CRLF)
- CRLF-normalized (LF) blob SHA-1: **b33ce4d28a79cc1720adbbc77f8512204e22e127**
- Equals git ls-tree blob of b90c0b1 for that path: **YES — identical**

### cargo check
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from rustup toolchain dir on PATH
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl3/target cargo check -p fo3_gamebryo_core (run in extracted tree)
- **Exit code: 0**
- Finished `dev` profile in 18.51s; fo3_gamebryo_core checked
- **Warnings total: 0** (no "warning" string anywhere in log)
- **Warnings in changed file extra_data.rs: 0** (no mention of extra_data in log at all) — as expected
- Full log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl3/cargo-check.log (19 lines)

## Log
- 2026-12-05 17:30 JST lane start, status created early.
- PC HEAD/blob verified, archive created, scp + SHA-256 match, extract OK, blob proof OK, cargo check exit 0 / 0 warnings. PASS.
