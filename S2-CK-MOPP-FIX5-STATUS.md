# S2-CK-MOPP-FIX5 status — VM compile pre-check of MOPP FIX5 w26 @ 6748c18

Lane: S2-CK-MOPP-FIX5 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w26 fix commit 6748c185006ac082bf38f3fb7af4b580c86876cc
(branch port/s2-w26) type-check for crate fo3_physics? Fix record:
S2-W2-MOPP-FIX5-STATUS.md (1 row 00a88610; changed file
crates/fo3_physics/src/mopp/assembler.rs, +10 / -10).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**
No tool result was flagged during this lane.

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w26, `git rev-parse HEAD` =
  6748c185006ac082bf38f3fb7af4b580c86876cc (exactly the dispatched commit);
  `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w26; `git log --oneline -3`
  shows 6748c18 on top of 4fd8970 on top of 2b48305.
  `git show --stat` confirms assembler.rs only, 1 file changed,
  10 insertions(+), 10 deletions(-) — matches the fix lane's record.

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w26 run
   `git archive --format=tar -o A:\tmp\s2-archive-w26-mopp-fix5.tar 6748c185006ac082bf38f3fb7af4b580c86876cc`
   (archive of the named commit, not HEAD)
   - tar on PC: 10,240,000 bytes
   - PC SHA-256: eacdddca18231e3ee0c4e417653c5720c20c2ebf88ae8360aef92be653641e8f
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-fix5/s2-archive-w26-mopp-fix5.tar
   - VM size: 10,240,000 bytes
   - VM SHA-256: eacdddca18231e3ee0c4e417653c5720c20c2ebf88ae8360aef92be653641e8f
     (matches PC, and matches the fix lane's in-lane hash)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-fix5/tree/
4. Check run on VM under the flock rule (see below).

Scratch: ~/workspace/openfallout3/step2-scratch-ck-mopp-fix5/

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-mopp-fix5/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-mopp-fix5/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_physics
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **5** in the checked crate — all `unused_mut`
  ("variable does not need to be mutable"): assembler.rs:1510,
  assembler.rs:1529, assembler.rs:2466, splitter.rs:62, splitter.rs:1332;
  same count, kind and locations as the fix lane's in-lane check and the
  FIX4 / ROUNDING-FIX profile; all pre-existing, none in the changed code.
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 43.03s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-mopp-fix5/cargo-check.log
  (115 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w26 MOPP FIX5 commit 6748c18
type-checks independently on the VM for fo3_physics: 0 errors, 5 warnings.
The assembler.rs +10/−10 delta compiles clean.
No tests were run (compile-only lane); no rows were flipped by this lane —
row 00a88610 stays pending the coordinator PC batch at 6748c18.

## Cleanup

- Target dir was 187M; removed after the check.
- Kept in scratch: s2-archive-w26-mopp-fix5.tar, cargo-check.log,
  extracted tree/.

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this
project's own worktrees via the PC SSH helper, and reading this project's own
git/build/test output (standing instruction 2026-11-26; direct order
2026-12-04 23:33). Local commits only — NO pushes, no GitHub writes.
