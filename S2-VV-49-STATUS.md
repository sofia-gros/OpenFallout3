# S2-VV-49 STATUS — fix lane for row 00e1de00 (build_caps), canon src/havok/hkgpmesh.cpp (G145)

Lane: VV-49 (fix only; no ledger flip — separate re-audit judges)
Base: commit be9aa30 in clone ~/workspace/openfallout3/vv-49/clone (local clone of vm-drafts/vv-40, origin re-pointed at GitHub, git identity set).
Owner pre-authorization on record (2026-11-26 standing; reaffirmed 2026-12-07 14:57 + 18:35). No execution-risk flag hit yet.
Governing analysis: S2-RA-57-STATUS.md — row 00e1de00 MISMATCH on exactly two elements; the file's other 57 rows are settled and untouched.

## The two fixes to apply (in b082_mesh_build.rs)
1. Entry call order: canon computes the ready query FIRST, then the prepare call. Port currently calls prepare first, then ready. Swap.
2. Solver-face link write-back encoding: canon writes the new record's packed edge (pointer+index, same encoding as all links) into the boundary face's slot; the final status-7 check decodes that slot and compares against the NEWLY CREATED record's vertex. Port writes record_id*64+mn into the input face's slot but decodes in the (face+1)*16+side space — record 0's write-back (<16) reads as "no link", record ≥1 decodes to an unrelated input face. Fix encoding + check to follow write-backs to the created records.

## Progress
- [x] Read RA-57 + VV-40F status files
- [x] Clone created at be9aa30
- [x] Read b082_mesh_build.rs + tests; canon body extract re-read (vv-40f scratch): entry ready-then-prepare confirmed; write-back = created record packed edge (pointer+index) into boundary face slot; final check decodes slot and compares against the created record's vertex
- [x] Fix 1 applied: `let ready = ops.ready();` now precedes `let mut status = ops.prepare(normal, 1);`
- [x] Fix 2 applied: unified link space — input faces keep (face+1)*16+side; created record r encodes as (face_count + r + 1)*16 + side (`build_created_link_encode`). Write-backs into input faces AND into previously created records (the symmetric-pair case, previously indexed `faces[record_id]` wrongly) use that encoding; the created record's own link slot holds the target's encoding in the same space. Final status-7 check moved to new sibling module `b082_mesh_build_check::link_integrity_failed`, which iterates input faces + created records as sources and decodes every link in the unified space, comparing against the target record's vertex (canon's (0x12 >> …) & 3 index arithmetic preserved verbatim).
- [x] File-size rule: build file reached 427 lines after the fix, so the link encoding + integrity check were split into `crates/fo3_physics/src/b082_mesh_build_check.rs` (58 lines, registered in lib.rs; encode functions re-exported from b082_mesh_build to keep the API). b082_mesh_build.rs is now 383 lines.
- [x] Tests: FakeOps now logs ready/prepare calls; `no_faces_gives_status_3` assertion updated to ["ready","prepare","finish"]; new `entry_call_order_is_ready_then_prepare`; new CapSolver/CapOps harness (position-derived vertex/edge keys, length-4 boundary rings) with three write-back tests: `status_7_follows_record_zero_writeback` (record 0: slot value 48 decodes to created record 0, vertices [11,12,10], status 7), `status_7_follows_later_record_writeback` (record 1: slot value 64, vertices [11,12,10], status 7), `writeback_followed_but_vertex_differs_gives_status_0` (write-back followed to record 0, vertices differ, status 0).
- [x] Scoped tests (real results): flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/vv-49/target → `cargo test -p fo3_physics --lib b082` → **52 passed; 0 failed** (40 filtered out; baseline at be9aa30 was 48 passed, +4 new tests, all green).
- [x] Private target dir deleted after testing.
- [x] Committed locally (no push): **f7a1830** on top of be9aa30, working tree clean. Files: b082_mesh_build.rs, b082_mesh_build_check.rs (new), b082_mesh_build_tests.rs, lib.rs (module registration only).

## Remaining divergence
None known for row 00e1de00: both RA-57 elements fixed; everything else in the row untouched. The symmetric-pair case (a later solver face matching an earlier created record's edge-record entry) now writes back into the created record's link slot in the same unified encoding — previously that path indexed `faces[record_id]`, i.e. an unrelated input face (or out of range). This follows canon (the write-back target is the record the edge record points at). Ledger not flipped by this lane; single-row re-audit to judge.
