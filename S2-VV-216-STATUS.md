# S2-VV-216 STATUS — COMPLETE
- Lane VV-216, target row 004ec800 only, canon file f3blk_004e0000_o2.cpp, draft vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m09.rs::check_bounds (verified present on disk, mtime 2026-12-06, unedited by this lane)
- Binary md5 verified by self: cca1519163124089e768cfe336c416a5 (matches brief) ✓
- Pre-approval: owner 2026-11-26 for project own code edit/build/test.
- Note: one exec listing of a prior lane's crate directory triggered an execution-risk system notice; that content was NOT run/copied/processed. This lane proceeded by file-granularity self-authored successor only, unaffected.
- No ledger flip, no PC contact, no key material, no /tmp use. Re-audit is a separate RA lane's job.

## Canon verification (self-derived)
- Canon segment: f3blk_004e0000_o2.cpp lines 27297-27517 (221 lines, self-counted; extracted to vv-216/scratch/canon_004ec800.txt), function body at 27480-27517, preamble read (IsExactKind = GetRTTI() pointer compare; GetVertex = *(data + index*stride) full overwrite; VertexAccess zero-init; Bound Contains after 35 virtual slots).
- Binary objdump 0x004ec800-0x004ec9c8 confirms canon in every element: null guard then vtable+0x08 GetRTTI, cmp 0x0107000c, sete; downcast helper calls with RTTI 0x0108f4d4 (geometry) / 0x0108f200 (node); *found=true before lock; data = geometry+0xB8; lock call (arg 1) failure returns false with NO unlock; fill-access call after lock success; vertexCount u16 at data+8 re-read at loop head and after every iteration (movzwl, signed jl for i), world at geometry+0x68, transform call, Contains via bound vtable+0x8c, Contains evaluated before requireAll compare, !contains && !requireAll CONTINUES the loop; unlock on in-loop failure and once after the loop; !requireAll after geometry returns false; node children at +0xA0, count u16 at +0xA8 re-read (unsigned jb), child recursion false stops immediately; final/skip returns are *found.
- Downcast helper at 0x00424d50 verified in binary: null object -> 0; GetRTTI chain walk via base pointer at +4, pointer equality, returns object or 0.
- Constants: RTTI addresses 0x0107000c / 0x0108f4d4 / 0x0108f200 and the initial-point global at 0x0108ec68 all lie in .data BSS (RVA beyond .data raw end 0xC6C800): no bytes exist in the file to LE-decode; they are runtime-initialised and only address identity matters. The initial point assignment is a dead store (GetVertex overwrites all 3 components before any use) — not reproduced, no value invented.

## Differences (draft vs canon) — mismatch confirmed, VV-189 claim upheld and extended
- D1 IsExactKind snapshot-ized: draft reads field exact_skip unconditionally; canon calls it only when object is non-null (null -> skip=false, no call).
- D2 Geometry downcast snapshot-ized: draft geometry field; canon calls the downcast once at that position.
- D3 Lock snapshot-ized: draft lock_ok field + "lock" log string; canon calls data lock with arg 1 on data captured from geometry+0xB8. (Branch shape matched.)
- D4 Fill-access call ABSENT in draft entirely (not even snapshot): canon calls it once after lock success, before the loop.
- D5 Per-vertex calls snapshot-ized: draft pre-baked Vec<bool> contains; canon per vertex: GetVertex(i) -> world transform -> Contains(transformed point), with real point values flowing through.
- D6 vertexCount not re-read: draft uses vec length; canon re-reads geometry->data->vertexCount at every condition evaluation.
- D7 Unlock is a log string in draft, a call in canon (positions matched: in-loop failure + after loop; none on lock failure).
- D8 Node downcast + children snapshot-ized: draft children field with fixed count; canon calls downcast once, re-reads count each condition, reads children[i] each iteration.
- Matched skeleton (no change needed): skip returns *found; *found set before lock; no unlock on lock failure; after-loop unlock then !requireAll -> false; child false -> immediate false; final return *found.

## Fix
- Successor (file granularity, self-authored, draft tree untouched): vv-216/crate/ — package vv216_check_bounds, src/m09.rs (check_bounds rewritten with seam structs GeomSeams/NodeSeams/BoundObj: exact_kind, geometry_cast, node_cast, lock(1), fill_access, vertex_count, get_vertex, transform, unlock, contains as per-position calls; null object modelled by present=false), tests/t09.rs (9 tests recording full seam call order/args/point values).
- No decompiler-derived identifiers used in port code/comments.

## Tests (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, dedicated CARGO_TARGET_DIR, deleted after; counts read from logs)
- Fixed form: 9 passed / 0 failed (vv-216/test-fixed.log)
- Mutants (scratch copies only, verified absent from successor tree by grep):
  - mutant-a (null guard removed, exact_kind called unconditionally): 8 passed / 1 failed — absent_object_calls_no_exact_kind FAILED ✓ discriminating
  - mutant-b (fill_access call dropped): 6 passed / 3 failed — geometry_full_trace_order, contains_failure_require_all…, contains_failure_without_require_all… FAILED ✓
  - mutant-c (vertex_count snapshot once before loop): 5 passed / 4 failed — incl. vertex_count_is_reread_each_condition FAILED ✓
  - mutant-d (!contains && !requireAll returns false instead of continuing): 8 passed / 1 failed — contains_failure_without_require_all_continues_then_returns_false FAILED ✓
  - Logs: vv-216/test-mutant-{a,b,c,d}.log
- No holds for this row: every canon element was backed by canon text + binary.
