# S2-MECH-INIT4-FIX — STATUS (fix lane for RA FAIL on INIT4 draft cd1ed58)

Updated: 2026-12-06 09:3x JST
State: **DONE — fix committed locally on branch init4-draft as ab814fc, no push**

## Defect (RA-proven, S2-RA-INIT4-STATUS.md)
Draft modelled row 0x00d99820's registration as a distinct "AtExit" kind vs
the other 12 rows' "CrtRegistry" kind. The binary shows NO such distinction:
all 13 cleanup VAs are referenced exactly once, as `push <cleanup>; call
0x00c00d1f`, and 0x00c00d1f is itself the CRT atexit wrapper (calls _onexit).
The apparent difference was a decompiler naming inconsistency in sibling
ledger traces. The outlier's REAL distinction is only its ReferenceCounted
release kind (dtor 0x008865a0) — correct, kept.

## Fix plan (surgical, one file)
File: crates/fo3_gamebryo_core/src/pointer_array_exit_cleanups.rs
1. Unify registration kind across all 13 descriptors: single variant for the
   0x00c00d1f CRT atexit wrapper registration. Other 12 rows' elements
   (array/count/dtor/release kind) unchanged.
2. ReferenceCounted separation for 0x00d99820 kept exactly.
3. Outlier-isolation test updated to pin the correct model: registration
   identical across all 13; distinction = release kind only. Mutation
   evidence to be recorded below.
4. Module doc + outlier fn doc corrected to match.
CRT reverse-order model and dtor seams untouched (RA PASS).

## Mechanics
- VM only; PC untouched (owner gaming). Clone:
  step2-scratch-mech-init4-draft/work, branch init4-draft.
- Verified before edits: HEAD = cd1ed58, working tree clean.
- New commit on init4-draft, local only, no push.
- cargo under flock -w 1800 ~/workspace/.cargo-build.lock,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, scoped runs.

## Results

Commit: **ab814fc85cd529cfbd6097d16cec46084993c7dc** on `init4-draft`
(parent cd1ed58). Local only, no push. Working tree clean after commit.

### Diff scope
- 1 file changed: `crates/fo3_gamebryo_core/src/pointer_array_exit_cleanups.rs`
  (+28 / −26 lines). Nothing else touched.
- `ExitCleanupRegistration` collapsed from two variants
  (`CrtRegistry` / `AtExit`) to the single variant `CrtAtExitWrapper`
  (the 0x00c00d1f CRT atexit wrapper). All 13 descriptors now carry it.
- Module doc paragraph and the 0x00d99820 per-row fn doc corrected:
  registration is identical for all 13; the outlier differs only in
  release kind.
- Row 0x00d99820 keeps `PointerReleaseKind::ReferenceCounted` exactly;
  the other 12 rows' array/count/dtor/release-kind elements unchanged.
  CRT reverse-order model and dtor seams untouched.

### Tests actually run (VM, flock, CARGO_BUILD_JOBS=2, private target dir
`step2-scratch-mech-init4-fix/target`)
- Scoped: `cargo test -p fo3_gamebryo_core pointer_array_exit_cleanups`
  → **7 passed / 0 failed** (incl. renamed test
  `outlier_differs_only_in_reference_counted_release`).
- Full crate: `cargo test -p fo3_gamebryo_core --lib`
  → **1020 passed / 0 failed** (1013 baseline + 7 module tests).
- Warnings in touched file: **0** (grep of full-crate log: the only
  mentions of the file are the 7 passing test lines; the crate's
  pre-existing warnings are in untouched files).

### Mutation evidence (in-place, restored from saved copy after each run)
1. Reintroduced a distinct registration variant assigned only to row
   0x00d99820 → scoped run **FAILED** (outlier test failed; 6 passed /
   1 failed). Restored.
2. Changed row 0x00d99820's release kind ReferenceCounted →
   CheckedVirtual → scoped run **FAILED** (outlier test +
   per-row-kind test failed; 5 passed / 2 failed). Restored.
3. After restore, scoped run re-verified green (7 passed / 0 failed)
   before committing; committed bytes are the restored fixed file
   (git diff vs cd1ed58 = the +28/−26 above).

### Environment note
cargo is not on this shell's PATH; used the rustup toolchain directly
(`/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin`
prepended to PATH). PC untouched throughout.
