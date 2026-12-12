# S2-CK-SHADOWSCENE-FIX2 — VM cargo-check record

- Date: 2026-12-05 (JST, per task handoff timestamp 02:40)
- Lane: S2-CK-SHADOWSCENE-FIX2 (VM cargo check, OpenFallout3 STEP 2)
- Crate: fo3_render
- Changed file in scope: crates/fo3_render/src/shadow_scene.rs

## Proven route / verification

- PC worktree: A:\Project\openfo3-s2-w25
  - `git rev-parse HEAD` = 51dd050cfc1da50dfbfec704657913e098949a75 — matches required commit exactly.
  - `git status --porcelain` = empty (clean tree).
  - `git branch --show-current` = port/s2-w25.
- PC `git archive --format=tar` of 51dd050cfc1da50dfbfec704657913e098949a75 → A:\tmp\s2-ck-shadowscene-fix2.tar
  - PC SHA-256: 1b0a30f9af2190fd7b876981064d830958ff5d8d55d0d91caf59246f739d1781
  - PC size: 10147840 bytes
- scp of that single tar file only (options inline and quoted, never in a shell variable) to VM scratch:
  - ~/workspace/openfallout3/step2-scratch-ck-shadowscene-fix2/s2-ck-shadowscene-fix2.tar
  - VM SHA-256: 1b0a30f9af2190fd7b876981064d830958ff5d8d55d0d91caf59246f739d1781 — matches PC hash.
  - VM size: 10147840 bytes — matches.
- Extracted to: ~/workspace/openfallout3/step2-scratch-ck-shadowscene-fix2/src/
- Scratch is under ~/workspace/openfallout3/ (never /tmp). No key material was read/copied/opened beyond the documented SSH identity use by the scp/ssh helpers themselves.

## Command run (VM)

```
flock -w 1800 ~/workspace/.cargo-build.lock \
  env PATH="$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH" \
      CARGO_BUILD_JOBS=2 \
      CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-shadowscene-fix2/target \
      cargo check -p fo3_render
```

- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/ (~/.cargo/bin shims absent on this VM, as stated in the brief).
- Full log: ~/workspace/openfallout3/step2-scratch-ck-shadowscene-fix2/cargo-check.log
- Duration: Finished `dev` profile in 59.28s per cargo.

## Result

- **Exit code: 0**
- **Errors: 0**
- **Warnings: 12 individual warnings total**
  - fo3_esm (lib): 2 warnings
  - fo3_render (lib): 10 warnings
  - (grep `^warning` count is 14 including the 2 per-crate summary lines.)

### Warnings touching the changed file (crates/fo3_render/src/shadow_scene.rs): 2

These are identical in location and text to those reported in the previous FIX check (S2-CK-SHADOWSCENE-FIX, commit 88b7410):

1. `shadow_scene.rs:379:26` — `warning: value assigned to 'factor' is never read` (`unused_assignments`): `let mut factor = 1.0f32;` is overwritten at line 390 (`factor = 1.0 - clamped * clamped;`) before the previous value is read.
2. `shadow_scene.rs:1324:14` — `warning: unused variable: 'link'` (`unused_variables`): `Some(link) => (` in `collect_and_apply_lights`; compiler suggests prefixing with underscore (`_link`).

Note on classification: a single-commit `git archive` carries no prior-commit history, so from this lane alone these 2 cannot be proven newly-introduced vs already present in the file before this commit. They DO touch the changed file, so they are reported as in-file warnings, not dismissed as pre-existing. They are unchanged from the previous commit's check.

### Warnings NOT touching the changed file: 10 (other files/crates)

- fo3_esm: unused import `Read` (crates/fo3_esm/src/records/image_space.rs:32); variable does not need to be mutable (crates/fo3_esm/src/records/dial.rs:471).
- fo3_render/src/animation.rs:17,195,208: deprecated `std::i16` module / `std::i16::MAX` constant (3 warnings).
- fo3_render/src/scene/actor.rs:117,434,492: unused variable `device` (3 warnings).
- fo3_render/src/post.rs:283: fields `hdr_texture`, `bloom_a`, `bloom_b` never read.
- fo3_render/src/ui/pipeline.rs:20: field `uniform_bind_group_layout` never read.

## Verdict

**CHECK-PASS**

- `cargo check -p fo3_render` exited 0 with 0 errors.
- 12 warnings total; 2 touch the changed file shadow_scene.rs (listed verbatim above, identical to the previous FIX check), 10 are in unrelated files/crates.
- No failing output to quote (there were no errors).
