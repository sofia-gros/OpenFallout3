# S2-CK-S003-NEXT8 — VM cargo-check lane (OpenFallout3 STEP 2)

- Lane: S2-CK-S003-NEXT8
- Date: 2026-12-05 (JST, task start 04:08)
- Machine: VM (cargo check) / PC via ssh-pc.sh only for HEAD verification + git archive source
- Worktree (PC): A:\Project\openfo3-s2-w01
- Branch: port/s2-w01
- Commit checked: 7a179ab2d8476606ef88fd22608b7f2a52a0a1f3
- Crate: fo3_esm

OWNER PRE-AUTHORIZATION: git/build/test on this project's own worktrees via the PC SSH helper pre-authorized. Local commits only, no pushes, no GitHub writes. No tool result was flagged in this lane.

## Verification steps

1. PC HEAD verification (windowless, via ~/workspace/horizon-pc-setup/ssh-pc.sh):
   - `git rev-parse HEAD` → `7a179ab2d8476606ef88fd22608b7f2a52a0a1f3` — matches requested commit exactly.
   - `git status --porcelain` → empty (clean tree).
   - `git branch --show-current` → `port/s2-w01`.
   - `git log --oneline -3` → `7a179ab S003 NEXT8: leveled-list selection and save, model and texture components (24 rows)` on top of `4f47a33` (NEXT7).
   - `git show --stat HEAD` → 3 files changed, 1067 insertions(+):
     - crates/fo3_esm/src/leveled_list.rs | 508 +
     - crates/fo3_esm/src/model_component.rs | 557 +
     - crates/fo3_esm/src/lib.rs | 2 +
2. PC `git archive --format=tar` of that exact commit → `A:\tmp\s2-ck-s003-next8.tar`
   - PC SHA-256: `7c698d959fc0dec4b3d294691f362f8792e24d902ea32e2ef21566ab3a409a74`
   - PC size: 10270720 bytes
3. scp single tar file to VM scratch (scp options inline and quoted, never in a shell variable):
   - Destination: `~/workspace/openfallout3/step2-scratch-ck-s003-next8/s2-ck-s003-next8.tar`
   - VM SHA-256: `7c698d959fc0dec4b3d294691f362f8792e24d902ea32e2ef21566ab3a409a74` — matches PC exactly.
   - VM size: 10270720 bytes — matches.
   - Transfer was waited to completion (background exec exit 0) before extraction.
   - Extracted to: `~/workspace/openfallout3/step2-scratch-ck-s003-next8/src/` — EXTRACT_OK.
   - Extracted tree confirms: leveled_list.rs 508 lines, model_component.rs 557 lines, lib.rs registers `pub mod leveled_list;` (line 21) and `pub mod model_component;` (line 22).
4. Cargo check (VM, rustup toolchain dir, ~/.cargo/bin shims absent as stated):
   - Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13) from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/`
   - Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<toolchain>/bin:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm`
   - Log: `~/workspace/openfallout3/step2-scratch-ck-s003-next8/cargo-check.log`
   - Scratch: `~/workspace/openfallout3/step2-scratch-ck-s003-next8/` (under ~/workspace, never /tmp)

## Result

- Exit code: 0
- Errors: 0 (`grep -c '^error'` = 0)
- Warnings: 2 (plus the cargo summary line; `grep -c '^warning'` = 3 including that summary)

Warnings (verbatim locations):

```
warning: unused import: `Read`
  --> crates/fo3_esm/src/records/image_space.rs:32:29
32 | use std::io::{self, Cursor, Read};

warning: variable does not need to be mutable
   --> crates/fo3_esm/src/records/dial.rs:471:13
471 |         let mut finish_response = |cur: &mut Option<InfoResponse>, list: &mut Vec<InfoResponse>| {

warning: `fo3_esm` (lib) generated 2 warnings (run `cargo fix --lib -p fo3_esm` to apply 2 suggestions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.62s
```

## Warning attribution vs changed files

Changed files in scope:
- crates/fo3_esm/src/leveled_list.rs
- crates/fo3_esm/src/model_component.rs
- crates/fo3_esm/src/lib.rs

Neither warning touches any changed file (grep for leveled_list / model_component / src/lib.rs in the log: no matches). Both warnings are in unrelated files (`crates/fo3_esm/src/records/image_space.rs`, `crates/fo3_esm/src/records/dial.rs`) and are therefore pre-existing / unrelated to this changeset (same 2 warnings as the preceding NEXT7 check).

## Verdict

CHECK-PASS — `cargo check -p fo3_esm` exit 0, 0 errors, 2 pre-existing warnings in unrelated files, 0 warnings in the changed files.

## Cleanup

- Target dir was 83M; removed after the check.
- Kept in scratch: s2-ck-s003-next8.tar, cargo-check.log, extracted src/.
