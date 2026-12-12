# S2-CK-S003-NEXT6 — VM cargo-check lane (OpenFallout3 STEP 2)

- Lane: S2-CK-S003-NEXT6
- Date: 2026-12-05 (JST, task start 03:34)
- Machine: VM (cargo check) / PC via ssh-pc.sh only for HEAD verification + git archive source
- Worktree (PC): A:\Project\openfo3-s2-w01
- Branch: port/s2-w01
- Commit checked: 2a8a3b1b77ab33d4ca4752a504b68ec4d952bf42
- Crate: fo3_esm

## Verification steps

1. PC HEAD verification (windowless, via ~/workspace/horizon-pc-setup/ssh-pc.sh):
   - `git rev-parse HEAD` → `2a8a3b1b77ab33d4ca4752a504b68ec4d952bf42` — matches requested commit exactly.
   - `git status --porcelain` → empty (clean tree).
   - `git branch --show-current` → `port/s2-w01`.
2. PC `git archive --format=tar` of that exact commit → `A:\tmp\s2-ck-s003-next6.tar`
   - PC SHA-256: `DEF26BCD66817249FACB93987B50BA67DE49BFEB4594BA669A52BF8CAB8E4447`
   - PC size: 10209280 bytes
3. scp single tar file to VM scratch (scp options inline and quoted, never in a shell variable):
   - Destination: `~/workspace/openfallout3/step2-scratch-ck-s003-next6/s2-ck-s003-next6.tar`
   - VM SHA-256: `def26bcd66817249facb93987b50ba67de49bfeb4594ba669a52bf8cab8e4447` — matches PC (case-insensitive).
   - VM size: 10209280 bytes — matches.
   - Note: an initial extraction attempt raced the still-running scp transfer and produced a truncated extract; the extract was discarded (`rm -rf src`) and re-extracted cleanly after the scp completed with verified SHA-256. No effect on the verdict.
   - Extracted to: `~/workspace/openfallout3/step2-scratch-ck-s003-next6/src/` — EXTRACT_OK, changed files present.
4. Cargo check (VM, rustup toolchain dir, ~/.cargo/bin shims absent as stated):
   - Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13) from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/`
   - Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm`
   - Log: `~/workspace/openfallout3/step2-scratch-ck-s003-next6/cargo-check.log`
   - Scratch: `~/workspace/openfallout3/step2-scratch-ck-s003-next6/` (under ~/workspace, never /tmp)

## Result

- Exit code: 0
- Errors: 0
- Warnings: 2

Warnings (verbatim locations):

```
warning: unused import: `Read`
  --> crates/fo3_esm/src/records/image_space.rs:32:29
32 | use std::io::{self, Cursor, Read};

warning: variable does not need to be mutable
   --> crates/fo3_esm/src/records/dial.rs:471:13
471 |         let mut finish_response = |cur: &mut Option<InfoResponse>, list: &mut Vec<InfoResponse>| {

warning: `fo3_esm` (lib) generated 2 warnings (run `cargo fix --lib -p fo3_esm` to apply 2 suggestions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.38s
```

## Warning attribution vs changed files

Changed files in scope:
- crates/fo3_esm/src/form_core.rs
- crates/fo3_esm/src/form_registry.rs
- crates/fo3_esm/src/linked_list.rs
- crates/fo3_esm/src/lib.rs

Neither warning touches any changed file. Both warnings are in unrelated files
(`crates/fo3_esm/src/records/image_space.rs`, `crates/fo3_esm/src/records/dial.rs`)
and are therefore pre-existing / unrelated to this changeset.

## Verdict

CHECK-PASS — `cargo check -p fo3_esm` exit 0, 0 errors, 2 pre-existing warnings in unrelated files, 0 warnings in the changed files.
