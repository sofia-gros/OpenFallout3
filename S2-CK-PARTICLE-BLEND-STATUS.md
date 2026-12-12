# S2-CK-PARTICLE-BLEND — VM cargo-check

- Lane: S2-CK-PARTICLE-BLEND (VM, flock-serialized)
- Date: 2026-12-05 (JST)
- Worktree (PC): A:\Project\openfo3-s2-w27
- Branch: port/s2-w27
- Commit checked: c4a23b36fd78a3d8266e0e55714417f84bb3011b
- Crate: fo3_render
- Changed file in scope: crates/fo3_render/src/particle_system.rs

## Proven route / verification

1. PC HEAD verified via ssh-pc.sh (windowless):
   - `git rev-parse HEAD` = `c4a23b36fd78a3d8266e0e55714417f84bb3011b` — matches requested commit exactly.
   - `git branch --show-current` = `port/s2-w27`
   - `git status --porcelain` = empty — clean tree.
2. PC `git archive --format=tar` of that exact commit → `A:\tmp\s2-w27-c4a23b36.tar` (10,188,800 bytes)
   - PC SHA-256: FD47F4E692969FDDD35697A0F6A92ED5F31C11DEEDED9540489D5D7A1218AAE2
3. Single-file scp (options inline and quoted, never in a shell variable) to VM scratch:
   - `~/workspace/openfallout3/step2-scratch-ck-particle-blend/s2-w27-c4a23b36.tar`
   - VM SHA-256: fd47f4e692969fddd35697a0f6a92ed5f31c11deeded9540489d5d7a1218aae2 — **matches PC**.
4. Extracted to `~/workspace/openfallout3/step2-scratch-ck-particle-blend/src/`
5. Command run:
   ```
   flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_render
   ```
   Toolchain: VM rustup toolchain dir `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/` — cargo 1.99.1, rustc 1.99.1 (`~/.cargo/bin` shims absent, as briefed).
   Full log: `~/workspace/openfallout3/step2-scratch-ck-particle-blend/cargo-check.log`

## Result

- **Exit code: 0**
- **Errors: 0**
- **Warnings: 10 individual warnings** (plus 2 cargo summary lines):
  - `fo3_esm` (dependency): 2 warnings
    - unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32
    - variable does not need to be mutable — crates/fo3_esm/src/records/dial.rs:471
  - `fo3_render`: 8 warnings
    - deprecated `std::i16` module / `i16::MAX` (×3) — crates/fo3_render/src/animation.rs:17,195,208
    - unused variable `device` (×3) — crates/fo3_render/src/scene/actor.rs:117,434,492
    - fields `hdr_texture`, `bloom_a`, `bloom_b` never read — crates/fo3_render/src/post.rs:283
    - field `uniform_bind_group_layout` never read — crates/fo3_render/src/ui/pipeline.rs:20
- **Warnings touching the changed file `crates/fo3_render/src/particle_system.rs`: NONE.**
  - `grep particle_system cargo-check.log` returned no matches. All 10 warnings are pre-existing in other files/crates, none in the changed file.
- Finished: `Finished dev profile [unoptimized + debuginfo] target(s) in 1m 00s`

## Verdict

**CHECK-PASS** — `cargo check -p fo3_render` exited 0 at commit c4a23b36fd78a3d8266e0e55714417f84bb3011b, with 0 errors and no warnings in the changed file (particle_system.rs); the 10 warnings present are all pre-existing elsewhere.
