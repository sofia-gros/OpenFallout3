# S2-CK-N1 — compile check — COMPLETE

- Lane: S2-CK-N1, VM-side only compile check for OpenFallout3 STEP 2
- Target commit: 6ffe97962a7d86905f4764a978a26fdf027a5db7 (branch port/s2-w91, PC worktree A:\Project\openfo3-s2-w91; base 31e065d)
- PC verified: HEAD = 6ffe97962a7d86905f4764a978a26fdf027a5db7, branch port/s2-w91, git status --porcelain empty (clean). Subject: "Port the bhk triangle shape, five constraint and extended mesh shape destructors (F4 N1)"
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-n1/ (logs: check_nif.log, check_nif_tests.log; archive kept; target dir deleted after checks)
- Target file: crates/fo3_nif/src/bhk_runtime_dtors.rs
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain bin on PATH)

## Transfer / hashes
- Archive: PC git archive --format=tar of 6ffe979 -> A:\tmp\ck-n1-6ffe979.tar (16,353,280 bytes)
  - PC SHA-256: A0AFDAFFE0596A724AE582319F02F7BC17608932D9C93F3BDAE5986C51F659CE
  - VM SHA-256: a0afdaffe0596a724ae582319f02f7bc17608932d9c93F3BDAE5986C51F659CE — MATCH
  - scp: single named file, options inline and quoted, never in a shell variable. Note: an early extraction attempt raced the still-running scp and hit a truncated archive; it was discarded and re-extracted after transfer completion — final extraction: tar exit 0, 462 files, matching PC git ls-tree count 462, tar listing 526 entries.
- Blob verification: PC git blob for crates/fo3_nif/src/bhk_runtime_dtors.rs at 6ffe979 = cf325110fbaef7a543171ec929c7ade8cf87cb1e; VM LF-normalized blob SHA-1 of extracted file = cf325110fbaef7a543171ec929c7ade8cf87cb1e — MATCH
- All extracted files' mtimes reset to NOW (find -exec touch) before building.

## Cargo checks (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch)
1. `cargo check -p fo3_nif` — exit 0, 0 errors, Finished in 32.46s.
   Warnings: 3 total, all pre-existing in dependency crates, none in fo3_nif / bhk_runtime_dtors.rs:
   - fo3_esm (lib) 2: records/image_space.rs:32 unused import `Read`; records/dial.rs:471 variable does not need to be mutable
   - fo3_gamebryo_core (lib) 1: geometry.rs:1072 value assigned to `world` is never read
   - fo3_nif itself: 0 warnings
2. `cargo check -p fo3_nif --tests` — exit 0, 0 errors, Finished in 4.15s.
   Warnings: same 3 pre-existing (fo3_esm 2 + fo3_gamebryo_core 1, as above). fo3_nif (incl. tests): 0 warnings.
- Target-file check: grep for `bhk_runtime_dtors` across both logs — 0 mentions; zero warnings/errors attributable to bhk_runtime_dtors.rs.

## Verdict
**PASS** — archive SHA-256 and LF-normalized blob hash both match; both check forms exit 0 with no new warnings attributable to bhk_runtime_dtors.rs.

No tool result was flagged in this lane. No code or ledger edits; check-only lane.
