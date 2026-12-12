# S2-CK-GEN-ACC-5 STATUS
Lane: S2-CK-GEN-ACC-5 (VM cargo-check pre-check, no code changes, no flips)
Target commit: e78ad892f41f25cad2f89d2ae0268291172740f0 (branch port/s2-w31, PC worktree A:\Project\openfo3-s2-w31)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-acc-5/
Crates to check: fo3_combat, fo3_ui, fo3_gamebryo_core, fo3_esm, fo3_physics

## Stages
- [x] Status file created (early report)
- [x] PC git archive of e78ad89 → single tar → scp → SHA-256 verify (tar 14,858,240 bytes, SHA-256 2012b6027d7f0dcff9d8e2b66d42c20696d3d33350a052752979272d469267fe — PC and VM copies identical)
- [x] Extract (transfer fully complete before extraction; plain tar extract OK)
- [x] Blob-identity verification: 8/8 changed files' CRLF-normalized blob SHA-1s equal the git blobs of e78ad89 (ai_process bcdac61c…, form_accessors 5b0e21d5…, facegen_accessors 619eddf9…, gamebryo lib.rs 0adea5d7…, havok_accessors d9705adf…, physics lib.rs 6cbfeb76…, menu_accessors 88dbe31e…, tile_accessors 8082b244…)
  1. crates/fo3_combat/src/ai_process.rs
  2. crates/fo3_ui/src/menu_accessors.rs
  3. crates/fo3_ui/src/tile_accessors.rs
  4. crates/fo3_esm/src/form_accessors.rs
  5. crates/fo3_gamebryo_core/src/facegen_accessors.rs
  6. crates/fo3_gamebryo_core/src/lib.rs
  7. crates/fo3_physics/src/havok_accessors.rs
  8. crates/fo3_physics/src/lib.rs
- [x] cargo check under flock (CARGO_BUILD_JOBS=2, scratch CARGO_TARGET_DIR, rustc/cargo 1.99.1) — exit 0, 55.8 s
- [x] Verdict recorded

## Results
**PASS.** cargo check exit code **0** for `-p fo3_combat -p fo3_ui -p fo3_gamebryo_core -p fo3_esm -p fo3_physics` on the extracted e78ad89 tree (VM, rustc 1.99.1, log: step2-scratch-ck-gen-acc-5/check.log).

Warning counts per crate (all warnings are in pre-existing files; **0 warnings in any of the 8 changed files**, as expected):
- fo3_combat: 0 warnings
- fo3_ui: 0 warnings
- fo3_gamebryo_core: 1 warning (src/geometry.rs:907 unused_assignments — pre-existing, not a changed file)
- fo3_esm: 2 warnings (src/records/image_space.rs:32 unused import `Read`; src/records/dial.rs:471 unused_mut — both pre-existing, not changed files)
- fo3_physics: 5 warnings (src/mopp/assembler.rs ×3, src/mopp/splitter.rs ×2, all unused_mut — pre-existing, not changed files)

Blob-identity proof: tar SHA-256 matches PC (2012b602…67fe, 14,858,240 bytes); all 8 changed files' CRLF-normalized blob SHA-1s equal the `git ls-tree` blobs of e78ad89 (see stage list above). No code changes, no flips by this lane.
