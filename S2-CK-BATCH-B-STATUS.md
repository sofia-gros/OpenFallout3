# S2-CK-BATCH-B STATUS — VM compile pre-check (NEW PROTOCOL) for NISKIN

Lane: S2-CK-BATCH-B (VM cargo check only; NO PC builds, NO code fixes)
Item: NISKIN — worktree A:\Project\openfo3-s2-w29 @ d240a126d61e3d862542aa01ce02023c901e9b87
  (verified on PC before archive: `git rev-parse HEAD` =
  d240a126d61e3d862542aa01ce02023c901e9b87, `git status --porcelain` empty)
Re-audit: S2-RA-NISKIN PASS (see S2-RA-NISKIN-STATUS.md).

## Route taken
- On PC (via ssh-pc.sh, windowless): `git archive --format=tar -o
  A:\tmp\s2-archive-w29.tar HEAD` in A:\Project\openfo3-s2-w29 →
  tar 10,168,320 bytes.
- scp of that ONE named file only (options inline and quoted, never in a
  shell variable) to step2-scratch-ck-batch-b/s2-archive-w29.tar
  (SHA-256 298ee3315072850ffafdac18919e73236c8841fc74dbe2596fdefba8ea66f208).
- Extracted to step2-scratch-ck-batch-b/src/; checks run there under
  `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR=step2-scratch-ck-batch-b/target,
  RUSTUP_TOOLCHAIN=1.99.1-x86_64-unknown-linux-gnu.
- Crates checked (per S2-W2-NISKIN-STATUS.md / S2-RA-NISKIN-STATUS.md diff:
  fo3_nif/src/blocks/{skin,geometry}.rs + fo3_gamebryo_core/src/{skin_partition,
  geometry,lib}.rs): **fo3_nif** and **fo3_gamebryo_core** (the runtime crate).
  Note fo3_nif depends on fo3_gamebryo_core, so the fo3_nif check compiles
  fo3_gamebryo_core first.

## Results

### fo3_gamebryo_core — `cargo check -p fo3_gamebryo_core` — EXIT 101 (FAIL)
Log: step2-scratch-ck-batch-b/check-fo3_gamebryo_core.log
2 errors, both E0308 in the NEW file crates/fo3_gamebryo_core/src/geometry.rs,
verbatim:

```
error[E0308]: mismatched types
   --> crates/fo3_gamebryo_core/src/geometry.rs:794:65
    |
794 |                     *normal = inverse.transform_point_from_left(normal);
    |                                       ------------------------- ^^^^^^ expected `[f32; 3]`, found `&mut [f32; 3]`
    |                                       |
    |                                       arguments to this method are incorrect
    |
note: method defined here
   --> crates/fo3_gamebryo_core/src/geometry.rs:104:12
    |
104 |     pub fn transform_point_from_left(&self, point: [f32; 3]) -> [f32; 3] {
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^        ---------------
help: consider dereferencing the borrow
    |
794 |                     *normal = inverse.transform_point_from_left(*normal);
    |                                                                 +

error[E0308]: mismatched types
   --> crates/fo3_gamebryo_core/src/geometry.rs:805:65
    |
805 |                     *normal = inverse.transform_point_from_left(normal);
    |                                       ------------------------- ^^^^^^ expected `[f32; 3]`, found `&mut [f32; 3]`
    |                                       |
    |                                       arguments to this method are incorrect
    |
note: method defined here
   --> crates/fo3_gamebryo_core/src/geometry.rs:104:12
    |
104 |     pub fn transform_point_from_left(&self, point: [f32; 3]) -> [f32; 3] {
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^        ---------------
help: consider dereferencing the borrow
    |
805 |                     *normal = inverse.transform_point_from_left(*normal);
    |                                                                 +
```
Plus 1 warning (unused_assignments at geometry.rs:893) and the summary line:
`error: could not compile 'fo3_gamebryo_core' (lib) due to 2 previous errors; 1 warning emitted`

### fo3_nif — `cargo check -p fo3_nif` — EXIT 101 (FAIL, blocked by dependency)
Log: step2-scratch-ck-batch-b/check-fo3_nif.log
The check failed at the fo3_gamebryo_core dependency with exactly the same
2× E0308 errors verbatim above (geometry.rs:794 and geometry.rs:805).
fo3_nif's own code was never reached by rustc, so no fo3_nif-local errors
are proven or excluded — the crate cannot be assessed until the
fo3_gamebryo_core errors are fixed.

## Verdict: CHECK-FAIL — NOT batch-ready
- NISKIN does NOT enter the PC crate batch. A fix lane needs to fix the
  2× E0308 at fo3_gamebryo_core/src/geometry.rs:794 and :805
  (`transform_point_from_left(normal)` where `normal` is `&mut [f32; 3]`
  but the method takes `[f32; 3]` by value; compiler suggests `*normal`),
  then this pre-check re-runs (both crates).
- No code was fixed in this lane; no commits, no pushes. PC worktree
  untouched except the git archive read.
- Scratch: tar + both check logs kept in
  ~/workspace/openfallout3/step2-scratch-ck-batch-b/; private target dir
  (52 MB) removed at end.
