# S2-CK-F3BLK-CA-47 — VM cargo-check pre-check of CA-47

Lane: S2-CK-F3BLK-CA-47 (VM only, read-only check — no code changes, no ledger edits, no commits)
Date: 2026-12-05 (JST)

## Verdict: CHECK-PASS

## Target

- Worktree: A:\Project\openfo3-s2-w05
- HEAD verified on PC: 3b3ce99995d80cd7698a02025876be5c1f341346
  (`3b3ce99 port: F3BLK-CA slice 47 - 25 Setting initializers (ledger-S026 lines 1153-1177)`, parent 70a71c5)
- Tree clean on PC (`git status --porcelain` empty)
- Crate: fo3_ui

## Route (proven CK route, followed exactly)

1. PC via `~/workspace/horizon-pc-setup/ssh-pc.sh`: verified HEAD 3b3ce99 + clean tree,
   then `git archive --format=tar -o A:\tmp\ck-ca47.tar 3b3ce99995d80cd7698a02025876be5c1f341346`
   (10,731,520 bytes, PC SHA-256 fd11ab48c9083e622a2b6bf4e51afca14d94e184899f0c5e7b196d6cabbd51f3).
2. scp of that one explicit tar file to the VM (options inline and quoted, never in a
   shell variable; no other files copied). Transfer waited to full completion before extracting.
3. VM SHA-256 verified identical:
   `fd11ab48c9083e622a2b6bf4e51afca14d94e184899f0c5e7b196d6cabbd51f3`
   — scratch: `~/workspace/openfallout3/step2-scratch-ck-ca47/` (never /tmp).
4. Extracted via tarfile.next() + extractfile() route with per-member length checks:
   EXTRACTED_FILES=377, DIRS=63 (find -type f also 377).
5. Check run on VM under flock:
   `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-ca47/target cargo check -p fo3_ui`
   (VM cargo/rustc 1.99.1, invoked from rustup toolchain dir
   `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` with that dir on PATH,
   since `~/.cargo/bin` shims are absent. cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13))

## Result

- `cargo check -p fo3_ui` exit **0**, 0 errors, finished in 23.00s.
- fo3_ui itself: no warnings, no errors.
- Warnings (dependency only, pre-existing, outside scope): fo3_esm lib generated 2 warnings:
  - `unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32:29
  - `variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13
- Full log: `~/workspace/openfallout3/step2-scratch-ck-ca47/cargo-check.log`

## Scope limits

- No tests run, no code changes, no ledger edits, no commits in this lane.
