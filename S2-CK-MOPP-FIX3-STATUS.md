# S2-CK-MOPP-FIX3 status — VM compile pre-check of MOPP FIX3 w26 @ a9b97f5

Lane: S2-CK-MOPP-FIX3 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w26 fix commit a9b97f5 (branch port/s2-w26) type-check
for crate fo3_physics? Fix record: S2-W2-MOPP-FIX3-STATUS.md
(10 MOPP MISMATCH rows; changed files
crates/fo3_physics/src/mopp/assembler.rs,
crates/fo3_physics/src/mopp/splitter.rs, +385 / −85).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this
project's own worktrees via the PC SSH helper, and reading this project's own
git/build/test output (standing instruction 2026-11-26; direct order
2026-12-04 23:33). Local commits only — NO pushes, no GitHub writes.
No tool result was flagged during this lane.

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w26, `git rev-parse HEAD` =
  a9b97f5c88f30e2a27dbb004a9837853dc078007 (exactly the dispatched HEAD);
  `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w26; `git log --oneline -3`
  shows a9b97f5 on top of 4970aad on top of 0b97247.
  `git show --stat HEAD` confirms assembler.rs + splitter.rs,
  2 files changed, 385 insertions(+), 85 deletions(-).

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w26 run
   `git archive --format=tar -o A:\tmp\s2-archive-w26-mopp-fix3.tar HEAD`
   - tar on PC: 10,219,520 bytes
   - PC SHA-256: 8F965CC1449BB3DFC95FF1575F4D3E7DAD6C7673834ECC0D5E72D7A3F874BCD5
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-fix3/s2-archive-w26-mopp-fix3.tar
   - VM size: 10,219,520 bytes
   - VM SHA-256: 8f965cc1449bb3dfc95ff1575f4d3e7dad6c7673834ecc0d5e72d7a3f874bcd5
     (matches PC)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-mopp-fix3/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-mopp-fix3/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-mopp-fix3/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_physics
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **5** in the checked crate — all `unused_mut`
  ("variable does not need to be mutable"), incl. assembler.rs:2393 and
  splitter.rs:62 / splitter.rs:1149 (the new canon quicksort); benign.
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 56.19s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-mopp-fix3/cargo-check.log
  (115 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w26 MOPP FIX3 commit a9b97f5
type-checks on the VM for fo3_physics: 0 errors, 5 warnings.
The assembler.rs + splitter.rs delta (+385/−85) compiles clean.
No tests were run (compile-only lane); no rows were flipped by this lane —
the 10 MOPP FIX3 rows stay pending the scoped re-audit + PC batch at a9b97f5.

## Cleanup

- Target dir was 187M; removed after the check.
- Kept in scratch: s2-archive-w26-mopp-fix3.tar, cargo-check.log,
  extracted tree/.
