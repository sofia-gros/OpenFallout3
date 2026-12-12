# S2-CK-N5A STATUS — PASS
- Task: compile check slice N5-A commit a20779c, branch port/s2-w105, PC worktree A:\Project\openfo3-s2-w105, parent e52c7ab
- Changes: new crates/fo3_gamebryo_core/src/listbox_dtors.rs + lib.rs registration line
- Started: 2026-12-06 06:28 JST — Finished: 2026-12-06 ~06:36 JST
- VERDICT: PASS

## PC verification
- PC HEAD = a20779c59021c701dbff83d681d04a1cafe4443d (branch port/s2-w105), parent e52c7ab confirmed in log
- Tracked tree clean (only untracked target-w105/ directory; no tracked modifications)

## Archive / transfer
- Archive form: tar (uncompressed, `git archive --format=tar` on PC, A:\tmp\s2-ck-n5a.tar)
- SHA-256 PC: 50050df9bf6e1ca848504473bf409362a248d79cd65f6abe38c1d2a703d34269 (size 16578560)
- SHA-256 VM: 50050df9bf6e1ca848504473bf409362a248d79cd65f6abe38c1d2a703d34269 (size 16578560) — MATCH PC==VM
- Transfer: scp with inline quoted options only; extraction clean, no EOF errors

## Blob check — PASS
- PC git ls-tree at a20779c: lib.rs=95b13c6cb90e1d495f46364286bcfdbd6b525229, listbox_dtors.rs=ff080072f4b45a4540ac0eb1af7aeb39f310332d
- Extracted files are CRLF; LF-normalized `git hash-object` on VM: lib.rs=95b13c6cb90e1d495f46364286bcfdbd6b525229, listbox_dtors.rs=ff080072f4b45a4540ac0eb1af7aeb39f310332d — both EQUAL

## Stale-binary guard
- All extracted files' mtimes reset to NOW (2026-12-05 21:29 UTC) before building

## Cargo checks (VM, rustup toolchain 1.99.1 direct binary, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch)
- `cargo check -p fo3_gamebryo_core` — exit 0
- `cargo check -p fo3_gamebryo_core --tests` — exit 0
- Logs: step2-scratch-ck-n5a/check-lib.log, step2-scratch-ck-n5a/check-tests.log

## Warning attribution (FULL list)
Lib check (3 warnings, all known pre-existing):
- fo3_esm image_space.rs:32 unused import `Read`
- fo3_esm dial.rs:471 unused mut
- fo3_gamebryo_core geometry.rs:1072 value assigned to `world` never read
--tests adds (2 more, both known pre-existing):
- fo3_gamebryo_core bs_simple_array_dtors.rs:1154 unused variable `header`
- fo3_gamebryo_core bs_simple_array_dtors.rs:1158 unused variable `header`
- fo3_gamebryo_core reserved_noops.rs:41 function-pointer comparison
ZERO warnings attributable to listbox_dtors.rs or lib.rs.
