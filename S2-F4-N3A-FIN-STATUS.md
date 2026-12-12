# S2-F4-N3A-FIN STATUS
Lane: S2-F4-N3A-FIN (finisher for S2-F4-N3A-IMPL)
Started: 2026-12-06 04:54 JST
Base: 83c95e9ee2dae5d97f978eba6fa0032d4151d62b, branch port/s2-w94, worktree A:\Project\openfo3-s2-w94
Scope: UNION 9 rows — SPEC N3-A A-1..A-8 + bhkCharacterPointCollector (G028:36, B-1)
G027:70 00944de0, G027:72 009454b0, G027:224 0094f0b0, G027:305 00954940, G027:306 00954a30,
G028:36 0096a860, G028:120 0097a090, G258:16 009878e0, G273:4 00a50c50

## Stages
- [x] w94 verify — HEAD 83c95e9ee2dae5d97f978eba6fa0032d4151d62b, branch port/s2-w94, clean tree, identity sofia-gros <sofiagros4@gmail.com>, origin github.com/sofia-gros/OpenFallout3; file contains M7 pair + N2 hkp data rows (release_havok_constraint_member, HKP_CONSTRAINT_DATA_BASE_TABLE_WORD=0xdcc494 present)
- [x] Implementation in bhk_runtime_dtors.rs — appended section (+2318 lines): shared free_havok_array_buffer helper (tag 0x17, mask 0x3fffffff, sign gate) + all 9 destroys + 36 tests. All 9 bodies re-verified by this lane against prep dumps. A-4 calls real destroy_hk_process_context on +0x08; A-7 calls real destroy_hkp_constraint_instance on +0x44 after zero stores; A-8 tail-calls real destroy_hkp_constraint_instance on same object.
- [x] Scoped tests cargo test -p fo3_nif — 217 passed / 0 failed (baseline 180 verified by test count: 217 − 37 new; private CARGO_TARGET_DIR A:\Project\openfo3-s2-w94\target-n3afin, removed after the run)
- [x] Local commit 36905dfb1f9c90d0d4381869347e4d5f590c6bce on port/s2-w94 (no push)

## Notes
- Test count is +37, not the estimated +36: the constraint-instance section carries 7 tests (an extra table-store-position pin via an owner-table recording release).
- Unpinnable-in-principle items: (1) the point collector's second frees of each array are dead after the resets by construction (reset always sets the sign bit), so no observable state can make them fire — pinned instead via the resets' exact final field values plus exactly-three heap-free events; (2) the chain instance's member release has no outer null gate in the binary (a null member would fault in the original), so the no-gate property itself is not testable without reproducing a fault — the release attempt on a live gated member is pinned.
- Debug-build alignment lesson applied mid-lane: raw pointer words at canon offsets +4/+0x14 are read via read_unaligned; the contact manager's embedded instance is addressed by field address (not raw canon offset) and its region padded to pointer alignment.
