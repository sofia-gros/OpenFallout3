# S2-CK-NISKIN-FIX-MISMATCH status — VM cargo-check lane

Lane: S2-CK-NISKIN-FIX-MISMATCH (VM cargo-check, compile-only; no edits, no tests, no flips)
Target commit: 009356ed8652527de945f6ffc891f0ca11fee3a0
Branch: port/s2-w29
PC worktree: A:\Project\openfo3-s2-w29
Crate: fo3_gamebryo_core — cargo check -p fo3_gamebryo_core
Scratch: ~/workspace/openfallout3/step2-scratch-ck-niskinfix/
State: **DONE 2026-12-05 — verdict: CHECK-PASS (exit 0)**

OWNER PRE-AUTHORIZATION: git/build/test on this project's own worktrees via PC SSH helper pre-authorized (2026-11-26 standing + 2026-12-04 23:33 direct). Local only, no pushes, no GitHub writes. No tool result was flagged in this lane.

## HEAD / changed files (PC, via ssh-pc.sh, windowless)

- `git rev-parse HEAD` = 009356ed8652527de945f6ffc891f0ca11fee3a0 (exact target); branch = port/s2-w29; `git status --porcelain` empty (clean).
- `git show --stat 009356e` confirms 3 files changed, 429 insertions(+), 26 deletions(-):
  - crates/fo3_gamebryo_core/src/geometry.rs (+311/-~)
  - crates/fo3_gamebryo_core/src/lib.rs (+58)
  - crates/fo3_gamebryo_core/src/skin_partition.rs (+86/-~)
  Matches the fix lane record S2-NISKIN-FIX-MISMATCH-STATUS.md.

## Route

1. PC FILE-form archive: `git -c core.autocrlf=false -C A:\Project\openfo3-s2-w29 archive -o A:\tmp\s2ck-niskinfix.tar 009356ed8652527de945f6ffc891f0ca11fee3a0`
   - PC size: 10,076,160 bytes
   - PC SHA-256: 4279af149a329cb53dd8ba6198420033bdd9493db0cca6e6c95c65d0a8d41628
2. scp that ONE named file (options inline and quoted, never in a shell variable) to VM scratch, waited for completion (SCP_EXIT=0) before extracting:
   - VM: ~/workspace/openfallout3/step2-scratch-ck-niskinfix/s2ck-niskinfix.tar, 10,076,160 bytes
   - VM SHA-256: 4279af149a329cb53dd8ba6198420033bdd9493db0cca6e6c95c65d0a8d41628 — MATCH
3. Extracted member-wise on VM (Python tarfile.next() + extractfile(), per-member length checks) to tree/:
   - members=441, files=378, bytes=9,753,791 — all length checks passed.

## Blob identity (git ls-tree at 009356e on PC vs git hash-object of extracted files)

- lib.rs: PC blob 854cdc3b69a50228fd07a778afa0d9a9ad757f99 == extracted 854cdc3b69a50228fd07a778afa0d9a9ad757f99 — MATCH
- geometry.rs: PC blob d8122786bffb3f70e65be29b5e1f070147ba32eb == extracted d8122786bffb3f70e65be29b5e1f070147ba32eb — MATCH
- skin_partition.rs: PC blob 471e74e516c93175f0999ad492ffa5c9151e4d5d == extracted 471e74e516c93175f0999ad492ffa5c9151e4d5d — MATCH

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-niskinfix/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-niskinfix/target \
  cargo check -p fo3_gamebryo_core
```
Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13)

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: 0 (`grep -c '^error'` = 0)
- Warnings: 1 in checked crate — `unused_assignments` at geometry.rs:1072 ("value assigned to `world` is never read", `let mut world = self.world_bound.unwrap();` overwritten at line 1073). Same pre-existing warning as prior NISKIN checks; benign.
- Log summary: `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 22.15s`
- Full log: ~/workspace/openfallout3/step2-scratch-ck-niskinfix/cargo-check.log
- Target dir (51M) removed after check; tar, log, tree/, extract.py kept in scratch.

## Verdict

**CHECK-PASS** — commit 009356e type-checks cleanly on VM for fo3_gamebryo_core: 0 errors, 1 pre-existing warning. All 3 changed-file blobs identical to PC canonical tree at 009356e. No tests run (compile-only lane), nothing edited.
