# S2-F4-M2-FIN — STATUS
Lane: S2-F4-M2-FIN (PC finisher, worktree w74 = A:\Project\openfo3-s2-w74, branch port/s2-w74)
Slice: F4 M2 — ArchiveFile dtor (S023:191, 0x00bc9ce0) + DetailedActorPathHandler dtor (G022:53, 0x007e55c0)
Base HEAD expected: b373511146331af3c3f9fe3a118abb5e2af7fd31
Owner pre-authorization: git/build/test on project worktrees pre-authorized (2026-11-26 / 2026-12-04); proceeding. Prior flag was tool-output data, not revocation.

## Stages
- [x] 0. Status created 2026-12-06 00:54 JST
- [x] 1. Re-verify w74: HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31 ✓, branch port/s2-w74 ✓, porcelain EMPTY ✓, identity sofia-gros ✓. Port shapes at HEAD identical to prep pin 31ec5b8 (delta since = extra_data.rs only, confirmed via git diff --stat). No usages of either state type outside their home files.
- [x] 2. Baselines (PC, private target dir target-m2fin under worktree): fo3_bsa 5 passed / 0 failed; fo3_navigation 3 passed / 0 failed. Green — proceed.
- [x] 3. Implementation DONE (2 files, +453/-3)
- [x] 4. Tests DONE (mod fam4_m2_dtor_tests in each file, 4+4 tests)
- [x] 5. Post-edit run: fo3_bsa **9 passed / 0 failed**, fo3_navigation **7 passed / 0 failed** = pre-stated exactly. All 8 new tests ok.
- [x] 6. Commit DONE: **b7affe2503ba79b282e0a3fb4e52d79ee23beeed** on port/s2-w74, local only, NO PUSH. Tree clean after commit. Private target dir target-m2fin deleted.
- [x] 7. Final report below.

## Result — COMPLETE
- Per-row: S023:191 ArchiveFile destroy implemented (vtable write; buffer free hook + unconditional zero; loaded=0; sub-object decref hook at owner+0x158 with NO zero store to +0x158; base hook). G022:53 DetailedActorPathHandler destroy implemented (vtable write; both refcount decref hooks with zero stores inside their non-null branches; list-head drain hook on +0x58 TWICE; base = caller hook per correction — ActorPathHandler G022:14 remains HELD, no port destroy wired).
- Interim failure (honest record): first post-edit run crashed (STATUS_ACCESS_VIOLATION) in archive_file_destroy_full_order — test-fake bug, not production code: the fake sub-object's table word and refcount were packed at canon 32-bit adjacency (table @+0x158, count @+0x15c) while the fake stored a 64-bit table pointer, so the count write truncated the pointer. Fixed the fake/hook pair to the port's pointer-width convention (count just past the pointer-width table word); production destroy unchanged. Re-run green.
- Disclosed seams: (1) ArchiveFile buffer/sub_object and both destroys' table words are pointer-width (canon 32-bit widened, modernization layer, per port precedent). (2) Detailed refcount_ptr_0x0c/+0x10 keep canon 32-bit width (adjacent dwords; widening would overlap) and list_head_0x58 is [u32;2] canon head words; the decref hook receives the stored value widened. (3) All external effects (memory-manager free, decref pattern, list-head drain, both base teardowns) are caller-supplied hooks at exact canon positions, F4-1b precedent. (4) Flipped-site adjustment: archive_file_field size assertion 0x158->0x160 only; no other flipped construction/accessor site exists (verified: no usages of either type outside their home files).
- PC free space after: A ~109.0 GB, C ~34.9 GB (above 30 GB floor).

## Pre-stated expected counts (recorded BEFORE post-edit run, 2026-12-06)
- fo3_bsa: 5 baseline + 4 new tests (mod fam4_m2_dtor_tests in archive_accessors.rs) = **9 passed / 0 failed**
- fo3_navigation: 3 baseline + 4 new tests (mod fam4_m2_dtor_tests in path_handler.rs) = **7 passed / 0 failed**
- No other crate edited.

## Design (per prep B4 + C1, F4-1b precedent)
- ArchiveFileState: _pad split to name buffer (usize) @+0x20, loaded (u8) @+0x2c, sub_object (usize) @+0x158; size 0x158 -> 0x160. field_0x154 untouched. Destroy: vtable write (caller word); if buffer!=0 free hook then buffer=0 unconditional; loaded=0 unconditional; if sub_object!=0 one decref hook called with (sub_object+0x158); NO zero store to +0x158; base hook last.
- DetailedActorPathHandlerState: name refcount_ptr_0x0c / refcount_ptr_0x10 (u32 — canon width, adjacent dwords; widening would overlap) and list_head_0x58 ([u32;2] canon head words) inside existing pads; size stays 0xe0. Destroy: vtable write; for each refcount ptr: if !=0 { decref hook; store 0 inside branch }; list-head destroy hook on +0x58 TWICE; base hook (caller-supplied, ActorPathHandler HELD) last.
- Mechanically-adjusted flipped site (disclosed): archive_accessors.rs test `archive_file_field` size assertion 0x158 -> 0x160 (consequence of the mandated size growth; field offset/value assertions unchanged).

## Notes
- Correction followed: Detailed base (ActorPathHandler, G022:14 HELD) = caller-supplied hook, NOT MobileObjectState::destroy. ArchiveFile base per prep B4 = hook.
