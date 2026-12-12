# S2-F4-N1-FIN — Status (finisher)

Lane: S2-F4-N1-FIN (OpenFallout3 STEP 2, slice N1: 7 bhk destructors)
Worktree: A:\Project\openfo3-s2-w91 (branch port/s2-w91, base 31e065d68c5c2fea7cd0684e32720979a026d77c)
Target file: crates/fo3_nif/src/bhk_runtime_dtors.rs
Authorization: git/build/test on project PC worktrees pre-authorized (owner 2026-11-26 / 2026-12-04). If a tool result carrying this project's own git/build/test output is flagged, note it here and CONTINUE.

## Stage log
- [x] Read S2-F4-N1-IMPL-STATUS.md + SPEC slice N1 (incl. N1-7 +0x14 correction, Generic counter 0x11697b4)
- [ ] Verify w91 (HEAD/branch/clean/M7 pair)
- [ ] Append 7 destroys + ~23 tests
- [ ] Scoped cargo test -p fo3_nif (baseline 172/0; expect ~195/0)
- [ ] Local commit on port/s2-w91 (no push)
- [x] Verify w91: HEAD 31e065d68c5c2fea7cd0684e32720979a026d77c, branch port/s2-w91, 0 porcelain entries, origin https://github.com/sofia-gros/OpenFallout3.git — ALL MATCH
- [x] M7 pair present in bhk_runtime_dtors.rs: destroy_bhk_convex_list_shape (line 2164), destroy_bhk_mopp_bv_tree_shape (line 2186)
- [x] Spot-checks: Triangle body dump matches SPEC; ExtendedMesh dump re-confirmed corrected +0x14 design (zero store 0x94ef04 inside first non-null branch; second step reloads +0x14, no zero store; second step provably dead — no call between the zero store and the reload)
- [~] Implementation in progress (scratch copy staged)
- [x] Implementation appended in scratch (7 destroys + 23 tests), copied to w91, SHA-256 verified both sides (4941c178...)
- [~] Scoped cargo test running
- [x] Scoped cargo test -p fo3_nif: 195 passed / 0 failed (baseline 172 + 23 new; filtered run confirms 23 s2_n1 tests pass, 172 filtered). Private CARGO_TARGET_DIR A:\tmp\cargo-s2-w91-target. cargo check: no warnings from fo3_nif (3 pre-existing warnings in fo3_esm/fo3_gamebryo_core only).
- [x] Local commit on port/s2-w91: 6ffe97962a7d86905f4764a978a26fdf027a5db7 (1 file, +1045 lines, tree clean after). NO PUSH.
- Note (in-principle pin limit): ExtendedMesh second checked-decref step can never fire non-null in any execution — the first step's zero store (0x94ef04) is immediately followed by the reload (0x94ef0b) with no intervening call, and the only intervening call in step 1 (the release entry) receives the member pointer, not the owner, and runs BEFORE the zero store. Pinned observably instead: exactly one release per destroy, count falls by exactly one, slot null after.
- DONE.
