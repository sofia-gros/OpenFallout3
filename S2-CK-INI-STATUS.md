# S2-CK-INI status — VM compile pre-check of INI w08 stack (NEW PROTOCOL)

Lane: S2-CK-INI (VM compile pre-check, cargo check only — no PC builds/tests,
no code changes, no flips). Scope ONLY: does the w08 INI stack at 0312e13
type-check in lib + test targets? Element re-audit already PASSed in
S2-V-INI; the test-only fix is S2-W1-INI-TESTFIX (commit 0312e13). The
defective-test correction itself is proven only by the PC batch test run.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Crate scope (from S2-V-INI-STATUS.md §6 + S2-W1-INI-TESTFIX-STATUS.md)

- fo3_ui (ini_registry.rs, token_reader.rs, ini.rs, lib.rs; the testfix
  touched only crates/fo3_ui/src/token_reader.rs test code)
- fo3_bsa (crc32.rs, lib.rs)

## Route (proven route per S2-CK-MOPP-STATUS.md)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w08 run
   `git archive --format=tar -o A:\tmp\s2-archive-w08-ini.tar HEAD`
   - `git rev-parse HEAD` = 0312e137dc54d52a41c5e5fb5970918ffa9182a3
     (commit 0312e13, as expected; source tree only, no .git)
   - tar on PC: 10,086,400 bytes
   - PC SHA-256: 48E184D0E8CFDCB51AD670FDB40B053B05B65E4726818D8D0CEE8BA879029157
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-ini/s2-archive-w08-ini.tar
   - VM size: 10,086,400 bytes
   - VM SHA-256: 48e184d0e8cfdcb51ad670fdb40b053b05b65e4726818d8d0cee8ba879029157
     (matches PC, verified both sides)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-ini/tree/
4. Check runs on VM under the flock rule (see below).

## Check commands

```
cd ~/workspace/openfallout3/step2-scratch-ck-ini/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-ini/target \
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
    - Log: `Finished dev profile [unoptimized + debuginfo] target(s) in 23.61s`
  - Full log: ~/workspace/openfallout3/step2-scratch-ck-ini/cargo-check-fo3_ui.log
- **fo3_bsa (`cargo check -p fo3_bsa --all-targets`): exit code 0**
  - Errors: 0.
  - Warnings: **0**.
  - Log: `Finished dev profile [unoptimized + debuginfo] target(s) in 0.73s`
  - Full log: ~/workspace/openfallout3/step2-scratch-ck-ini/cargo-check-fo3_bsa.log

## Verdict

**CHECK-PASS (both crates exit 0, --all-targets)** — the w08 INI stack at
0312e13 type-checks on the VM in lib + test targets, including the
corrected `hex_letter_a_terminates_the_parse` test code. Combined with the
S2-V-INI element re-audit PASS, INI is **batch-ready**; the actual test
pass/fail rests on the coordinator's PC batch `cargo test -p fo3_ui -p fo3_bsa`
on w08 @ 0312e13.

## Cleanup

- Target dir (88M) removed after the check.
- Kept in scratch: s2-archive-w08-ini.tar, cargo-check-fo3_ui.log,
  cargo-check-fo3_bsa.log, extracted tree/.
