# S2-CK-BATCH-D status — VM compile pre-check of SAVE w10 stack (NEW PROTOCOL)

Lane: S2-CK-BATCH-D (VM compile pre-check, owner protocol 2026-12-05 00:39 JST).
Scope ONLY: does the w10 SAVE stack type-check? Element re-audit already PASSed
in S2-RA-SAVE-R (see S2-RA-SAVE-R-STATUS.md). No commits, no pushes, no PC builds,
no code fixes. No tool result carrying project output was flagged during this lane.

Item: **SAVE** — worktree A:\Project\openfo3-s2-w10 @ e98e8ac, crate fo3_save.
- Verified on PC before archive: `git rev-parse HEAD` =
  e98e8ac1038efe8aac3b186c8e1fd363e63e77df (commit e98e8ac, as expected),
  `git status --porcelain` empty (clean tree).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w10 run
   `git archive --format=tar -o A:\tmp\s2-archive-w10.tar HEAD`
   - tar on PC: 10,055,680 bytes
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-batch-d/s2-archive-w10.tar
   - VM size: 9.6M (10,055,680 bytes)
   - SHA-256: 424ec9e801ae390ef67ef5cae11c7b968dda76411ec6d5999f036f75c12ba677
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-batch-d/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-batch-d/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-batch-d/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_save
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: none (no errors to quote verbatim).
- Warnings: **2**, both in the dependency crate fo3_esm, none in fo3_save:
  - 1× unused import (`Read`, crates/fo3_esm/src/records/image_space.rs:32)
  - 1× variable does not need to be mutable (crates/fo3_esm/src/records/dial.rs:471)
  - Log summary line: `warning: fo3_esm (lib) generated 2 warnings`
- Dependencies checked before fo3_save: fo3_esm, fo3_script — both passed.
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-batch-d/cargo-check.log
- Duration: `Finished dev profile in 23.34s` of cargo time (wall longer
  including flock wait / index update under the shared VM lock).

## Verdict

**CHECK-PASS (exit 0)** — the w10 SAVE stack at e98e8ac type-checks on
the VM. Combined with the S2-RA-SAVE-R element PASS, SAVE is
**batch-ready** for a PC batch slot. Note: SAVE's flip also carries the
10/10 real-save byte-identical oracle from the original verification
(S2-V-SAVE on 52c553f; the re-audit confirms F2 does not fire on real
data, so that oracle stands unaffected by e98e8ac).

## Cleanup

- Target dir was 95M; removed after the check per brief.
- Kept in scratch: s2-archive-w10.tar, cargo-check.log, extracted tree/
  (11M).
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-batch-d/
