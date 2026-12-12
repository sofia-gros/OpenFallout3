# S2-CK-M7 — archive-route cargo check of commit 31e065d (M7 destructors)

Target commit: 31e065d (short; full hash to be confirmed on PC)
Source worktree (PC): A:\Project\openfo3-s2-w90
Scratch: ~/workspace/openfallout3/step2-scratch-ck-m7/
Lane: VM-only checks, PC only for git archive + blob hashes via ssh-pc.sh (windowless)
All cargo runs: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.

Status: COMPLETE — VERDICT: PASS (all four checks exit 0, 0 errors)

Changed files to verify:
- crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs
- crates/fo3_nif/src/bhk_runtime_dtors.rs

Checks (mandatory, all four):
- cargo check -p fo3_gamebryo_core
- cargo check -p fo3_nif
- cargo check -p fo3_gamebryo_core --tests
- cargo check -p fo3_nif --tests

Implementer reported PC test totals: fo3_gamebryo_core 501/0, fo3_nif 172/0 (check-only lane; batch lane re-runs tests).

## Transfer
- git archive of 31e065d68c5c2fea7cd0684e32720979a026d77c on PC -> A:\tmp\ck-m7-31e065d.tar (16,322,560 bytes)
- PC SHA-256: A3A22BA9275B1BD53424854867FCBA3BD9D4C4B7BD3201BC733300DC19E9CC11
- VM SHA-256: a3a22ba9275b1bd53424854867fcba3bd9d4c4b7bd3201bc733300dc19e9cc11 — MATCH
- Extracted to scratch/src; all extracted mtimes reset to NOW before building.
- Blob verification (LF-normalised, git blob SHA-1):
  - crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs: 2d22bc1b06072242c1e7d496bd326fce591ace23 — MATCH vs PC git blob at 31e065d
  - crates/fo3_nif/src/bhk_runtime_dtors.rs: 9ee1132814f3d280175b33a8fa828505f58f10cb — MATCH vs PC git blob at 31e065d
- Toolchain: cargo/rustc 1.99.1

## Results — PASS

All runs: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch (deleted after checks). Logs in scratch: check_core.log, check_nif.log, check_core_tests.log, check_nif_tests.log.

1. `cargo check -p fo3_gamebryo_core` — PASS, exit 0, 0 errors, Finished in 26.26s.
   Warnings: fo3_esm (dependency, pre-existing) 2 — records/image_space.rs:32 unused import `Read`; records/dial.rs:471 unused mut. fo3_gamebryo_core (lib) 1 — geometry.rs:1072 value assigned to `world` never read (pre-existing, NOT a touched file).
2. `cargo check -p fo3_nif` — PASS, exit 0, 0 errors, Finished in 2.67s.
   Warnings: same fo3_esm 2 + fo3_gamebryo_core 1 as above (dependencies). fo3_nif itself: 0 warnings.
3. `cargo check -p fo3_gamebryo_core --tests` — PASS, exit 0, 0 errors, Finished in 4.59s.
   Warnings: fo3_esm 2 (as above). fo3_gamebryo_core (lib test) 4 total — geometry.rs:1072 (as above) + bs_simple_array_dtors.rs:1154 and :1158 unused variable `header` (x2) + reserved_noops.rs:41 function-pointer comparison warning. All in pre-existing files, NOT in the touched file.
4. `cargo check -p fo3_nif --tests` — PASS, exit 0, 0 errors, Finished in 2.41s.
   Warnings: same fo3_esm 2 + fo3_gamebryo_core 1 dependency warnings. fo3_nif itself: 0 warnings.

Touched-file warning check: grep for `ni_runtime_dtors` / `bhk_runtime_dtors` across all four logs — NO mentions; zero warnings or errors in either changed file.

Check-only lane: test suites not re-run here (implementer reported PC totals fo3_gamebryo_core 501/0, fo3_nif 172/0; batch lane re-runs from its own snapshot). No code or ledger edits. Extracted target dir deleted; archive + logs + STATUS kept.
