# S2-F4-N4E-IMPL Status

## Verified state
- SPEC §6 (N4-E) + §0/shared notes read. Placement: new crates/fo3_gamebryo_core/src/lock_free_dtors.rs, base w93 b16892b.
- Ledger rows confirmed field 5 == 関数がない未実装 (anchored grep):
  - (ledger-S013.tsv, 181) 00608ff0 LockFreeMap<PathingRequest*,PathingTaskData*>
  - (ledger-S021.tsv, 48) 00aa2d10 LockFreePriorityQueue<NiPointer<IOTask>>
  - (ledger-S021.tsv, 86) 00aa4f70 LockFreeQueue<NiPointer<IOTask>>
- Own disassembly done (VM objdump, exe MD5 cca1519163124089e768cfe336c416a5 matches SPEC). All 3 bodies match SPEC §6 element-for-element:
  - E-1 00608ff0: store own 0xe0282c; CALL clear hook (this,1); mem-free mgr [+0x0c]; mem-free mgr [+0x04] (loaded via stack slot); store base 0xdb7758; no base call, no member writes.
  - E-2 00aa2d10: store own 0xe89630; loop i in 0..[+0x08] unsigned, elem=[+0x04][i], if elem!=0 call elem->vtable[+0x00](elem,1); mem-free mgr [+0x04] unconditional; no base store/call.
  - E-3 00aa4f70: store own 0xe89618; CALL clear hook (this,1); mem-free mgr [+0x10]; store base 0xdb7758; no base call.
- Worktree created: PC A:\Project\openfo3-s2-w103, local clone from w93, branch port/s2-w103, HEAD b16892b, origin https://github.com/sofia-gros/openfallout3.git, git identity sofia-gros <sofiagros4@gmail.com> verified.
- Sibling pattern studied: ni_runtime_dtors.rs / bs_simple_array_dtors.rs in base tree (bs_scrap_array_dtors.rs / bhk_runtime_dtors.rs do not exist in the w93 base tree — those slices are not in this base; ni_runtime_dtors.rs is the governing pattern).

## COMMIT (local only, NO push)
- Commit: **9f9aa0a** "Port N4-E LockFree destructors (3 rows)" on branch port/s2-w103, parent b16892b. 2 files changed, 701 insertions: new crates/fo3_gamebryo_core/src/lock_free_dtors.rs + one-line `pub mod lock_free_dtors;` in lib.rs. Worktree clean except untracked target-w103/ (private build dir).
- Rows implemented (3):
  - (ledger-S013.tsv, 181) 00608ff0 → `destroy_lock_free_map_pathing`
  - (ledger-S021.tsv, 48) 00aa2d10 → `destroy_lock_free_priority_queue_io_task`
  - (ledger-S021.tsv, 86) 00aa4f70 → `destroy_lock_free_queue_io_task`
- HELD row NOT implemented, as instructed: (ledger-S002.tsv, 362) 004307f0 LockFreeStringMapIterator.
- Tests: cargo test -p fo3_gamebryo_core on PC (windowless, CARGO_TARGET_DIR=target-w103), exit 0, **567 passed / 0 failed** = base 555/0 + exactly the estimated +12, no deviation. All 12 new tests are in lock_free_dtors::lock_free_dtor_tests and pass; no warnings originate from the new file (warnings in the log are pre-existing in other crates/files).
- TEST-PIN coverage: every conditional in the 3 bodies is the single null gate on E-2's per-element scalar-delete, pinned both ways (non-null elements deleted in index order with flag 1; null elements skipped; all-null and zero-count cases delete none). All other effects are unconditional in the binary and are pinned as unconditional: clear hooks (object identity, flag exactly 1, own table word already restored at call time — recorded from inside the hook), every memory-manager release (including with null arguments), the element-array release, and both vtable stores (own word observed at clear time, base word asserted as final state). No conditional store exists in any of the 3 bodies (no member slot is ever written), pinned by post-destroy member-value assertions. Nothing was impossible to pin; no exceptions to record.

## Remaining work
- [x] Read SPEC N4-E + §0/shared notes
- [x] Confirm 3 ledger rows field5 == 関数がない未実装 (anchored grep by VA)
- [x] Disassemble Fallout3.exe v1.7.0.3 for the 3 bodies, verify trace vs SPEC/ledger
- [x] Create PC worktree w103 as local clone from w93, re-point origin, set git identity, verify base b16892b
- [x] Implement 3 bodies following sibling dtor-slice pattern, descriptive names only
- [x] Tests pinning every conditional store/call — 567/0 measured
- [x] Local commit 9f9aa0a, NO push. Ledger rows NOT flipped, STEP2-STATUS.md NOT edited (per brief; RA + CK lanes follow from the coordinator).

## SPEC corrections / notes
- TRACE DEFECT (flag F-N4-7, confirmed by own disassembly): the ledger trace for 00608ff0 (ledger-S013.tsv, 181) simplifies the free order/detail ("buckets" first). Binary order is: clear hook first, then mem-free of [+0x0c], then mem-free of [+0x04]. Implemented per the binary.
- E-3 ledger trace's base annotation mentions a different table word (0x10a24b8, belonging to the base class's own annotation); the body at 00aa4f70 itself stores 0xdb7758, as SPEC §6 states. Implemented per the binary.
- No other SPEC corrections: SPEC §6 agreed with my own disassembly on every element (table words, offsets, arg 1 on both clear hooks, scalar-delete slot +0x00 / arg 1 in E-2).
