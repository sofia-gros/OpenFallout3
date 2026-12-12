# S2-CK-S003-NEXT3 — VM cargo-check lane (OpenFallout3 STEP 2)

- Lane: S2-CK-S003-NEXT3
- Date: 2026-12-05 (JST)
- Target worktree (PC): `A:\Project\openfo3-s2-w01`, branch `port/s2-w01`
- Target commit: `58cfad4a47fe875af696cff8c466b6337e6fa9ce`
- Crate: `fo3_esm`
- Scratch (VM): `~/workspace/openfallout3/step2-scratch-ck-s003-next3/` (src/, target/, cargo-check.log, tar)
- No pushes / no GitHub writes. Local verification only.

## Route / verification steps

1. PC HEAD verified via ssh-pc.sh (windowless):
   - `git rev-parse HEAD` → `58cfad4a47fe875af696cff8c466b6337e6fa9ce` (exact match)
   - `git branch --show-current` → `port/s2-w01`
   - `git status --porcelain` → empty (clean tree)
2. PC `git archive --format=tar` of the exact commit → `A:\tmp\ck-s003-next3.tar` (single file, deleted from PC after transfer).
   - PC SHA-256 (certutil): `a6b979c13ab5d18ba7c828094dbc2bbeca62b862867a3e4772ccfaa6212fa0e4`
3. scp of that one file to VM scratch (options inline and quoted).
   - VM SHA-256: `a6b979c13ab5d18ba7c828094dbc2bbeca62b862867a3e4772ccfaa6212fa0e4` — **match** (9.7 MB tar).
4. Extracted to scratch `src/` and ran, under the shared flock:
   `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm`
   - Toolchain: cargo 1.99.1 / rustc 1.99.1 from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` (VM has no `~/.cargo/bin` shims).
   - Full log: `step2-scratch-ck-s003-next3/cargo-check.log`

## Result

- **Exit code: 0**
- **Errors: 0**
- **Warnings: 2** (plus the cargo summary line)
  1. `warning: unused import: Read` — `crates/fo3_esm/src/records/image_space.rs:32`
  2. `warning: variable does not need to be mutable` — `crates/fo3_esm/src/records/dial.rs:471`
- Warning attribution: **neither warning touches the changed files** (`crates/fo3_esm/src/container.rs`, `crates/fo3_esm/src/lib.rs`); both are in unrelated pre-existing files (`records/image_space.rs`, `records/dial.rs`). No error/warning line in the log references `container.rs` or `lib.rs`.
- Finished: `Finished dev profile [unoptimized + debuginfo] target(s) in 16.95s`

## Verdict

**CHECK-PASS** — `cargo check -p fo3_esm` exits 0 at commit `58cfad4a47fe875af696cff8c466b6337e6fa9ce`; 0 errors, 2 pre-existing warnings outside the changed files.
