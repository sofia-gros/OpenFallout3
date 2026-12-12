# S2-CK-PARTICLE-CLONEITEMS — VM cargo check lane
- Started: 2026-12-05 05:49 JST
- Target commit (full): a0b3c9786226dbafa81e0c2e32b7e3b68aa89c87
  - PC worktree A:\Project\openfo3-s2-w27, branch port/s2-w27, HEAD == target (not advanced), parent 15b6c8f confirmed in log
- Route: PC git archive --format=tar of named commit -> A:\tmp\ck-cloneitems-a0b3c97.tar -> scp single file to VM scratch ~/workspace/openfallout3/step2-scratch-ck-cloneitems/ -> SHA verify -> extract to src/
- Tar: size 10188800 bytes
  - PC SHA-256: 62C12C4673E9A066443A691ABF5997FDF024389D19BAD7C2D719A964D6511AE4
  - VM SHA-256: 62c12c4673e9a066443a691abf5997fdf024389d19bad7c2d719a964d6511ae4
  - MATCH: YES
- Check: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-cloneitems/target cargo check -p fo3_render
  - Toolchain: cargo 1.99.1 / rustc 1.99.1 (rustup toolchain dir on PATH)
  - EXIT CODE: 0
  - ERRORS: 0
  - Log: ~/workspace/openfallout3/step2-scratch-ck-cloneitems/cargo-check.log
- Warnings: fo3_render lib generated 8 warnings (matches fix lane report); plus 2 warnings in dependency fo3_esm (10 actual warning blocks total, 12 grep lines incl. 2 summary lines)
  - fo3_render:
    1. crates/fo3_render/src/animation.rs:17 deprecated std::i16 module
    2. crates/fo3_render/src/animation.rs:195 deprecated i16::MAX
    3. crates/fo3_render/src/animation.rs:208 deprecated i16::MAX
    4. crates/fo3_render/src/scene/actor.rs:117 unused variable device
    5. crates/fo3_render/src/scene/actor.rs:434 unused variable device
    6. crates/fo3_render/src/scene/actor.rs:492 unused variable device
    7. crates/fo3_render/src/post.rs:283 fields hdr_texture/bloom_a/bloom_b never read
    8. crates/fo3_render/src/ui/pipeline.rs:20 field uniform_bind_group_layout never read
  - fo3_esm (dependency):
    9. crates/fo3_esm/src/records/image_space.rs:32 unused import Read
    10. crates/fo3_esm/src/records/dial.rs:471 variable does not need mut
  - Particle files: NO warnings in particle_system.rs or particle_mesh_emitter.rs (grep confirmed absent from log)
- RESULT: PASS
