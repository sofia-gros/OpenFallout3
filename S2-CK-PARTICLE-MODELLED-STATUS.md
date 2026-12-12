# S2-CK-PARTICLE-MODELLED — VM cargo-check pre-check of PARTICLE modelled-fix

Lane: S2-CK-PARTICLE-MODELLED (VM only, no PC builds/tests, no ledger flips, no code changes)
Date: 2026-12-05

## Verdict: CHECK-PASS

## Target / HEAD gate

- PC worktree: `A:\Project\openfo3-s2-w27`, branch `port/s2-w27`
- `git rev-parse HEAD` = `333068815c10ae3765fc97021401e00e65104248` — exactly the named target commit 3330688 (HEAD has NOT advanced past it, so archive = named commit = HEAD)
- `git rev-parse 3330688` = same full hash; parent is c4a23b3 as briefed
- `git status --porcelain`: empty — tree CLEAN
- Commit: `3330688 STEP2 S2-W3-PARTICLE-MODELLED-FIX: settle 9 modelled PARTICLE rows from the binary (world update order/identity reset, factory ctor values, destroy base calls, interpolator clone/register ops, skin-geom flag order, partition call args)`
- Diff vs parent (c4a23b3): 3 files, 76 insertions(+), 33 deletions(-):
  - `crates/fo3_render/src/particle_mesh_emitter.rs`
  - `crates/fo3_render/src/particle_system.rs`
  - `crates/fo3_render/src/particles.rs`

## Transfer route (proven route, followed exactly)

1. PC: `git archive --format=tar -o A:\tmp\s2-ck-particle-modelled.tar 333068815c10ae3765fc97021401e00e65104248` in `A:\Project\openfo3-s2-w27`.
   - PC-side SHA-256 (certutil): `31449fd2ad91a0d9cacd2a8a2d4662b50d1bdbfb105ecc6c4d54ac8ac3ae2451`
   - Size: 10,188,800 bytes
2. scp of that ONE explicit tar file to the VM (options inline and quoted, never in a shell variable; no key files read/copied — only the tar path was the source). Transfer was waited to completion before extracting.
   - Scratch: `~/workspace/openfallout3/step2-scratch-ck-particle-modelled/` (never /tmp)
3. VM SHA-256: `31449fd2ad91a0d9cacd2a8a2d4662b50d1bdbfb105ecc6c4d54ac8ac3ae2451` — **MATCHES PC (yes)**. Size 10,188,800 bytes matches.
4. Extracted to `~/workspace/openfallout3/step2-scratch-ck-particle-modelled/src/`; all 3 changed files present (`particle_system.rs`, `particle_mesh_emitter.rs`, `particles.rs`).

## Check run

Command:
```
flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-particle-modelled/target cargo check -p fo3_render
```
- VM cargo/rustc: 1.99.1 (cargo 1.99.1 5f94df478; rustc 1.99.1 58cf8f9c3) — invoked from rustup toolchain dir `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/` (`~/.cargo/bin` shims absent, as briefed).
- Exit code: **0**
- Errors: **0**
- Duration: 56.91 s (`Finished dev profile [unoptimized + debuginfo] target(s) in 56.91s`) — consistent with the fix lane's reported 59 s.
- Full log: `~/workspace/openfallout3/step2-scratch-ck-particle-modelled/cargo-check.log`

## Warnings by file (10 individual warnings + 2 cargo summary lines)

All pre-existing, **NONE in any changed particle file** (`grep -E "particle_system|particle_mesh_emitter|particles\.rs" cargo-check.log` = no matches):

- Dependency `fo3_esm`: 2 warnings
  - unused import `Read` — `crates/fo3_esm/src/records/image_space.rs:32`
  - variable does not need to be mutable — `crates/fo3_esm/src/records/dial.rs:471`
- `fo3_render` lib: 8 warnings
  - deprecated `std::i16` module / `i16::MAX` (×3) — `crates/fo3_render/src/animation.rs:17,195,208`
  - unused variable `device` (×3) — `crates/fo3_render/src/scene/actor.rs:117,434,492`
  - fields `hdr_texture`, `bloom_a`, `bloom_b` never read — `crates/fo3_render/src/post.rs:283`
  - field `uniform_bind_group_layout` never read — `crates/fo3_render/src/ui/pipeline.rs:20`

## Scope notes

- Independent confirmation only: cargo check only, no tests, no PC builds/tests, no ledger flips.
- This matches the fix lane's own report (passing, only pre-existing warnings elsewhere, none in particle files).
