# S2-CK-BARTER status — VM compile pre-check of BARTER w05 stack (NEW PROTOCOL)

Lane: S2-CK-BARTER (VM compile pre-check, owner protocol 2026-12-05 00:39 JST).
Scope ONLY: does the w05 stack at HEAD 37e53e8 type-check? Substance
re-audit already PASSed in S2-V-BARTER-RERUN items 1–3, and its only
blocker (2 docstring decompiler identifiers in golden_gen.py) was fixed
and independently re-verified by S2-W1-BARTER-NAMINGFIX at 37e53e8.
No code changes, no commits, no pushes, no test runs, no flips.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route (proven route of S2-CK-MOPP)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w05 run
   `git archive --format=tar -o A:\tmp\s2-archive-w05.tar HEAD`
   - `git rev-parse HEAD` = 37e53e82d6153916510f06eedaad8f69ec6c433b
     (commit 37e53e8, as expected; `git status --porcelain` empty =
     tree clean; source tree only, no .git)
   - tar on PC: 10,045,440 bytes
   - PC SHA-256 (certutil): 964a5bdabf2e0e55b5336a58f06c1824be5257c06a11e1ff157a6cbf253f78da
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-barter/s2-archive-w05.tar
   - VM size: 10,045,440 bytes
   - VM SHA-256: 964a5bdabf2e0e55b5336a58f06c1824be5257c06a11e1ff157a6cbf253f78da
     — matches the PC side exactly.
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-barter/tree/
   (spot check: the extracted golden_gen.py lines 166/178 carry the
   descriptive "merchant buy factor" / "merchant sell factor" docstrings
   of the 37e53e8 naming fix.)
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-barter/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-barter/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_ui --all-targets
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup default
toolchain 1.99.1-x86_64-unknown-linux-gnu under
~/workspace/.rustup.

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (no `error` lines in the log).
- Warnings: **2** (count of distinct warnings; the log's third
  `warning:` line is cargo's summary line):
  - 1× unused import (`Read`, crates/fo3_esm/src/records/image_space.rs:32)
  - 1× variable does not need to be mutable (crates/fo3_esm/src/records/dial.rs:471)
  - Log summary line: `warning: fo3_esm (lib) generated 2 warnings`
  - Both warnings are pre-existing in the fo3_esm dependency lib;
    **0 warnings in fo3_ui itself** (lib and all targets type-check).
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-barter/cargo-check.log
- Duration: `Finished dev profile in 22.69s` of cargo time.

## Verdict

**CHECK-PASS (exit 0)** — the w05 BARTER stack at 37e53e8 type-checks
on the VM (`cargo check -p fo3_ui --all-targets`, lib AND test code).
Combined with the S2-V-BARTER-RERUN substance PASS (items 1–3) and the
S2-W1-BARTER-NAMINGFIX naming fix at this HEAD, BARTER is
**batch-ready**. No rows flipped by this lane; the flip still rests on
the coordinator's PC batch confirmation `cargo test -p fo3_ui` on
w05 @ 37e53e8 (per the S2-V-BARTER-RERUN / NAMINGFIX records).

## Cleanup

- Target dir was 87M; removed after the check per protocol.
- Kept in scratch: s2-archive-w05.tar, cargo-check.log, extracted tree/.
