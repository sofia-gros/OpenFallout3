# S2-CK-BATCH-F status — VM compile pre-check of NIAVOBJECT w16 stack (NEW PROTOCOL)

Lane: S2-CK-BATCH-F (VM compile pre-check, owner protocol 2026-12-05 00:39 JST).
Scope ONLY: does the w16 stack at f6a3315 type-check? Element re-audit already
PASSed in S2-RA-NIAVOBJECT-R (see S2-RA-NIAVOBJECT-R-STATUS.md).
No PC builds, no code fixes, no commits, no pushes.

State: **DONE 2026-12-05 — verdict: CHECK-PASS = batch-ready.**

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w16 run
   `git archive --format=tar -o A:\tmp\s2-archive-w16.tar HEAD`
   - `git rev-parse HEAD` = f6a33150653800a25f900bc6b466ae401fbf7e0e
     (commit f6a3315, as expected; source tree only, no .git)
   - tar on PC: 10,158,080 bytes
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-batch-f/s2-archive-w16.tar
   - VM size: 10,158,080 bytes
   - SHA-256: d600bf332942842ceb7e1fd24237aae390e941ebe9d2a274a757433028532135
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-batch-f/tree/
4. Check runs on VM under the flock rule (see below).

## Check commands

```
cd ~/workspace/openfallout3/step2-scratch-ck-batch-f/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-batch-f/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_gamebryo_core

flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-batch-f/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_nif
```

Toolchain used (VM): the VM's rustup default toolchain under
~/workspace/.rustup (same setup as S2-CK-MOPP: cargo/rustc 1.99.1).

## Results (per crate)

- **fo3_gamebryo_core: exit code 0 — PASS**
  - Errors: none.
  - Warnings: none in the log.
  - Log summary: `Checking fo3_gamebryo_core v0.1.0 (.../crates/fo3_gamebryo_core)` then
    `Finished dev profile [unoptimized + debuginfo] target(s) in 17.49s`
  - Full log: ~/workspace/openfallout3/step2-scratch-ck-batch-f/cargo-check-gamebryo_core.log
- **fo3_nif: exit code 0 — PASS**
  - Errors: none.
  - Warnings: none in the log.
  - Log summary: `Checking fo3_nif v0.1.0 (.../crates/fo3_nif)` then
    `Finished dev profile [unoptimized + debuginfo] target(s) in 2.10s`
  - Full log: ~/workspace/openfallout3/step2-scratch-ck-batch-f/cargo-check-nif.log

No errors to record verbatim — both checks succeeded with zero errors.

## Verdict

**CHECK-PASS (both crates exit 0)** — the w16 NIAVOBJECT stack at f6a3315
type-checks on the VM. Combined with the S2-RA-NIAVOBJECT-R element PASS,
NIAVOBJECT is **batch-ready** for a PC batch slot. (This lane ran
`cargo check` only; the row flip still rests on the coordinator's PC
batch build/test.)

## Cleanup

- Target dir was 59M; removed after the checks per brief.
- Kept in scratch: s2-archive-w16.tar, cargo-check-gamebryo_core.log,
  cargo-check-nif.log, extracted tree/ (11M).
