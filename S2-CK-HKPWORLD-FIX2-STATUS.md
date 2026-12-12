# S2-CK-HKPWORLD-FIX2 — VM cargo-check pre-check of HKPWORLD fix2 commit

- Lane: S2-CK-HKPWORLD-FIX2 (VM only; no PC slots, no flips, no code changes)
- Date: 2026-12-05 (JST)
- Target: worktree A:\Project\openfo3-s2-w18 @ HEAD 797d85e, branch port/s2-w18, crate fo3_physics
- Fix under check: crates/fo3_physics/src/world_core.rs (+263/−58) — new functions, new fields, extended trait signatures (commit 797d85e68039b10d505bbe4338f7bed7ed3caf52, "STEP2 hkpworld fix2: 16 MISMATCH rows to canon")

## Verdict: CHECK-PASS

## Evidence

- HEAD gate (PC via ssh-pc.sh): `git log --oneline -3` top = 797d85e; `git rev-parse HEAD` = 797d85e68039b10d505bbe4338f7bed7ed3caf52; `git status --porcelain` empty (tree clean).
- Route: PC `git archive --format=tar HEAD` → A:\tmp\ck-hkpworld-fix2.tar → scp that one explicit tar file to the VM scratch (options inline and quoted).
- SHA-256 verified both sides: 9896f02c9c8d8aba81aa13f40baf962c101f6228e8d63cbe4a7c1603269ff7b0 (PC certutil = VM sha256sum). Tar size 9.8M.
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-hkpworld-fix2/ (src/ extracted tree, target/ private CARGO_TARGET_DIR, cargo-check.log full log).
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup toolchain 1.99.1 bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_physics` (VM cargo/rustc 1.99.1, invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin — ~/.cargo/bin shims absent; first attempt without toolchain bin on PATH failed with `could not execute process rustc -vV`, rerun with PATH set).
- Result: exit 0 — `Checking fo3_physics v0.1.0` … `Finished dev profile in 46.21s`. 0 errors, 0 warnings emitted for fo3_physics in the log. Dependencies checked incl. fo3_gamebryo_core, fo3_nif, rapier3d 0.22.0, parry3d 0.17.6.
- No tests run, no flips in this lane. The 16 HKPWORLD FIX2 rows stay pending the coordinator scoped re-audit + PC batch at 797d85e.
