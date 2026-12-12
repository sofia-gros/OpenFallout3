# S2-CK-MOPP status — VM compile pre-check of MOPP w26 stack (NEW PROTOCOL)

Lane: S2-CK-MOPP (VM compile pre-check, owner protocol 2026-12-05 00:39 JST).
Scope ONLY: does the w26 stack type-check? Element re-audit already PASSed
in S2-RA-MOPP-R (see S2-RA-MOPP-R-STATUS.md). No commits, no pushes.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route (established for reuse by later check lanes)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w26 run
   `git archive --format=tar -o A:\tmp\s2-archive-w26.tar HEAD`
   - `git rev-parse HEAD` = 4970aaddf25395b5ae20ff8acb7adc6295351f6a
     (commit 4970aad, as expected; source tree only, no .git)
   - tar on PC: 10,209,280 bytes
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-mopp/s2-archive-w26.tar
   - VM size: 9.8M (10,209,280 bytes)
   - SHA-256: 62b07c3aeaf143bafbbf3191bb4e16851fc010ca12030d228a3c7efdbf39b7a2
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-mopp/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-mopp/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-mopp/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_physics
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup default
toolchain 1.99.1-x86_64-unknown-linux-gnu under
~/workspace/.rustup (no rust-toolchain file in the archived tree).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: none.
- Warnings: **5** (all in fo3_physics; count only per brief):
  - 1× unused import (`Extent`, crates/fo3_physics/src/mopp/assembler.rs:11)
  - 4× variable does not need to be mutable (assembler.rs:1487, 1506, 2247;
    splitter.rs:62)
  - Log summary line: `warning: fo3_physics (lib) generated 5 warnings`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-mopp/cargo-check.log
- Duration: finished in 1m 17s of cargo time (wall ~78 s incl. lock/index).

## Verdict

**CHECK-PASS (exit 0)** — the w26 MOPP stack at 4970aad type-checks on
the VM. Combined with the S2-RA-MOPP-R element PASS, MOPP is
**batch-ready** for a PC batch slot.

## Cleanup

- Target dir was 187M; removed after the check per brief.
- Kept in scratch: s2-archive-w26.tar, cargo-check.log, extracted tree/
  (11M).
