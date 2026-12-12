# S2-CK-S003-NEXT11 — VM cargo-check lane status

- Lane: S2-CK-S003-NEXT11, VM cargo check for OpenFallout3 STEP 2, crate fo3_esm. INDEPENDENT confirmation (implementation lane already reported PASS at same commit).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*) via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. No tool result in this lane was flagged; had one been, it would be noted here and work would CONTINUE.

## Proven route / verification

- Worktree verified on PC (windowless, via ~/workspace/horizon-pc-setup/ssh-pc.sh):
  - Path: A:\Project\openfo3-s2-w01
  - Branch: port/s2-w01
  - HEAD: 92afc5f5c2ef40e871d00772bc13e085c434fa88 (matches the brief exactly — no need to archive a non-HEAD commit)
  - `git status --porcelain`: empty (clean tree)
  - Commit subject: `S003 NEXT11: component state rows 0045be60-0045c980`
  - Changed vs previous commit 5ef4ce3: crates/fo3_esm/src/component_state.rs (+460, new), crates/fo3_esm/src/lib.rs (+1)
- PC `git archive` of that exact named commit:
  - Command (on PC): `git archive --format=tar --output=A:\tmp\ck-s003-next11.tar 92afc5f5c2ef40e871d00772bc13e085c434fa88`
  - PC SHA-256 (certutil): bc6503292c92a5dba6eecf389c5c4d481327894d8c75557ea64bf862af975de3
- Transfer: single tar file scp'd to VM scratch `~/workspace/openfallout3/step2-scratch-ck-next11/ck-s003-next11.tar` (10,342,400 bytes). scp options were written inline and quoted on the command line, never stored in a shell variable. Transfer was waited to completion before extracting.
- VM SHA-256 verify: bc6503292c92a5dba6eecf389c5c4d481327894d8c75557ea64bf862af975de3 — **matches PC hash exactly (YES)**.
- Extracted to `~/workspace/openfallout3/step2-scratch-ck-next11/tree/`; changed files present: crates/fo3_esm/src/component_state.rs, crates/fo3_esm/src/lib.rs.

## Cargo check run

- Command:
  ```
  flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<toolchain-bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-next11/target ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_esm
  ```
  (VM toolchain cargo/rustc 1.99.1 invoked from the rustup toolchain dir with its bin dir on PATH; ~/.cargo/bin shims are absent on this VM. Working directory: the extracted tree.)
- Full log: ~/workspace/openfallout3/step2-scratch-ck-next11/cargo-check.log
- Exit code: 0
- Errors: 0
- Warnings: 2 total, both pre-existing baseline warnings in untouched files; none in the changed files (component_state.rs, lib.rs):
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32 (`use std::io::{self, Cursor, Read};`)
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471 (`let mut finish_response`)
- Tail: `warning: fo3_esm (lib) generated 2 warnings` / `Finished dev profile [unoptimized + debuginfo] target(s) in 20.40s`

## Verdict

**PASS** — `cargo check -p fo3_esm` exit 0, 0 errors, 2 warnings, both pre-existing (baseline) and in files untouched by this commit; no warning touches component_state.rs or lib.rs. Independent confirmation agrees with the implementation lane's PASS. No ledger rows flipped. No PC builds/tests run.
