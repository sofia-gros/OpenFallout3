# S2-CK-LOADSAVE-T2-1 lane status (VM cargo check)

- Lane: S2-CK-LOADSAVE-T2-1, VM cargo-check, crate fo3_nif (Load/Save Tier-2 slice 1), PC tree A:\Project\openfo3-s2-w13. VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes. (No tool result flagged.)

## Commit verification
- Full hash supplied: 268bfb6702809e193cc30b52dd683d3ad537ad93
- Resolved on PC via `git rev-parse`: 268bfb6702809e193cc30b52dd683d3ad537ad93 ("fo3_nif: Load/SaveBinary Tier-2 slice 1 (8 rows: InterpArrayItem Save, NiColorInterpolator Load/Save, NiBlendFloatInterpolator Save, NiBSplineCompTransform/Float Save, NiBSplineCompColor Load, NiBSplineColor Save)"). Archived the NAMED commit explicitly regardless of HEAD.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ls-t2-1-268bfb6.tar 268bfb6702809e193cc30b52dd683d3ad537ad93` — size 10,188,800, PC SHA-256 BF703426497568EB3D877BD0665BCF4BB7DE6235B31D2C819B8AD8D51D17C132.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ls-t2-1/ck-ls-t2-1.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: bf703426497568eb3d877bd0665bcf4bb7de6235b31d2c819b8ad8d51d17c132 — MATCHES PC. Size 10,188,800 matches.
- Extracted to step2-scratch-ck-ls-t2-1/src.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ls-t2-1/target; log step2-scratch-ck-ls-t2-1/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_nif`: **PASS** (CHECK_EXIT=0, Finished in 27.64s). 0 errors.
- `cargo test -p fo3_nif`: **PASS** (TEST_EXIT=0) — lib **39 passed / 0 failed**; doc-tests 0. Total **39 passed / 0 failed**.
- Expected: check PASS; 39 passed / 0 failed — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit 268bfb6702809e193cc30b52dd683d3ad537ad93, crate fo3_nif, Load/Save Tier-2 slice 1.
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
