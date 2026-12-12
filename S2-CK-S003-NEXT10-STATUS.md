# S2-CK-S003-NEXT10 — VM cargo-check lane status

- Lane: S2-CK-S003-NEXT10, VM cargo check for OpenFallout3 STEP 2, crate fo3_esm.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*) via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. No tool result in this lane was flagged; had one been, it would be noted here and work would CONTINUE.

## Proven route / verification

- Worktree verified on PC (windowless, via ~/workspace/horizon-pc-setup/ssh-pc.sh):
  - Path: A:\Project\openfo3-s2-w01
  - Branch: port/s2-w01
  - HEAD: 5ef4ce356ea216b6829d10d3836e41d028c93b01 (matches the brief exactly)
  - `git status --porcelain`: empty (clean tree)
- PC `git archive` of that exact commit:
  - Command (on PC): `git archive --format=tar --output=A:\tmp\ck-s003-next10.tar 5ef4ce356ea216b6829d10d3836e41d028c93b01`
  - PC SHA-256 (certutil): b85860b229b5f9343bb65344972b12a1e265f93f65ff36b3c59a450d2caf59fb
- Transfer: single tar file scp'd to VM scratch `~/workspace/openfallout3/step2-scratch-ck-s003-next10/ck-s003-next10.tar` (10,321,920 bytes). scp options were written inline and quoted on the command line, never stored in a shell variable. Transfer was waited to completion before extracting.
- VM SHA-256 verify: b85860b229b5f9343bb65344972b12a1e265f93f65ff36b3c59a450d2caf59fb — matches PC hash exactly.
- Extracted to `~/workspace/openfallout3/step2-scratch-ck-s003-next10/tree/`; changed files present: crates/fo3_esm/src/reaction_component.rs, crates/fo3_esm/src/small_components.rs, crates/fo3_esm/src/lib.rs.

## Cargo check run

- Command:
  ```
  flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<toolchain-bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-s003-next10/target ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_esm
  ```
  (VM toolchain cargo/rustc 1.99.1 invoked from the rustup toolchain dir; ~/.cargo/bin shims are absent on this VM. Working directory: the extracted tree. Note: a first invocation without the toolchain bin dir on PATH failed before compiling with `could not execute process rustc -vV` — an environment PATH issue only; the run above with PATH set is the canonical result.)
- Full log: ~/workspace/openfallout3/step2-scratch-ck-s003-next10/cargo-check.log
- Exit code: 0
- Errors: 0
- Warnings: 2 total, both pre-existing in untouched files; none in the changed files (reaction_component.rs, small_components.rs, lib.rs):
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32 (`use std::io::{self, Cursor, Read};`)
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471 (`let mut finish_response`)
- Tail: `warning: fo3_esm (lib) generated 2 warnings` / `Finished dev profile [unoptimized + debuginfo] target(s) in 19.00s`

## Verdict

**CHECK-PASS** — `cargo check -p fo3_esm` exit 0, 0 errors, 2 warnings, both pre-existing and in files untouched by this commit; no warning touches reaction_component.rs, small_components.rs, or lib.rs.
