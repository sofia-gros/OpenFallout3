# S2-CK-S003-NEXT14 lane status (VM cargo-check)

- Lane started 2026-12-05 07:21 JST. VM-side only.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)
- Target: PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01, NAMED commit abf6f5d. Crate: fo3_esm.

## Commit verification
- Full hash resolved on PC via `git rev-parse abf6f5d`: abf6f5d402b35deb00ba43fdf8f43a8177104fcd ("S003 NEXT14: stage component rows 0044a290-0044cef0", parent 8691588). Note: S2-W3-S003-NEXT14-STATUS.md itself only carries the short hash abf6f5d; the full hash was obtained from the PC worktree, not the status file.
- At verification time PC HEAD == abf6f5d402b35deb00ba43fdf8f43a8177104fcd, branch port/s2-w01, clean tree (git status --porcelain empty). Archived the NAMED commit explicitly, not HEAD.

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-next14.tar abf6f5d402b35deb00ba43fdf8f43a8177104fcd` — size 10455040, PC SHA-256 8d5813d70e2bcaf5099630a4e04a40409b8b9b3a697a86f7aa823f287a0b6a7c.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-next14/ck-next14.tar; waited for transfer completion before extracting.
- VM SHA-256: 8d5813d70e2bcaf5099630a4e04a40409b8b9b3a697a86f7aa823f287a0b6a7c — MATCHES PC and implementation lane's reported hash. Size 10455040 matches.
- Extracted to step2-scratch-ck-next14/src; crates/fo3_esm/src/destructible.rs present, 1326 lines (matches impl report).

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=step2-scratch-ck-next14/target)
- `cargo check -p fo3_esm`: **CHECK-PASS** (exit 0, Finished in 19.39s). 0 errors. 2 warnings, both pre-existing in untouched files: unused import `Read` in records/image_space.rs:32, unused mut in records/dial.rs:471. None in destructible.rs.
- `cargo test -p fo3_esm destructible`: **PASS — 16 passed, 0 failed** (74 filtered out in lib suite; other test binaries 0 matched). Breakdown: 15 new destructible::tests::* + 1 pre-existing records::destructible::tests::absorb_dest_dstd_dstf. Independently confirms implementation lane's reported 15 passed.

## Result
- **CHECK-PASS** for named commit abf6f5d402b35deb00ba43fdf8f43a8177104fcd, crate fo3_esm; scoped destructible tests 16/16 pass (15 new + 1 pre-existing).
- No ledger rows flipped by this lane.
