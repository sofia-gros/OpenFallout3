# S2-CK-MOPP-ROUNDING-FIX status — VM compile pre-check of MOPP ROUNDING-FIX w26 @ 4fd8970

Lane: S2-CK-MOPP-ROUNDING-FIX (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w26 fix commit 4fd89707b35af07839b8c48b8718a6e5e9e6530c
(branch port/s2-w26) type-check for crate fo3_physics? Fix record:
S2-W2-MOPP-ROUNDING-FIX-STATUS.md (2 rows; changed files
crates/fo3_physics/src/mopp/mod.rs, crates/fo3_physics/src/mopp/assembler.rs, +113 / -8).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**
No tool result was flagged during this lane (the only non-zero exit was a Windows `head` command not existing in an early combined PC query; the git data was obtained and re-run cleanly — noted and continued).

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w26, `git rev-parse HEAD` =
  4fd89707b35af07839b8c48b8718a6e5e9e6530c (exactly the dispatched commit);
  `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w26; `git log --oneline -3`
  shows 4fd8970 on top of 2b48305 on top of a9b97f5.
  `git show --stat` confirms assembler.rs + mod.rs, 2 files changed,
  113 insertions(+), 8 deletions(-) — matches the fix lane's record.

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w26 run
   `git archive --format=tar -o A:\tmp\s2-archive-w26-mopp-rounding-fix.tar 4fd89707b35af07839b8c48b8718a6e5e9e6530c`
   (archive of the named commit, not HEAD)
   - tar on PC: 10,240,000 bytes
   - PC SHA-256: 0c1b44493f1a05d2a95487cad39479f112a54f9ae293bae4033229e61c60fce2
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-rounding-fix/s2-archive-w26-mopp-rounding-fix.tar
   - VM size: 10,240,000 bytes
   - VM SHA-256: 0c1b44493f1a05d2a95487cad39479f112a54f9ae293bae4033229e61c60fce2
     (matches PC, and matches the fix lane's in-lane hash)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-rounding-fix/tree/
4. Check run on VM under the flock rule (see below).

Scratch: ~/workspace/openfallout3/step2-scratch-ck-mopp-rounding-fix/

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-mopp-rounding-fix/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-mopp-rounding-fix/target \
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
  FIX3/FIX4 profile; all pre-existing, none in the changed code.
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 45.51s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-mopp-rounding-fix/cargo-check.log
  (115 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w26 MOPP ROUNDING-FIX commit 4fd8970
type-checks independently on the VM for fo3_physics: 0 errors, 5 warnings.
The mod.rs +103 / assembler.rs +10/−8 delta compiles clean.
No tests were run (compile-only lane); no rows were flipped by this lane —
the 2 MOPP ROUNDING-FIX rows (00a88a60, 00a86eb0) stay pending the scoped
re-audit + PC batch at 4fd8970.

## Cleanup

- Target dir was 187M; removed after the check.
- Kept in scratch: s2-archive-w26-mopp-rounding-fix.tar, cargo-check.log,
  extracted tree/.

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this
project's own worktrees via the PC SSH helper, and reading this project's own
git/build/test output (standing instruction 2026-11-26; direct order
2026-12-04 23:33). Local commits only — NO pushes, no GitHub writes.
