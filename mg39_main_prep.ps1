Set-Location A:\Project\openfo3-integrate
git checkout main
git log --oneline -1
git status --porcelain
# compare main versions of patched files against integrate pre-state (80d2d52)
git diff 80d2d52 main --stat -- crates/fo3_physics/src/wb1_b.rs crates/fo3_physics/src/wb2_e.rs crates/fo3_physics/src/lib.rs crates/fo3_gamebryo_core/src/lib.rs crates/fo3_render/src/lib.rs
