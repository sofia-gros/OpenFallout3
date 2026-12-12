# S2-CK-NIAVOBJECT-FIX2 status — VM compile pre-check of NIAVOBJECT FIX2 w16 @ d19e91c

Lane: S2-CK-NIAVOBJECT-FIX2 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w16 fix commit d19e91c (branch port/s2-w16, base
f6a3315; changed file only crates/fo3_gamebryo_core/src/scene_graph.rs)
type-check for crate fo3_gamebryo_core? Prior check at base f6a3315 was
CHECK-PASS (S2-CK-NIAVOBJECT / S2-CK-BATCH-F record). Fix record:
S2-W2-NIAVOBJECT-FIX2-STATUS.md (the 2 MISMATCH rows 00826550 /
0082e990).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w16, `git rev-parse HEAD` =
  d19e91caf2b4e5309a98a2da20dffa8465dc6d13 (commit d19e91c, exactly the
  dispatched HEAD); `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w16; `git log --oneline -3`
  shows d19e91c on top of f6a3315 on top of c41ddb3.

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w16 run
   `git archive --format=tar -o A:\tmp\s2-archive-w16-niavobject-fix2.tar HEAD`
   - tar on PC: 10,158,080 bytes
   - PC SHA-256: 71ff354c01962a3d60cfddc3f98b2d066a910eb298dc1e734cef8bd198c498e8
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-niavobject-fix2/s2-archive-w16-niavobject-fix2.tar
   - VM size: 10,158,080 bytes
   - VM SHA-256: 71ff354c01962a3d60cfddc3f98b2d066a910eb298dc1e734cef8bd198c498e8
     (matches PC)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-niavobject-fix2/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-niavobject-fix2/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-niavobject-fix2/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_gamebryo_core
```

(The task-specified command is `cargo check -p fo3_gamebryo_core` with
CARGO_BUILD_JOBS=2 under flock; the RUSTUP_HOME/CARGO_HOME/PATH env is
the VM toolchain location used by prior CK lanes, same toolchain.)

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **0** (`grep -c '^warning'` on the log = 0).
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 16.16s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-niavobject-fix2/cargo-check.log
  (19 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w16 NIAVOBJECT FIX2 commit d19e91c
type-checks on the VM for fo3_gamebryo_core: 0 errors, 0 warnings.
The scene_graph.rs delta (rows 00826550 / 0082e990) compiles.
NIAVOBJECT FIX2 is **batch-ready** on the compile side. No tests were
run (compile-only lane); no rows were flipped by this lane.

## Cleanup

- Target dir was 49M; removed after the check.
- Kept in scratch: s2-archive-w16-niavobject-fix2.tar, cargo-check.log,
  extracted tree/.
