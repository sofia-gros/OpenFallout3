# S2-CK-S003-NEXT9 — VM cargo-check lane status

- Lane: S2-CK-S003-NEXT9, VM cargo check for OpenFallout3 STEP 2, crate fo3_esm.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*) via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. No tool result in this lane was flagged; had one been, it would be noted here and work would CONTINUE.

## Proven route / verification

- Worktree verified on PC (windowless, via ~/workspace/horizon-pc-setup/ssh-pc.sh):
  - Path: A:\Project\openfo3-s2-w01
  - Branch: port/s2-w01
  - HEAD: eefeb12f000f752e002bcdcb2940ed846ec17f53 (matches the brief's eefeb12 commit; full hash as recorded in S2-W3-S003-NEXT9-STATUS.md final report context — commit subject "S003 NEXT9: model name-set, texture-swap serialize/load, produce and race components (22 rows)", stacked on ab4f03f)
  - `git status --porcelain`: empty (clean tree)
- PC `git archive` of that exact commit:
  - Command (on PC): `git archive --format=tar --output=A:\tmp\ck-s003-next9.tar eefeb12f000f752e002bcdcb2940ed846ec17f53`
  - PC SHA-256 (certutil): d4b3bfc8927b4d7eb499583198d7c95c48754696b430cb2511d039413dbb856d
- Transfer: single tar file scp'd to VM scratch `~/workspace/openfallout3/step2-scratch-ck-s003-next9/ck-s003-next9.tar` (10,301,440 bytes). scp options were written inline and quoted on the command line, never stored in a shell variable. Transfer was waited to completion before extracting.
- VM SHA-256 verify: d4b3bfc8927b4d7eb499583198d7c95c48754696b430cb2511d039413dbb856d — matches PC hash exactly.
- Extracted to `~/workspace/openfallout3/step2-scratch-ck-s003-next9/tree/`; changed files present: crates/fo3_esm/src/texture_swap.rs, crates/fo3_esm/src/race_component.rs.

## Cargo check run

- Command:
  ```
  flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-s003-next9/target ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_esm
  ```
  (VM toolchain cargo/rustc 1.99.1 invoked from the rustup toolchain dir; ~/.cargo/bin shims are absent on this VM. Working directory: the extracted tree.)
- Full log: ~/workspace/openfallout3/step2-scratch-ck-s003-next9/cargo-check.log
- Exit code: 0
- Errors: 0
- Warnings: 2 total, both pre-existing in untouched files; none in the changed files (texture_swap.rs, race_component.rs, lib.rs):
  1. `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32 (`use std::io::{self, Cursor, Read};`)
  2. `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471 (`let mut finish_response`)
- Tail: `warning: fo3_esm (lib) generated 2 warnings` / `Finished dev profile [unoptimized + debuginfo] target(s) in 18.78s`

## Verdict

**CHECK-PASS** — `cargo check -p fo3_esm` exit 0, 0 errors, 2 warnings, both pre-existing and in files untouched by this commit; no warning touches texture_swap.rs, race_component.rs, or lib.rs.
