# S2-CK-N2-3 STATUS — COMPLETE
Lane: compile check, final tip. VM-side only.
Target: commit 83c95e9ee2dae5d97f978eba6fa0032d4151d62b (branch port/s2-w92, PC worktree A:\Project\openfo3-s2-w92)
Base: 31e065d
Target files:
- crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs
- crates/fo3_nif/src/bhk_runtime_dtors.rs
Toolchain: rustc/cargo 1.99.1 (~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin), flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.

## Stage log
- PC HEAD verified = 83c95e9ee2dae5d97f978eba6fa0032d4151d62b, clean tree.
- PC git archive A:\tmp\ck-n2-3.tar created; scp (options inline+quoted) completed exit 0 before extraction.
- All extracted files' mtimes reset to now before building.
- All four cargo check forms run under one flock hold.

## Hashes
- Archive SHA-256 PC: A0C269B51605AB5046CC2BE990BE8169D5965BB29BB867A47198B109E9D7ABEA (16,414,720 bytes)
- Archive SHA-256 VM: a0c269b51605ab5046cc2be990be8169d5965bb29bb867a47198b109e9d7abea — MATCH
- Blob ni_runtime_dtors.rs: PC git 16fa02b81d6cc7f16cbaa027243881961ba3ad9f == VM LF-normalized blob — MATCH
- Blob bhk_runtime_dtors.rs: PC git 61c44c7fac83b0ebcb2f7a2cb5125ee26c111686 == VM LF-normalized blob — MATCH

## Checks (actual warnings = warning diagnostics, excluding cargo "generated N warnings" summary lines)
1. cargo check -p fo3_gamebryo_core — exit 0, errors 0, warnings 3 actual: fo3_esm image_space.rs:32 unused import + dial.rs:471 needless mut (x2), geometry.rs:1072 world never read (x1). Target files: 0. Log: step2-scratch-ck-n2-3/check1.log
2. cargo check -p fo3_gamebryo_core --tests — exit 0, errors 0, warnings 6 actual: same 3 as above + bs_simple_array_dtors.rs:1154,1158 unused variable header (x2) + reserved_noops.rs:41 function pointer comparisons (x1). Target files: 0. blends_block warnings: 0 — GONE (confirmed, FIX2 removal verified). Log: check2.log
3. cargo check -p fo3_nif — exit 0, errors 0, warnings 3 actual: fo3_esm x2 + geometry.rs x1 (via dependency). Target files: 0 (fo3_nif itself 0). Log: check3.log
4. cargo check -p fo3_nif --tests — exit 0, errors 0, warnings 3 actual: fo3_esm x2 + geometry.rs x1. Target files: 0. Log: check4.log
No warnings beyond the known pre-existing set (fo3_esm x2, geometry.rs x1, bs_simple_array_dtors.rs x2, reserved_noops.rs x1). No others.

## Verdict: PASS
Archive + both blob hashes match, all four forms exit 0, both target files have ZERO warnings in all forms, blends_block warnings gone.
