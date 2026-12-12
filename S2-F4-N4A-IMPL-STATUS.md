# S2-F4-N4A-IMPL — Status (finisher-ready) — COMPLETE

Lane: S2-F4-N4A-IMPL — slice N4-A (NiTMap 6 bodies) + §0 NiSequence seam extension
Base: commit b16892b (PC worktree A:\Project\openfo3-s2-w93, branch port/s2-w93)
Worktree: A:\Project\openfo3-s2-w99, branch port/s2-w99 (LOCAL clone of w93, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set)
**Commit: 2a90c7c** — "Port N4-A NiTMap destructors (6 rows) and extend NiSequence map-step seam with loop index" (local only, NO push)
SPEC: ~/workspace/openfallout3/step2-scratch-f4-n4-prep/SPEC.md §0 + §2
Scratch: ~/workspace/openfallout3/step2-scratch-f4-n4a-impl/ (incl. own disasm: nisequence_disasm.txt, callee_8c16c0_disasm.txt)

## Verified state
- [x] Ledger rows verified (6 rows, field5 == 関数がない未実装, anchored VA+\t match, lines = SPEC)
- [x] Binary re-derivation done (own objdump, MD5 cca1519163124089e768cfe336c416a5 verified)
- [x] Worktree created (local clone w93 -> w99, branch port/s2-w99)
- [x] ni_map_dtors.rs implemented (6 bodies) + registered in lib.rs (`pub mod ni_map_dtors;`)
- [x] Seam extension in ni_runtime_dtors.rs implemented
- [x] Tests added, test-pin gate checked
- [x] Scoped test on PC: cargo test -p fo3_gamebryo_core — baseline 555 → **580 passed, 0 failed**
- [x] Committed locally on port/s2-w99 (2a90c7c, working tree clean)

## Rows implemented (ledger, line, VA) → port fn
- (ledger-G345.tsv, 38, 0082a780) A-1 → destroy_ni_tstring_template_map_u16
- (ledger-G345.tsv, 351, 00402420) A-2 → destroy_ni_tmap_setting
- (ledger-G348.tsv, 190, 00447be0) A-3 → destroy_ni_tmap_tes_file
- (ledger-S024.tsv, 240, 00beb5a0) A-4 → destroy_ni_tstring_template_map_i32
- (ledger-S024.tsv, 415, 00bfcd20) A-5 → destroy_ni_tstring_template_map_xml_storage
- (ledger-S024.tsv, 416, 00bfce40) A-6 → destroy_ni_tstring_template_map_tile_build_storage

## Binary re-derivation results
- All 6 bodies match SPEC §2 exactly (own objdump spot-verified against prep disasm; A-1/A-2/A-4/A-5/A-6 dumps read in full).
- F-N4-1 CONFIRMED first-hand: A-2 (00402420) and A-3 (00447be0) each call hook 0x6bd950 TWICE (own table 0xdb397c/0xdbacc0, then base table 0xdb395c/0xdbab5c), then NiFree([+0x08]). Ledger traces claiming one RemoveAll call are wrong; binary governs. No other SPEC correction found.
- Seam (NiSequence body 008c1890, own disasm): loop counter edi starts 0 (xor at 8c18a4), `push edi` at 8c18b5 passes it as the 2nd stack argument to callee 0x8c16c0 (1st stack arg = &local; this = map at this+0x1c), incremented at 8c194e, loop bound = word [esi+0x26] re-read each pass. Callee 0x8c16c0 reads the index from [esp+0x8], compares it against word [map+0x0a], and returns with ret 0x8. => On iteration k the callee receives index exactly k (0-based deterministic loop counter).

## Seam-change safety argument (why flipped N3-C rows are unaffected)
- The ONLY production-code change to existing N3-C code is: `SequenceMapStepFn` gains a third parameter `index: u32`, and the single call site in `destroy_ni_sequence` passes the already-existing local loop counter `index`. No statement was added, removed, reordered or re-valued in the NiSequence body: the counter already started at 0, incremented by 1 per pass, and bounded by the re-read node count — the extension only *observes* it at the hook boundary.
- Every other effect of the body (vtable stores, checked releases, remove-at step, frees, map teardown, base tail call) is byte-for-byte the same code path as at b16892b.
- The index value is a pure function of the pass number, so no new state, ordering or failure mode enters NiSequence's own observable trace; the previously omitted argument only becomes visible to the hook's callee side (which is where the real NiTMap iterator step consumes it).
- Evidence: all 8 pre-existing NiSequence tests pass with unchanged behaviour assertions (their expected event strings only gained the `:idx=N` suffix in the recording hook); filtered run `sequence_` = 9 passed (8 old + 1 new index test).

## Tests
- Baseline at b16892b (measured this lane on w99 before changes): 555 passed, 0 failed.
- After: **580 passed, 0 failed** (cargo test -p fo3_gamebryo_core, private CARGO_TARGET_DIR A:\Project\openfo3-s2-w99-target).
- New: +24 in ni_map_dtors (4 per body: full-order event trace incl. table word observed at each base call, gate-off path, zero-size path, null-bucket unconditional free / no-inline-walk pin for plain maps, single-tail-call + no bucket-array-free pin for A-4/5/6) and +1 seam test `sequence_map_step_receives_loop_index_across_iterations` (pins indices 0,1,2 delivered in order over 3 passes).
- TEST-PIN GATE: every conditional store/call is pinned in a non-no-op observable state: copy-flag gate both ways (keys freed vs not), hash-size 0 vs >0, null vs live chains, null bucket array (free still called with 0), base-call counts (2 for A-1/2/3, exactly 1 for A-4/5/6), table word in place at each base call, bucket-array free present (A-1/2/3) vs absent (A-4/5/6), loop index values across iterations.
- In-principle-unpinnable: none for the 6 bodies. One modelling note: the walk's per-node load order (next saved before key read) has no observable effect beyond the freed key order, which IS pinned; node memory itself is caller-owned and intentionally never freed by these bodies (pinned by asserting node contents survive).

## Remaining-work checklist
- [x] All work items complete. Ledger flipping / RA / CK are later lanes (coordinator).

## Notes
- Execution-risk rule: if project build/test/git output is flagged, note here and CONTINUE.
- 2026-12-06: git clone output (project's own git output) was flagged by an execution-risk check. Per the governing authorization in the brief (owner standing rule 2026-11-26), noted here and work CONTINUED.
- Incident (recovered): first lib.rs edit via PowerShell Get/Set-Content corrupted the file's UTF-8 Japanese comments; fixed by restoring from the w93 original via scp and editing locally (UTF-8) before scp back. SHA-256 of all three transferred files verified equal on both sides before the passing test run.
