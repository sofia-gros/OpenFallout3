# S2-CK-INI-R status — VM compile pre-check re-run of INI w08 stack (NEW PROTOCOL)

Lane: S2-CK-INI-R (VM compile pre-check re-run, cargo check only — no PC
builds/tests, no code changes, no fixes, no flips). Scope ONLY: does the
w08 INI stack at 3d05053 (after the S2-W1-INI-CENSUS census-golden fix,
commit 3d05053: golden_ini.tsv `referenced` 535 -> 572) type-check in lib +
test targets? Crates: fo3_ui + fo3_bsa.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route (proven route per S2-CK-MOPP-STATUS.md / S2-CK-INI-STATUS.md)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w08 run
   `git archive --format=tar -o A:\tmp\s2-archive-w08-ini-r.tar HEAD`
   - `git rev-parse HEAD` = 3d05053a38542e47386b02a9362c0ef4f70cc0dd
     (commit 3d05053, as expected; `git status --porcelain` empty = tree
     CLEAN; source tree only, no .git)
   - tar on PC: 10,086,400 bytes
   - PC SHA-256: D18E24D5E22D3DE0175CA2E16860420036E86420691573CCDB499A27035DF65D
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-ini-r/s2-archive-w08-ini-r.tar
   - VM size: 10,086,400 bytes
   - VM SHA-256: d18e24d5e22d3de0175ca2e16860420036e86420691573ccdb499a27035df65d
     (matches PC, verified both sides)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-ini-r/tree/
4. Check runs on VM under the flock rule (see below).

## Check commands

```
cd ~/workspace/openfallout3/step2-scratch-ck-ini-r/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-ini-r/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_ui --all-targets
flock -w 1800 ~/workspace/.cargo-build.lock env \
  (same env) \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_bsa --all-targets
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup toolchain
1.99.1 under ~/workspace/.rustup / ~/workspace/.cargo/bin.

## Results (verbatim counts per crate)

- **fo3_ui (`cargo check -p fo3_ui --all-targets`): exit code 0**
  - Errors: 0.
  - Warnings: **2** — both pre-existing in the fo3_esm dependency lib,
    none in fo3_ui itself:
    - 1× unused import (`Read`, crates/fo3_esm/src/records/image_space.rs:32)
    - 1× variable does not need to be mutable (crates/fo3_esm/src/records/dial.rs:471)
    - Log summary line: `warning: fo3_esm (lib) generated 2 warnings`
    - Log: `Finished dev profile [unoptimized + debuginfo] target(s) in 19.19s`
  - Full log: ~/workspace/openfallout3/step2-scratch-ck-ini-r/cargo-check-fo3_ui.log
- **fo3_bsa (`cargo check -p fo3_bsa --all-targets`): exit code 0**
  - Errors: 0.
  - Warnings: **0**.
  - Log: `Finished dev profile [unoptimized + debuginfo] target(s) in 0.37s`
  - Full log: ~/workspace/openfallout3/step2-scratch-ck-ini-r/cargo-check-fo3_bsa.log

Identical warning profile to the prior S2-CK-INI check at 0312e13.

## Verdict

**CHECK-PASS (both crates exit 0, --all-targets)** — the w08 INI stack at
3d05053 type-checks on the VM in lib + test targets, including the
regenerated golden_ini.tsv census test target. Combined with the prior
S2-CK-INI PASS at 0312e13, the S2-V-INI element re-audit PASS, and the
S2-W1-INI-CENSUS stale-golden diagnosis/fix at 3d05053, INI is
**batch-ready**; the actual test pass/fail (incl.
default_ini_census_matches_golden against the corrected golden 572)
rests on the coordinator's PC batch `cargo test -p fo3_ui -p fo3_bsa`
on w08 @ 3d05053. No tests were run in this lane; no rows flipped.

## Cleanup

- Target dir (88M) removed after the check.
- Kept in scratch: s2-archive-w08-ini-r.tar, cargo-check-fo3_ui.log,
  cargo-check-fo3_bsa.log, extracted tree/.
