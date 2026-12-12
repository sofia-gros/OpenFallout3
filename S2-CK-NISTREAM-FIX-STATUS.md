# S2-CK-NISTREAM-FIX status — VM compile pre-check of NISTREAM FIX w13 @ 2030abe

Lane: S2-CK-NISTREAM-FIX (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w13 fix commit 2030abe (branch port/s2-w13)
type-check for crate fo3_nif? Fix record:
S2-W2-NISTREAM-FIX-STATUS.md (7 MISMATCH rows; changed file
crates/fo3_nif/src/stream.rs only, +83/−20). This is the independent
check; the fix lane ran no VM check.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

OWNER PRE-AUTHORIZATION: git/build/test on this project's own
worktrees via the PC SSH helper pre-authorized (standing instruction
2026-11-26; direct order 2026-12-04 23:33). Local commits only, no
pushes, no GitHub writes. No tool result was flagged in this lane.

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w13, `git rev-parse HEAD` =
  2030abe1acd52a287e7ac67a53fa88d59382478d (exactly the dispatched
  HEAD); `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w13; `git log --oneline -2`
  shows 2030abe on top of 34c58c4.
  `git show --stat HEAD` confirms stream.rs only,
  1 file changed, 83 insertions(+), 20 deletions(-) — matches the
  fix lane's record.

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w13 run
   `git archive --format=tar -o A:\tmp\s2-archive-w13-nistream-fix.tar HEAD`
   - tar on PC: 10,127,360 bytes
   - PC SHA-256: d7c965e2e9c911db291013fba3c2aa408cb39050fdff66ed94b5b2dfa85d6765
2. scp that ONE named file (options inline and quoted, never in a
   shell variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-nistream-fix/s2-archive-w13-nistream-fix.tar
   - VM size: 10,127,360 bytes
   - VM SHA-256: d7c965e2e9c911db291013fba3c2aa408cb39050fdff66ed94b5b2dfa85d6765
     (matches PC)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-nistream-fix/tree/
   Extracted tree confirms the committed shape: stream.rs:71
   `standardize_file_path` returns bool, stream.rs:512 `add_name`,
   stream.rs:813/816 `native_thread_id` / `second_path_buffer`,
   stream.rs:968-969 failure branch sets native_thread_id = 1 and
   copies "Cannot open file." into second_path_buffer.
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-nistream-fix/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-nistream-fix/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_nif
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13), invoked from the rustup
toolchain dir with that dir on PATH.

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **0** (`grep -c '^warning'` on the log = 0).
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 18.79s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-nistream-fix/cargo-check.log
  (21 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w13 NISTREAM FIX commit 2030abe
type-checks on the VM for fo3_nif: 0 errors, 0 warnings. The
stream.rs +83/−20 delta (path standardizer rewrite, OpenFile failure
state, Save backing clear, direct group index, unconditional
RegisterObjects, add-name dedup wrapper) compiles clean. NISTREAM
FIX is **batch-ready** on the compile side. No tests were run
(compile-only lane); no rows were flipped by this lane — the 7
NISTREAM FIX rows stay pending the scoped re-audit + PC batch at
2030abe.

## Cleanup

- Target dir was 59M; removed after the check.
- Kept in scratch: s2-archive-w13-nistream-fix.tar, cargo-check.log,
  extracted tree/.
