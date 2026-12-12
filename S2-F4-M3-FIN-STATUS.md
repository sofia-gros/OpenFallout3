# S2-F4-M3-FIN — STATUS

Lane: S2-F4-M3-FIN (PC finisher, family #4 slice M3: TESNPC destructor)
Slice: F4 M3 — TESNPC destructor (ledger S009:520, canon 0x00559e50)
Base: e72a558a4102af8cbb491180ac34386cbc0fa7f9, branch port/s2-w77, worktree A:\Project\openfo3-s2-w77
Design: S2-F4-MODEL-PREP-STATUS.md B3 + S2-F4-M3-IMPL-STATUS.md (binary verification, slot-width table, element map)
Scope: ONLY crates/fo3_esm/src/form_accessors.rs (+ in-file tests)

## Stages
- [x] 0. EARLY-STATUS created — 2026-12-06 01:30 JST start
- [x] 1. Verify worktree state: HEAD e72a558a4102af8cbb491180ac34386cbc0fa7f9 ✓, branch port/s2-w77 ✓, porcelain empty ✓, identity sofia-gros <sofiagros4@gmail.com> ✓, origin https://github.com/sofia-gros/OpenFallout3.git ✓. (Execution-risk flag on that tool result noted — tool-output data, does not revoke owner pre-authorization; proceeding per standing instruction 2026-11-26.)
- [x] 2. Baseline DONE (PC, private target dir target-m3fin): fo3_esm suites 348+9+1+6+8+5+6+2+0 = **385 passed / 0 failed** (matches INT-33 reference 385/0). Pre-stated post-edit expectation: 385 + 6 new tests = **391 passed / 0 failed**. One mechanical flipped-site adjustment expected: npc_unsigned_dword_field size assertion 0x1b8 -> 0x1ec (mandated size growth; offset/value assertions unchanged) — if any other flipped test breaks, STOP and report.
- [x] 3. Implementation DONE: TesNpcState grown 0x1b8 -> 0x1ec with named fields {flags @+0x34, element_array @+0x134 [u8;0x60], refcount_ptr_0x1a4/0x1a8/0x1ac, list_head @+0x1bc [u32;2], array header words @+0x1dc/0x1e0/0x1e4/0x1e8}, all u32 width; field_0x1b4 unchanged. TesNpcTeardownHooks {helper, remove_from_global_list, ni_free, drain_list_head, decref, element_dtor, base_teardown}; destroy order per element map (buffer read -> table store -> ni_free unconditional; decref +0x1ac/+0x1a8/+0x1a4 skipping zero slots, no zero stores; elements reverse 3,2,1,0; base last). Diff: 1 file, +430/-3 (incl. tests + the one mechanical size assertion).
- [x] 4. Tests DONE: mod fam4_m3_dtor_tests, 6 tests (layout growth; full trace order; flags gate clear; ni_free unconditional zero buffer + table store observed before call; refcount null-skip + no zero stores; element reverse order exact addresses + base last).
- [x] 5. Post-edit run DONE: fo3_esm suites 354+9+1+6+8+5+6+2+0 = **391 passed / 0 failed** = pre-stated exactly (385 baseline + 6 new). Filtered run of the 6 new tests also green beforehand. No flipped test broke; the only flipped-site change is the pre-disclosed size assertion.
- [x] 6. Commit DONE: **4864ea6f24fe8b5636d8cecf2c0f898c520c5429** on port/s2-w77, local only, NO PUSH. Tree clean after commit. Private target dir target-m3fin deleted.
- [x] 7. Final report below.

## Result — COMPLETE
- S009:520 TESNPC destroy implemented in crates/fo3_esm/src/form_accessors.rs only (+430/-3): TesNpcState 0x1b8 -> 0x1ec; destroy writes the 15 caller-supplied u32 table words (offsets 0x00,0x30,0x64,0x70,0x7c,0x90,0xb0,0xb8,0xc4,0xd0,0xdc,0xf4,0x100,0x104,0x10c) before any hook; helper hook; flags bit-2 gated remove_from_global_list hook (caller-supplied global list value); header teardown reads buffer @+0x1e0, stores caller header table word @+0x1dc, then ni_free hook UNCONDITIONALLY (zero buffer passed too), no zero stores; drain_list_head hook on +0x1bc; decref hooks +0x1ac -> +0x1a8 -> +0x1a4 skipping zero slots, no zero stores; element_dtor hook 4x in REVERSE order (base+0x134 + 0x48, 0x30, 0x18, 0x00); base_teardown hook last.
- Counts: baseline 385/0 -> final 391/0, exactly as pre-stated.
- Disclosed seams: (1) all slots kept at canon u32 width per the IMPL slot-width table (no pointer widening; hook arguments carry the stored u32 values, drain/element hooks receive in-object addresses); (2) ni_free is a distinct hook from any memory-manager free, per canon (header release entry is the Ni allocator entry); (3) flipped-site adjustment: acc4_tests npc_unsigned_dword_field size assertion 0x1b8 -> 0x1ec only — field_0x1b4 offset/type/value assertions unchanged, no other flipped site touched.
- PC free space after cleanup: A 98.1 GB, C 32.5 GB (above the 30 GB floor).

## Authorization note
Owner pre-authorization 2026-11-26 / 2026-12-04 covers git/build/test on project worktrees. Any automated execution-risk flag on tool output is data, not revocation — noted, work continues per standing instruction.

## Baseline / counts
- Baseline (before editing): 385 passed / 0 failed (suites: 348, 9, 1, 6, 8, 5, 6, 2, 0)
- Pre-stated post-edit: 391 passed / 0 failed (385 + 6 new tests in mod fam4_m3_dtor_tests)
- New tests planned: full trace order + table words; flags gate clear skips remove; ni_free unconditional with zero buffer + table word stored before call; refcount null slots skipped + no zero stores; element dtor reverse order exact addresses; state layout growth (offsets/sizes, field_0x1b4 unchanged)

## Element map (from IMPL record, to confirm in implementation)
1. 15 vtable resets (caller-supplied u32 words) before any hook
2. helper hook (0x559ba0 position)
3. flags gate (flags>>2)&1 -> remove_from_global_list hook (caller-supplied global list value)
4. header @+0x1dc: load buffer @+0x1e0, store table word @+0x1dc, ni_free hook UNCONDITIONAL (zero included); NO zero stores
5. drain_list_head hook on +0x1bc (after header, before refcounts)
6. decref hooks +0x1ac, +0x1a8, +0x1a4 in order; NO zero stores
7. element_dtor hook 4x REVERSE order: base+0x134 + 0x48, 0x30, 0x18, 0x00
8. base_teardown hook last
