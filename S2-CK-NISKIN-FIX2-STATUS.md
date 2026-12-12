# S2-CK-NISKIN-FIX2 status — VM compile pre-check of NISKIN FIX2 w29 @ a84a604

Lane: S2-CK-NISKIN-FIX2 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w29 fix commit a84a604 (branch port/s2-w29) type-check
for crate fo3_gamebryo_core? Fix record: S2-W2-NISKIN-FIX2-STATUS.md
(10 MISMATCH rows of S2-RA-NISKIN-FULL; changed files
crates/fo3_gamebryo_core/src/geometry.rs and
crates/fo3_gamebryo_core/src/skin_partition.rs, +94/−57, including a
removed struct field and a new function parameter).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w29, `git rev-parse HEAD` =
  a84a6047c53fc6d700db75073dc54f1327dbcf2d (exactly the dispatched HEAD);
  `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w29; `git log --oneline -3`
  shows a84a604 on top of 7d2e099 on top of d240a12.
  `git show --stat HEAD` confirms geometry.rs + skin_partition.rs,
  2 files changed, 94 insertions(+), 57 deletions(-).

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w29 run
   `git archive --format=tar -o A:\tmp\s2-archive-w29-niskin-fix2.tar HEAD`
   - tar on PC: 10,168,320 bytes
   - PC SHA-256: 6704c96c1bb2d6277338239217272d79733eba2ea865fef89476c50bc63357f6
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-niskin-fix2/s2-archive-w29-niskin-fix2.tar
   - VM size: 10,168,320 bytes
   - VM SHA-256: 6704c96c1bb2d6277338239217272d79733eba2ea865fef89476c50bc63357f6
     (matches PC)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-niskin-fix2/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-niskin-fix2/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-niskin-fix2/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_gamebryo_core
```

(The task-specified command is `cargo check -p fo3_gamebryo_core` with
CARGO_BUILD_JOBS=2 under flock; cargo was invoked from the rustup
toolchain dir as prior CK lanes did, with that dir on PATH so `rustc`
resolves. A first attempt without the PATH entry failed before any
compilation with `could not execute process rustc -vV` — an invocation
environment issue, not a code error; the log was overwritten by the
successful run below.)

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **1** in the checked crate — `unused_assignments` at
  geometry.rs:907 (`world` initial value overwritten before use);
  geometry.rs is a touched file, the warning is benign.
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 16.28s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-niskin-fix2/cargo-check.log
  (30 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w29 NISKIN FIX2 commit a84a604
type-checks on the VM for fo3_gamebryo_core: 0 errors, 1 warning.
The geometry.rs + skin_partition.rs delta (removed struct field, new
function parameter) compiles. NISKIN FIX2 is **batch-ready** on the
compile side. No tests were run (compile-only lane); no rows were
flipped by this lane.

## Cleanup

- Target dir was 51M; removed after the check.
- Kept in scratch: s2-archive-w29-niskin-fix2.tar, cargo-check.log,
  extracted tree/.
