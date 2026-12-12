# S2-CK-MOPP-FIX4 status — VM compile pre-check of MOPP FIX4 w26 @ 2b48305

Lane: S2-CK-MOPP-FIX4 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w26 fix commit 2b4830533f97e0d49d7566659edfb3bf9266f3bf
(branch port/s2-w26) type-check for crate fo3_physics? Fix record:
S2-W2-MOPP-FIX4-STATUS.md (4 rows; changed files
crates/fo3_physics/src/mopp/assembler.rs,
crates/fo3_physics/src/mopp/mod.rs,
crates/fo3_physics/src/mopp/splitter.rs, +370 / −65).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**
No tool result was flagged during this lane.

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w26, `git rev-parse HEAD` =
  2b4830533f97e0d49d7566659edfb3bf9266f3bf (exactly the dispatched commit);
  `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w26; `git log --oneline -3`
  shows 2b48305 on top of a9b97f5 on top of 4970aad.
  `git show --stat` of the commit confirms assembler.rs + mod.rs +
  splitter.rs, 3 files changed, 370 insertions(+), 65 deletions(-) —
  matches the fix lane's record.

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w26 run
   `git archive --format=tar -o A:\tmp\s2-archive-w26-mopp-fix4.tar 2b4830533f97e0d49d7566659edfb3bf9266f3bf`
   (archive of the named commit, not HEAD)
   - tar on PC: 10,229,760 bytes
   - PC SHA-256: 3A2DEB86C2AF1A26D2180908815FB060AC47D8D4B7D1FC3162FFF17A6D971635
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-fix4/s2-archive-w26-mopp-fix4.tar
   - VM size: 10,229,760 bytes
   - VM SHA-256: 3a2deb86c2af1a26d2180908815fb060ac47d8d4b7d1fc3162fff17a6d971635
     (matches PC)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-fix4/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-mopp-fix4/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-mopp-fix4/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_physics
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **5** in the checked crate — all `unused_mut`
  ("variable does not need to be mutable"): assembler.rs:1508,
  assembler.rs:1527, assembler.rs:2464, splitter.rs:62, splitter.rs:1332;
  same count and kind as the fix lane's in-lane check; benign.
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 45.94s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-mopp-fix4/cargo-check.log
  (115 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w26 MOPP FIX4 commit 2b48305
type-checks on the VM for fo3_physics: 0 errors, 5 warnings.
The assembler.rs + mod.rs + splitter.rs delta (+370/−65) compiles clean.
No tests were run (compile-only lane); no rows were flipped by this lane —
the 4 MOPP FIX4 rows stay pending the scoped re-audit + PC batch at 2b48305.

## Cleanup

- Target dir was 187M; removed after the check.
- Kept in scratch: s2-archive-w26-mopp-fix4.tar, cargo-check.log,
  extracted tree/.

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this
project's own worktrees via the PC SSH helper, and reading this project's own
git/build/test output (standing instruction 2026-11-26; direct order
2026-12-04 23:33). Local commits only — NO pushes, no GitHub writes.
