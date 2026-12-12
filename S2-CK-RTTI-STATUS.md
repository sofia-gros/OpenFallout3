# S2-CK-RTTI Status — CHECK-PASS
- Target commit: 0b403055b45ca15bd34ff4e5ee115c0b4fc24f3c (archived by name, regardless of HEAD)
- Worktree: A:\Project\openfo3-s2-w27 (branch port/s2-w27)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rtti/
- Archive: PC git archive tar A:\tmp\s2-ck-rtti.tar, 10,291,200 bytes
  - PC SHA-256: 79C5412D87107C9A2FBDEF405EAF656C9432DE27978CF30266D9AF49DEF5AB9E
  - VM SHA-256: 79c5412d87107c9a2fbdef405eaf656c9432de27978cf30266d9af49def5ab9e — MATCH
- Toolchain: rustc/cargo 1.99.1 (rustup toolchain dir on PATH), flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-rtti/target
- Note: first ssh-pc call was interrupted by a service restart; tar was verified present on PC before scp (no duplicate archive side-effect issue).

## cargo check -p fo3_gamebryo_core — PASS
- Exit 0, Finished dev profile in 33.01s
- Warnings: 0 total, 0 in new module rtti_objects.rs
- Log: step2-scratch-ck-rtti/check.log

## cargo test -p fo3_gamebryo_core (full crate) — PASS
- Exit 0
- Unit tests: 6 passed; 0 failed; 0 ignored; 0 filtered out
  - rtti_objects::tests::rtti_object_count_matches_extracted_census ... ok
  - rtti_objects::tests::rtti_names_are_unique ... ok
  - tests::test_from_euler_xyz ... ok
  - tests::test_pipe_rotation_exact_alignment ... ok
  - tests::test_transform_composition ... ok
  - tests::test_to_mat4 ... ok
- Doc-tests: 0 passed; 0 failed
- Warnings: 0
- Log: step2-scratch-ck-rtti/test.log
- Full-crate actuals match implementation claim: rtti tests 2/2 + 4 other crate tests = 6/6.

VERDICT: CHECK-PASS
