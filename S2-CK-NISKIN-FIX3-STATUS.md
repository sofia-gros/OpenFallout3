# S2-CK-NISKIN-FIX3 status — VM compile pre-check of NISKIN FIX3 w29 @ 2dbba22

Lane: S2-CK-NISKIN-FIX3 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w29 fix commit 2dbba22 (branch port/s2-w29)
type-check for crate fo3_gamebryo_core? Fix record:
S2-W2-NISKIN-FIX3-STATUS.md (2 MISMATCH rows 0084b2b0 / 0084d5c0;
changed files crates/fo3_gamebryo_core/src/geometry.rs +3/−3 and
crates/fo3_gamebryo_core/src/skin_partition.rs +9/−1). This is the
independent check; the fix lane's own in-lane pre-check does not
replace it.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

OWNER PRE-AUTHORIZATION: git/build/test on this project's own
worktrees via the PC SSH helper pre-authorized (standing instruction
2026-11-26; direct order 2026-12-04 23:33). Local commits only, no
pushes, no GitHub writes. No tool result was flagged in this lane.

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w29, `git rev-parse HEAD` =
  2dbba22936865b2dea4bfab9652f830d7f16ca3a (exactly the dispatched
  HEAD); `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w29; `git log --oneline -2`
  shows 2dbba22 on top of a84a604.
  `git show --stat HEAD` confirms geometry.rs + skin_partition.rs,
  2 files changed, 12 insertions(+), 4 deletions(-) — matches the
  fix lane's record.

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w29 run
   `git archive --format=tar -o A:\tmp\s2-archive-w29-niskin-fix3.tar HEAD`
   - tar on PC: 10,168,320 bytes
   - PC SHA-256: 7f5542ebdc387b3630d0adfd3d23486f5387c8f316564d593ae05fe334461c61
2. scp that ONE named file (options inline and quoted, never in a
   shell variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-niskin-fix3/s2-archive-w29-niskin-fix3.tar
   - VM size: 10,168,320 bytes
   - VM SHA-256: 7f5542ebdc387b3630d0adfd3d23486f5387c8f316564d593ae05fe334461c61
     (matches PC; also matches the fix lane's recorded archive hash)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-niskin-fix3/tree/
   Extracted tree confirms the committed shape: geometry.rs:914
   `if world == previous`, skin_partition.rs:427 `to_bits` comparison.
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-niskin-fix3/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-niskin-fix3/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_gamebryo_core
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13), invoked from the rustup
toolchain dir with that dir on PATH.

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **1** in the checked crate — `unused_assignments`
  ("value assigned to `world` is never read"), the same pre-existing
  warning recorded by S2-CK-NISKIN-FIX2 at a84a604; benign.
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 16.89s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-niskin-fix3/cargo-check.log
  (30 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w29 NISKIN FIX3 commit 2dbba22
type-checks on the VM for fo3_gamebryo_core: 0 errors, 1 warning
(pre-existing). The geometry.rs + skin_partition.rs +12/−4 delta
(flag-22 polarity inversion, f32 bit-pattern buffer comparison)
compiles clean. NISKIN FIX3 is **batch-ready** on the compile side.
No tests were run (compile-only lane); no rows were flipped by this
lane — the 2 NISKIN FIX3 rows stay pending the scoped re-audit + PC
batch at 2dbba22.

## Cleanup

- Target dir was 51M; removed after the check.
- Kept in scratch: s2-archive-w29-niskin-fix3.tar, cargo-check.log,
  extracted tree/.
