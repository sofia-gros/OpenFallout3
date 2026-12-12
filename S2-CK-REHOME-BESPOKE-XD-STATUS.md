# S2-CK-REHOME-BESPOKE-XD — VM cargo check

Scope: VM cargo check of REHOME-BESPOKE-XD commit 27d8d6f04108bef0e47255bbbdf7ed5276b253ec (branch port/s2-w46 on PC)
Changed file (per brief): crates/fo3_gamebryo_core/src/extra_data.rs only, +320/−1
PASS requires:
- cargo check -p fo3_gamebryo_core exit 0
- 0 warnings in the changed file
- changed file's git blob SHA-1 (PC `git ls-tree 27d8d6f`) matching extracted copy checked

Baseline: started 2026-12-05 19:05 JST. VM toolchain rust 1.99.1 toolchain dir present. Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-bespoke-xd/
Machine: VM-side check only (flock + CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch). No code/ledger edits. Local only, no pushes.

Status: Transfer verified — VM SHA-256 da9f4042f362c0c1a3204d76cfc4aceb31f066cf9f56512ef91591051359d8b6 == PC, size 15,165,440. Extracted via tarfile.next()/extractfile() chunked 64KiB with per-member length checks: 520 members, 14,775,545 bytes, no mismatches. Changed file blob SHA-1 (git blob hash of extracted copy) = 5f5065583aa6aa578884607204387d3365ba8ed6 == PC git ls-tree. Running cargo check now.

## FINAL VERDICT: PASS

- cargo check -p fo3_gamebryo_core: exit 0 (flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, rustc/cargo 1.99.1). Log: step2-scratch-ck-rehome-bespoke-xd/cargo-check.log
- Warnings in changed file crates/fo3_gamebryo_core/src/extra_data.rs: 0 (no extra_data.rs entries in log)
- Total warnings elsewhere (pre-existing, not in changed file): 3 — fo3_esm image_space.rs:32 unused import, fo3_esm dial.rs:471 unused mut, fo3_gamebryo_core geometry.rs:907 unused assignment
- Blob proof: extracted extra_data.rs git blob SHA-1 5f5065583aa6aa578884607204387d3365ba8ed6 == PC `git ls-tree 27d8d6f` (494,963 bytes, LF only, raw SHA-256 ebab2bda4d9fb726d2c1490770d9512aea65d3675d5c53ca9304663ae4218666)
- Archive proof: PC archive SHA-256 == VM SHA-256 da9f4042f362c0c1a3204d76cfc4aceb31f066cf9f56512ef91591051359d8b6
- Commit scope confirmed on PC: 1 file changed, +320/−1, as briefed.
