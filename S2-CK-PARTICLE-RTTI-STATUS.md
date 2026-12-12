# S2-CK-PARTICLE-RTTI — VM cargo-check pre-check of PARTICLE-RTTI

Lane: S2-CK-PARTICLE-RTTI (VM only, no PC builds/tests, no flips, no code changes)
Date: 2026-12-05

## Verdict: CHECK-PASS

## HEAD gate

- PC worktree: `A:\Project\openfo3-s2-w27`, branch `port/s2-w27`
- `git rev-parse HEAD` = `15b6c8f8bfc3dd0af3a2bcbf800e479009be9ac6` — exact target commit; HEAD has NOT advanced past it, so the named commit = HEAD here.
- `git status --porcelain`: empty — tree CLEAN
- Named commit parent: `333068815c10ae3765fc97021401e00e65104248` (matches briefed parent 3330688)
- Impl lane record: S2-W3-PARTICLE-RTTI-IMPL-STATUS.md, files `crates/fo3_render/src/particle_system.rs` + `crates/fo3_render/src/particle_mesh_emitter.rs`

## Transfer route (proven route, followed exactly)

1. PC: `git archive --format=tar -o A:\tmp\s2-ck-particle-rtti.tar 15b6c8f8bfc3dd0af3a2bcbf800e479009be9ac6`
   - PC-side SHA-256 (certutil): `fb05f4cce892bfd31c65afb85c8913f1af4bc0ecf58c97b0402770332359f967`
   - Size: 10,188,800 bytes
2. scp of that ONE explicit tar file to the VM (options inline and quoted, never in a shell variable; no key files read/copied — only the tar path was the source). Transfer was waited to completion (exit 0) before extracting.
   - Scratch: `~/workspace/openfallout3/step2-scratch-ck-particle-rtti/` (never /tmp)
3. VM SHA-256 verified: `fb05f4cce892bfd31c65afb85c8913f1af4bc0ecf58c97b0402770332359f967` — **MATCHES PC**. Size 10,188,800 bytes matches. (Also matches the impl lane's recorded archive hash.)
4. Extracted to `~/workspace/openfallout3/step2-scratch-ck-particle-rtti/src/`; both touched files present (`particle_system.rs` 85,739 bytes, `particle_mesh_emitter.rs` 45,610 bytes).

## Check run

Command:
```
flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-particle-rtti/target cargo check -p fo3_render
```
(run from the extracted src dir, with the rustup toolchain bin dir on PATH)
- VM cargo/rustc: 1.99.1 (cargo 1.99.1 5f94df478; rustc 1.99.1 58cf8f9c3) — from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/` (`~/.cargo/bin` shims absent, as briefed).
- Exit code: **0**
- Errors: **0**
- Duration: ~64 s (`Finished dev profile in 1m 04s`)
- Full log: `~/workspace/openfallout3/step2-scratch-ck-particle-rtti/cargo-check.log`

## Warnings (10 individual, all pre-existing, NONE in the particle files)

- `fo3_esm` (dependency): 2 warnings
  - unused import `Read` — `crates/fo3_esm/src/records/image_space.rs:32`
  - variable does not need to be mutable — `crates/fo3_esm/src/records/dial.rs:471`
- `fo3_render`: 8 warnings
  - deprecated `std::i16` module / `i16::MAX` (×3) — `crates/fo3_render/src/animation.rs:17,195,208`
  - unused variable `device` (×3) — `crates/fo3_render/src/scene/actor.rs:117,434,492`
  - fields `hdr_texture`, `bloom_a`, `bloom_b` never read — `crates/fo3_render/src/post.rs:283`
  - field `uniform_bind_group_layout` never read — `crates/fo3_render/src/ui/pipeline.rs:20`
- Warnings in `particle_system.rs` / `particle_mesh_emitter.rs`: **NONE** — the only "particle" strings in the log are cargo `Checking <crate>` lines; no warning/error location references either file. This independently confirms the impl lane's report (8 fo3_render warnings, all pre-existing outside the particle files).

## Scope notes

- No tests run (cargo check only, per brief). No PC builds/tests run. No ledger rows flipped.
- This is the independent confirmation for the PARTICLE-RTTI commit 15b6c8f: compile axis PASS.
