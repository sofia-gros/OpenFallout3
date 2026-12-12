# S2-CK-S003-NEXT13 — VM cargo-check lane status

- Lane: S2-CK-S003-NEXT13, VM cargo check for OpenFallout3 STEP 2, crate fo3_esm. INDEPENDENT confirmation (implementation lane S2-W3-S003-NEXT13 already reported PASS at same commit).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*) via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. No tool result in this lane was flagged; had one been, it would be noted here and work would CONTINUE.

## Proven route / verification

- Worktree verified on PC (windowless, via ~/workspace/horizon-pc-setup/ssh-pc.sh):
  - Path: A:\Project\openfo3-s2-w01
  - Branch: port/s2-w01
  - HEAD: 2172e7bcc90c3250b8fe3ba59ef5f101733506ce (matches target exactly — archived the NAMED commit, which was also HEAD)
  - Parent: 57500dc8836f3912f64733d167d57faf9da1e28c
  - `git status --porcelain`: empty (clean tree)
  - Commit subject: `S003 NEXT13: plugin file rows 00442150-0044a250`
  - Changed vs parent: crates/fo3_esm/src/plugin_file.rs (+572, new), crates/fo3_esm/src/lib.rs (+1) — 573 insertions, 0 deletions
- PC `git archive` of that exact named commit:
  - Command (on PC): `git archive --format=tar --output=A:\tmp\ck-s003-next13.tar 2172e7bcc90c3250b8fe3ba59ef5f101733506ce`
  - PC SHA-256 (certutil): cf4da0bea46b1be583954b1a040e3b2062e64e153850db24dbaa25b7dbc43b48
  - PC size: 10403840 bytes
- Transfer: single tar file scp'd to VM scratch `~/workspace/openfallout3/step2-scratch-ck-next13/ck-s003-next13.tar` (10403840 bytes, scp exit 0). scp options were written inline and quoted on the command line, never stored in a shell variable. Transfer was waited to completion before extracting.
- VM SHA-256 verify: cf4da0bea46b1be583954b1a040e3b2062e64e153850db24dbaa25b7dbc43b48 — **matches PC hash exactly (YES)**.
- Extracted to `~/workspace/openfallout3/step2-scratch-ck-next13/tree/`; changed files present: crates/fo3_esm/src/plugin_file.rs, crates/fo3_esm/src/lib.rs (line 36: `pub mod plugin_file;`).

## Cargo check run

- Command:
  ```
  flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<toolchain-bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-next13/target ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_esm
  ```
  (VM toolchain cargo/rustc 1.99.1 invoked from the rustup toolchain dir with its bin dir on PATH; ~/.cargo/bin shims are absent on this VM. Working directory: the extracted tree.)
- Full log: ~/workspace/openfallout3/step2-scratch-ck-next13/cargo-check.log
- Exit code: 0
- Errors: 0
- Warnings: 2 total, both pre-existing baseline warnings in untouched files; none in the changed files (plugin_file.rs, lib.rs):
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32 (`use std::io::{self, Cursor, Read};`)
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471 (`let mut finish_response`)
- Tail: `warning: fo3_esm (lib) generated 2 warnings` / `Finished dev profile [unoptimized + debuginfo] target(s) in 20.80s`

## Verdict

**PASS** — `cargo check -p fo3_esm` exit 0, 0 errors, 2 warnings, both pre-existing (baseline) and in files untouched by this commit; no warning touches plugin_file.rs or lib.rs. Independent confirmation agrees with the implementation lane's PASS. No ledger rows flipped. No PC builds/tests run.
