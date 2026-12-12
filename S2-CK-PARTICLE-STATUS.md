# S2-CK-PARTICLE status — VM compile pre-check of PARTICLE w27 stack (NEW PROTOCOL)

Lane: S2-CK-PARTICLE (VM compile pre-check, owner protocol 2026-12-05 00:39 JST).
Scope ONLY: does the w27 stack type-check? Element re-audit already PASSed
in S2-RA-PARTICLE-R (see S2-RA-PARTICLE-R-STATUS.md). No code fixes,
no tests, no commits, no pushes, no row flips.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Stack / crates

- Worktree: A:\Project\openfo3-s2-w27 @ commit b25527e
  (stack b05de92 + b25527e; HEAD verified on PC:
  b25527ec35ccb468bfe198ce70d5f1e1b0a00b35, tree CLEAN)
- Crates touched by the stack (per S2-W2-PARTICLE-FIX1-STATUS.md:
  3 files — fo3_nif blocks/particles.rs, fo3_render
  particle_mesh_emitter.rs, fo3_render particle_system.rs):
  **fo3_nif** and **fo3_render**. Both checked.

## Route (proven route, following S2-CK-MOPP-STATUS.md)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w27 run
   `git archive --format=tar -o A:\tmp\s2-archive-w27.tar HEAD`
   - `git rev-parse HEAD` = b25527ec35ccb468bfe198ce70d5f1e1b0a00b35
     (commit b25527e, as expected; source tree only, no .git)
   - tar on PC: 10,178,560 bytes
   - PC SHA-256: 0A557724B4FECF62A626477322F279B6FD62C09E99DCDC0AD0B5F9EE7EB12EE0
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-particle/s2-archive-w27.tar
   - VM size: 10,178,560 bytes
   - VM SHA-256: 0a557724b4fecf62a626477322f279b6fd62c09e99dcdc0ad0b5f9ee7eb12ee0
   - **SHA-256 matches PC side.**
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-particle/tree/

## Check commands

```
cd ~/workspace/openfallout3/step2-scratch-ck-particle/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-particle/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_nif
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-particle/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_render
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup toolchain
1.99.1 under ~/workspace/.rustup.

## Results

### fo3_nif
- **Exit code: 0**
- Errors: 0 (none)
- Warnings: 0
- Log summary: `Finished dev profile [unoptimized + debuginfo] target(s) in 22.24s`
- Full log: ~/workspace/openfallout3/step2-scratch-ck-particle/cargo-check-fo3_nif.log

### fo3_render
- **Exit code: 0**
- Errors: 0 (none)
- Warnings: **10** total — `fo3_esm (lib) generated 2 warnings` (dependency:
  unused import `Read` at crates/fo3_esm/src/records/image_space.rs:32;
  variable does not need to be mutable at crates/fo3_esm/src/records/dial.rs:471)
  and `fo3_render (lib) generated 8 warnings` (3× deprecated `std::i16` /
  `std::i16::MAX` in animation.rs, 3× unused variable `device` in
  scene/actor.rs, 2× dead-code fields in post.rs / ui/pipeline.rs).
  No warnings in the PARTICLE-touched files.
- Log summary: `Finished dev profile [unoptimized + debuginfo] target(s) in 48.12s`
- Full log: ~/workspace/openfallout3/step2-scratch-ck-particle/cargo-check-fo3_render.log

## Verdict

**CHECK-PASS (both exits 0)** — the w27 PARTICLE stack at b25527e
(b05de92 + b25527e) type-checks on the VM for both touched crates
(fo3_nif: 0 errors, 0 warnings; fo3_render: 0 errors, 10 warnings,
none in the touched files). Combined with the S2-RA-PARTICLE-R
element PASS, PARTICLE is **batch-ready** for a PC batch slot.
No tests run, no code changed, no rows flipped in this lane.

## Cleanup

- Target dir was 322M; removed after the checks.
- Kept in scratch: s2-archive-w27.tar, cargo-check-fo3_nif.log,
  cargo-check-fo3_render.log, extracted tree/.
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-particle/
