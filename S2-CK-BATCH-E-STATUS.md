# S2-CK-BATCH-E status — VM compile pre-check of NIOBJECTNET w17 stack (NEW PROTOCOL)

Lane: S2-CK-BATCH-E (VM compile pre-check only, owner protocol
2026-12-05 00:39 JST; NO PC builds, NO code fixes, no commits, no pushes).
Scope ONLY: does the w17 stack type-check? Element re-audit already
PASSed in S2-RA-NIOBJECTNET-R (see S2-RA-NIOBJECTNET-R-STATUS.md).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w17 run
   `git archive --format=tar -o A:\tmp\s2-archive-w17.tar HEAD`
   - `git rev-parse HEAD` = a9b429e84343d47716c9e8efb5f1389810c4dfec
     (commit a9b429e, as expected; source tree only, no .git)
   - tar on PC: 10,096,640 bytes
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-batch-e/s2-archive-w17.tar
   - VM size: 10,096,640 bytes (matches PC)
   - SHA-256: d3d773e0aeb5e00effbe06469f35a4886d6b87848715f16134b51a00d603441a
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-batch-e/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-batch-e/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-batch-e/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_gamebryo_core
```

Toolchain (VM): cargo/rustc via ~/workspace/.cargo with
RUSTUP_HOME=~/workspace/.rustup (same setup as S2-CK-MOPP; no
rust-toolchain file in the archived tree).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: none.
- Warnings: none emitted in the log for fo3_gamebryo_core.
- Cargo summary: `Finished dev profile [unoptimized + debuginfo]
  target(s) in 16.48s` (wall time longer due to flock wait for the
  shared VM build lock).
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-batch-e/cargo-check.log
  (862 bytes, includes the EXIT:0 line appended by the lane).

## Verdict

**CHECK-PASS (exit 0)** — the w17 NIOBJECTNET stack at a9b429e
type-checks on the VM for crate fo3_gamebryo_core. Combined with the
S2-RA-NIOBJECTNET-R element PASS, NIOBJECTNET is **batch-ready**
for a PC batch slot.

## Cleanup

- Target dir was 49M; removed after the check.
- Kept in scratch: s2-archive-w17.tar, cargo-check.log, extracted
  tree/ (11M).
- No code was fixed in this lane; PC worktree untouched except the
  git archive / rev-parse reads.
