# S2-CK-S003-NEXT8-FIX — VM cargo-check record

- Lane: S2-CK-S003-NEXT8-FIX (VM cargo-check, OpenFallout3 STEP 2)
- Date: 2026-12-05 (JST)
- Worktree (PC): A:\Project\openfo3-s2-w01
- Expected commit: ab4f03fee76d542f9e18dc423d523bf4b1d4f6f1
- Branch: port/s2-w01
- Crate: fo3_esm
- Changed file in scope: crates/fo3_esm/src/leveled_list.rs

## Route verification

- PC HEAD verified via ssh-pc.sh (windowless): `ab4f03fee76d542f9e18dc423d523bf4b1d4f6f1` — matches expected.
- PC branch: `port/s2-w01` — matches.
- PC tree: `git status --porcelain` returned empty — clean.
- PC `git archive --format=tar` of the exact commit → `A:/tmp/s2-ck-s003-next8-fix.tar`
  - PC SHA-256: BA50E56686E8BE03326C4B60AB7AA03C5825AE9CBD2575E0E74D25AA4380CBA4
  - Size: 10270720 bytes
- scp: single file, options inline and quoted (never in a shell variable), transfer completed before extraction.
  - VM SHA-256: ba50e56686e8be03326c4b60ab7aa03c5825ae9cbd2575e0e74d25aa4380cba4 — matches PC (case-insensitive).
  - VM size: 10270720 bytes — matches.
- Extracted to: ~/workspace/openfallout3/step2-scratch-ck-s003-next8-fix/src/
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-s003-next8-fix/ (never /tmp)
- Toolchain: cargo 1.99.1 / rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (no ~/.cargo/bin shims on this VM)

## Command run

```
flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm
```

Full log: ~/workspace/openfallout3/step2-scratch-ck-s003-next8-fix/cargo-check.log

## Result

- Exit code: 0
- Errors: 0
- Warnings: 2 (plus the cargo summary line "generated 2 warnings")
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32:29
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13
- Warnings touching the changed file (crates/fo3_esm/src/leveled_list.rs): NONE.
- Both warnings are in unrelated files (image_space.rs, dial.rs) — pre-existing, not introduced by the changed file.
- Tail of output: `Finished dev profile [unoptimized + debuginfo] target(s) in 17.86s`

## Verdict

**CHECK-PASS**
