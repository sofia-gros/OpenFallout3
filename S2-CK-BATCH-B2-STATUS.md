# S2-CK-BATCH-B2 STATUS — VM compile pre-check (NEW PROTOCOL) for NISKIN — re-run after NISKIN-FIX1

Lane: S2-CK-BATCH-B2 (VM cargo check only; NO PC builds, NO code fixes)
Item: NISKIN — worktree A:\Project\openfo3-s2-w29 @ 7d2e09983b5a91dc4ce944dee882cc7dbec1b711
  (verified on PC before archive: `git rev-parse HEAD` =
  7d2e09983b5a91dc4ce944dee882cc7dbec1b711, `git status --porcelain` empty,
  `git log -1` = "7d2e099 STEP2 NISKIN-FIX1: pass *normal by value to transform_point_from_left at geometry.rs:794/805 (E0308)")
Re-audit: S2-RA-NISKIN PASS (see S2-RA-NISKIN-STATUS.md); fix: S2-W2-NISKIN-FIX1 commit 7d2e099 (see S2-W2-NISKIN-FIX1-STATUS.md).
Previous pre-check: S2-CK-BATCH-B CHECK-FAIL — 2× E0308 in crates/fo3_gamebryo_core/src/geometry.rs:794 and :805.

## Route taken
- On PC (via ssh-pc.sh, windowless): `git archive --format=tar -o A:\tmp\s2-archive-w29.tar HEAD` in A:\Project\openfo3-s2-w29 → tar 10,168,320 bytes.
- scp of that ONE named file only (options inline and quoted, never in a shell variable) to step2-scratch-ck-batch-b2/s2-archive-w29.tar (SHA-256 f89364c2a29d841cf1a3f198bc0d00864523897ea81d9b6a06e59da8cdfaa9fa).
- Extracted to step2-scratch-ck-batch-b2/src/; extracted geometry.rs confirmed: lines 794 and 805 now read `*normal = inverse.transform_point_from_left(*normal);`.
- Checks run there under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-batch-b2/target, RUSTUP_TOOLCHAIN=1.99.1-x86_64-unknown-linux-gnu (VM cargo/rustc 1.99.1).

## Results

### fo3_gamebryo_core — `cargo check -p fo3_gamebryo_core` — EXIT 0 (PASS)
Log: step2-scratch-ck-batch-b2/check-fo3_gamebryo_core.log
0 errors. 1 warning (pre-existing, also present in the previous FAIL run):
unused_assignments at crates/fo3_gamebryo_core/src/geometry.rs:893 (`let mut world = self.world_bound.unwrap();` value never read before reassignment).
Summary: `warning: 'fo3_gamebryo_core' (lib) generated 1 warning` / `Finished dev profile in 20.97s`.
The 2× E0308 at geometry.rs:794/:805 from S2-CK-BATCH-B are gone.

### fo3_nif — `cargo check -p fo3_nif` — EXIT 0 (PASS)
Log: step2-scratch-ck-batch-b2/check-fo3_nif.log
0 errors. fo3_nif's own code was reached and checked this time (previous run was blocked at the fo3_gamebryo_core dependency). The only warning in the log is the same fo3_gamebryo_core geometry.rs:893 unused_assignments warning carried via the dependency; no fo3_nif-local warnings or errors.
Summary: `Checking fo3_nif v0.1.0` / `Finished dev profile in 2.36s`.

## Verdict: CHECK-PASS = batch-ready
- NISKIN (w29 @ 7d2e099) is batch-ready: both crates fo3_gamebryo_core and fo3_nif type-check on the VM. Combined with the S2-RA-NISKIN re-audit PASS (unaffected by the type-level FIX1), NISKIN enters the PC crate batch; its row flip still rests on the coordinator's batch build+test on PC.
- No code was fixed in this lane; no commits, no pushes. PC worktree untouched except the git archive read.
- Scratch: tar + both check logs + extracted src kept in ~/workspace/openfallout3/step2-scratch-ck-batch-b2/; private target dir (60 MB) removed at end.
