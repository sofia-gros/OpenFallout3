# S2-CK-S003-NEXT4 — VM cargo-check lane

- Task: S2-CK-S003-NEXT4
- Date: 2026-12-05 (JST, per parent handoff timestamp 03:02)
- Worktree (PC): A:\Project\openfo3-s2-w01
- Branch: port/s2-w01
- Expected commit: 5c59cb8d0782c1d6626ce1966068d5752b81eab4
- Crate: fo3_esm
- Scratch (VM): ~/workspace/openfallout3/step2-scratch-ck-s003-next4/
- Log: ~/workspace/openfallout3/step2-scratch-ck-s003-next4/cargo-check.log

## Verification steps

1. PC HEAD verified via ~/workspace/horizon-pc-setup/ssh-pc.sh (windowless):
   - `git rev-parse HEAD` = `5c59cb8d0782c1d6626ce1966068d5752b81eab4` — matches expected exactly.
   - `git branch --show-current` = `port/s2-w01`
   - `git status --porcelain` = empty (clean tree).
2. PC `git archive --format=tar` of that exact commit → `A:\tmp\s2-ck-s003-next4.tar`
   - PC SHA-256: `C916E0E2A8B538102F37B43523DD429FC57D254D53691DB1D584C6AA52A6A02F`
   - PC size: 10168320 bytes
3. scp of that single tar file to VM scratch (scp options inline and quoted, never in a shell variable):
   - VM SHA-256: `c916e0e2a8b538102f37b43523dd429fc57d254d53691db1d584c6aa52a6a02f` — matches PC (case-insensitive).
   - Extracted to `~/workspace/openfallout3/step2-scratch-ck-s003-next4/src/`

## Cargo check

Command run on VM:
```
flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm
```
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), invoked from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/` (no ~/.cargo/bin shims on this VM).
- Exit code: **0**
- Errors: **0**
- Warnings: **2**

Warnings (verbatim locations):
1. `warning: unused import: Read` — `crates/fo3_esm/src/records/image_space.rs:32:29`
2. `warning: variable does not need to be mutable` — `crates/fo3_esm/src/records/dial.rs:471:13`

Summary line: ``warning: `fo3_esm` (lib) generated 2 warnings``

## Warning attribution vs changed files

Changed files in scope:
- crates/fo3_esm/src/container.rs
- crates/fo3_esm/src/enchantable.rs
- crates/fo3_esm/src/form_flags.rs
- crates/fo3_esm/src/lib.rs

**Neither warning touches any changed file.** Both warnings are in `crates/fo3_esm/src/records/image_space.rs` and `crates/fo3_esm/src/records/dial.rs`, i.e. pre-existing, unrelated to this changeset.

## Verdict

**CHECK-PASS**

- Exit 0, 0 errors, 2 pre-existing warnings only.
- No failing output to quote.
