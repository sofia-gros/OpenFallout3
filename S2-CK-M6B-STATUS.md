# S2-CK-M6B — archive-route cargo check of commit 58cd673

- Lane: S2-CK-M6B (VM-only checks; PC only for git archive via ssh-pc.sh, windowless)
- Started: 2026-12-06 03:45 JST — State: DONE — Verdict: PASS
- Commit: 58cd6737f449cbaa4cd6f6bf92118e27b71ef1ef ("Port Actor, Creature and Projectile destructors (F4 M6b)"), PC worktree A:\Project\openfo3-s2-w88 clean (git status --porcelain empty). git show --stat confirms only 2 files changed: crates/fo3_combat/src/ai_process.rs (+759) and crates/fo3_gamebryo_core/src/mobile_object.rs (+861/-1).
- Archive: A:\tmp\s2-ck-m6b-58cd673.tar, 16,199,680 bytes
- Archive SHA-256 PC: 59e4077a7e02f6640f4acdc069da7a6427ddd224b058f78f4315793f3833d9a1
- Archive SHA-256 VM: 59e4077a7e02f6640f4acdc069da7a6427ddd224b058f78f4315793f3833d9a1 — MATCH
- Blob verify (LF-normalised extracted vs PC git blob at 58cd673):
  - crates/fo3_combat/src/ai_process.rs: 24994d19e8b713799ffb580281ceae5493be6907 — MATCH
  - crates/fo3_gamebryo_core/src/mobile_object.rs: 5491bf7947bc901b597b3ffc907fbfe35db89535 — MATCH
- Extracted mtimes reset to NOW before building. Private CARGO_TARGET_DIR under scratch, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2. (cargo located at ~/.rustup/toolchains/1.99.1-*/bin/cargo, added to PATH explicitly.)

## Checks (VM)
- cargo check -p fo3_combat: exit 0, Finished in 19.91s. Errors: 0. Warnings: 2 distinct, both pre-existing in fo3_esm dependency (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused mut in crates/fo3_esm/src/records/dial.rs:471) + summary line `fo3_esm (lib) generated 2 warnings`. 0 warnings in fo3_combat itself. Log: step2-scratch-ck-m6b/cargo-check-combat.log
- cargo check -p fo3_gamebryo_core: exit 0, Finished in 6.61s. Errors: 0. Warnings: same 2 fo3_esm warnings + 1 in fo3_gamebryo_core lib: `value assigned to world is never read` at crates/fo3_gamebryo_core/src/geometry.rs:1072 — NOT in the touched file (mobile_object.rs), pre-existing relative to this commit. 0 warnings in mobile_object.rs. Log: step2-scratch-ck-m6b/cargo-check-gbcore.log
- cargo check -p fo3_combat --tests: exit 0, Finished in 1.01s. Errors: 0. Warnings: same 2 fo3_esm warnings + summary. 0 warnings in fo3_combat (lib or tests). Log: step2-scratch-ck-m6b/cargo-check-combat-tests.log
- cargo check -p fo3_gamebryo_core --tests: exit 0, Finished in 4.72s. Errors: 0. Warnings: same 2 fo3_esm + fo3_gamebryo_core (lib test) generated 4 warnings: geometry.rs:1072 unused assignment (above), unused variable `header` x2 in crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs:1154/1158, function-pointer comparison in crates/fo3_gamebryo_core/src/reserved_noops.rs:41. None in the touched file mobile_object.rs; all pre-existing relative to this commit (commit touches only ai_process.rs + mobile_object.rs). Log: step2-scratch-ck-m6b/cargo-check-gbcore-tests.log
- Note: implementer reported PC test totals fo3_combat 128/0 and fo3_gamebryo_core 486/0; this lane was check-only per brief (batch lane re-runs test suites from its own snapshot).

## Verdict
PASS — all four mandatory checks pass at 58cd673, 0 errors, 0 warnings in either touched file.

## Cleanup
- Extracted target dir deleted. Kept: archive tar, extracted tree/, all four cargo logs, this STATUS.
- No code or ledger edits.
