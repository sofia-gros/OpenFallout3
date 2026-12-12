# S2-CK-S003-NEXT5 — VM cargo-check lane

- Task: cargo check -p fo3_esm for OpenFallout3 STEP 2, worktree A:\Project\openfo3-s2-w01
- Commit checked: ab3aa82927a9fa409b947495d1132767d0383a26
- Branch (PC): port/s2-w01
- Date (JST): 2026-12-05

## Proven route verification

1. PC HEAD verification via `~/workspace/horizon-pc-setup/ssh-pc.sh` (windowless):
   - `git rev-parse HEAD` = `ab3aa82927a9fa409b947495d1132767d0383a26` — matches required commit exactly.
   - `git branch --show-current` = `port/s2-w01`
   - `git status --porcelain` = empty — clean tree.
2. PC `git archive --format=tar` of that exact commit to `A:\tmp\ck-s003-next5.tar`:
   - PC SHA-256: `8CFFB840E679470D4E35E968B56047FD5721DC2C5C5D452FC73A8763D73266D0`
   - PC size: 10188800 bytes
3. scp of that single tar file only to VM scratch `~/workspace/openfallout3/step2-scratch-ck-s003-next5/ck-s003-next5.tar` (scp options inline and quoted, never in a shell variable):
   - VM SHA-256: `8cffb840e679470d4e35e968b56047fd5721dc2c5c5d452fc73a8763d73266d0` — matches PC hash.
   - VM size: 10188800 bytes — matches.
4. Extracted to `~/workspace/openfallout3/step2-scratch-ck-s003-next5/src/`.

## Cargo check

Command run on VM:

```
flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm
```

- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13), invoked from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/` (no `~/.cargo/bin` shims on this VM).
- Scratch: `~/workspace/openfallout3/step2-scratch-ck-s003-next5/` (never /tmp)
- Full log: `~/workspace/openfallout3/step2-scratch-ck-s003-next5/cargo-check.log`
- Exit code: **0**
- Errors: **0**
- Warnings: **2**

### Warnings detail

Both warnings are pre-existing and do NOT touch the changed files (`crates/fo3_esm/src/form_core.rs`, `form_flags.rs`, `lib.rs`):

1. `warning: unused import: Read` — `crates/fo3_esm/src/records/image_space.rs:32:29`
   ```
   use std::io::{self, Cursor, Read};
   ```
2. `warning: variable does not need to be mutable` — `crates/fo3_esm/src/records/dial.rs:471:13`
   ```
   let mut finish_response = |cur: &mut Option<InfoResponse>, list: &mut Vec<InfoResponse>| {
   ```

Summary line from cargo: ``warning: `fo3_esm` (lib) generated 2 warnings``

No warning touches `form_core.rs`, `form_flags.rs`, or `lib.rs`.

## Verdict

**CHECK-PASS**

- Exit 0, 0 errors, 2 pre-existing warnings unrelated to the changed files.
- No failing output to quote.
