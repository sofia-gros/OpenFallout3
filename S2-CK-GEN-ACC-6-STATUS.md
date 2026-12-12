# S2-CK-GEN-ACC-6 — Status

- Task: cargo-check GEN-ACC-6 commit 2060ec00045736bbc71ae7efdee61387a83acdda (branch port/s2-w51, PC worktree A:\Project\openfo3-s2-w51)
- Crates: fo3_physics, fo3_combat, fo3_navigation
- Stage: DONE — all 3 crates PASS
- Results (cargo 1.99.1, CARGO_BUILD_JOBS=2, flock-serialized):
  - fo3_physics: exit 0 PASS; own-lib warnings 5 (all pre-existing in mopp/assembler.rs + mopp/splitter.rs, none in havok_accessors.rs); dep warnings fo3_esm 2, fo3_gamebryo_core 1
  - fo3_combat: exit 0 PASS; own-lib warnings 0; dep warnings fo3_esm 2 only
  - fo3_navigation: exit 0 PASS; own-lib warnings 1 (pre-existing unused import glam::Vec3 in astar.rs:4, none in path_accessors.rs/lib.rs); dep warnings fo3_esm 2, fo3_gamebryo_core 1
- Blob SHA-1 identity (extracted tree vs PC git ls-tree @2060ec0, all LF, all MATCH):
  - crates/fo3_combat/src/explosion.rs f42700dfea64d047330d69c1f9bc25368d8af568
  - crates/fo3_navigation/src/lib.rs 559e9a962a2349e71fc19acc37bbc88af32f06d9
  - crates/fo3_navigation/src/path_accessors.rs f5493c7b1d773060472fc1aaabd2575c3ca6269b
  - crates/fo3_physics/src/havok_accessors.rs b18501a5d06fa18eb098d3a81d5436ae2cf30527
- Logs: ~/workspace/openfallout3/step2-scratch-ck-acc6/check-<crate>.log
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-acc6/
