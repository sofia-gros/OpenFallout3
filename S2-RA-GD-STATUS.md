# S2-RA-GD — Independent re-audit of GEN-THUNK G-D (44 rows, commit 9edef18) — COMPLETE

Checker lane: independent RA. I did NOT use the impl lane's extraction; all binary evidence below is from my own scripts in ~/workspace/openfallout3/step2-scratch-ra-gd/ (ra_extract.py → ra-out.txt, ra_analyze.py → ra-analyze.txt).
Binary: playercam-work/Fallout3.exe, MD5 verified by me = cca1519163124089e768cfe336c416a5 (matches required v1.7.0.3).
Port: commit 9edef1860596b4f35222335945bb5eca5ea70cee on port/s2-w112 (PC HEAD confirmed via ssh), base 6a0fa42.

## Verdict summary: 43 PASS / 1 FAIL (line 261, minor, single state element — cleanup trace itself 100% matches)

## Provenance
- `git diff --name-only 6a0fa42 9edef18` on PC = exactly 2 files: crates/fo3_ui/src/exit_cleanup_thunks.rs (new blob d8ecef1e7922e620f4f38896a1c25ae3a876f565) + crates/fo3_ui/src/lib.rs (91d20ce→c84db64).
- lib.rs diff = exactly 1 added line: `pub mod exit_cleanup_thunks;`.
- Committed exit_cleanup_thunks.rs fetched via `git show` (blob hash re-verified d8ecef1e…); byte-identical to the impl lane's local copy after CRLF→LF normalization (PC working copy was CRLF). All code comparison below is against the committed blob.
- Decompiler-identifier grep over the committed file: `FUN_[0-9a-f]+|DAT_[0-9a-f]+` = 0 hits. No decompiler identifiers in code/comments.

## Claims arbitration (all from my own disassembly)
1. **Uniform row shape — CONFIRMED 44/44.** My analyzer checked every row body programmatically: `push <row's thunk>; call 0x00c00d1f; pop ecx; ret`, 0 mismatches (ra-analyze.txt).
2. **GD-C1 zeroing order — CONFIRMED.** All 4 thunks (0xd876e0/0xd8a100/0xd8a1f0/0xd8a230) identical: load [obj+0], test, je → zeroing block (free skipped only); free via call 0x86ba60 with ecx=0x1090a78; then store 0 at +0x00 (dword), +0x06 (word), +0x04 (word). Zeroing unconditional. Port run_string_free matches (buffer cleared first, then word +6, then word +4).
3. **GD-C2 conditional — CONFIRMED.** Thunk 0xd87930: load [0xf4bf7c], test, THEN store 0x00dbf320 at [0xf4bf78] (unconditional, after the test, before je), je skips the rest; non-null path: push buf, ecx=obj, call [0x00dbf328]; zero +0x04, +0x0c, +0x08 in that order. Port run_special_string_cleanup matches exactly, including words PRESERVED on the null path.
4. **Container-clear trace — CONFIRMED in full** from my disassembly of 0x00bd12d0: per element (chain order via +0x00 links): [elem+0x08]=0; call 0x409a80 (ecx=0x106e5a0 shared set, arg 0); [elem+0x04]=0; [elem+0x00]=old free-list head [0x106e588]; [0x106e588]=elem (push); sub [0x106e5a4],1 (count decrement); flush call via import [0xd9b06c] with (0x106e5a0, 0, [0x106e5a0]) ONLY when the decremented count == 0. Final stores [obj+0x08]=0, [obj+0x00]=0, [obj+0x04]=0 in that order, reached also on the empty path (initial je jumps to the epilogue containing them). Port run_container_clear matches element-for-element (Removed event = the 0x409a80 call, Recycled = push+decrement, SharedSetFlushed exactly on count==0).
5. **Initial values — CONFIRMED.** My analyzer extracted the GD-B pointer-global address from each thunk's first instruction independently: all 17 match the impl lane's list exactly (256→0x0106dfbc, 319→0x0106f8d8, 320→0x0106fcfc, 321→0x0106fd24, 362→0x0106ff08, 365→0x0106fe4c, 366→0x0106fe50, 367→0x0106fdc0, 368→0x0106ff0c, 373→0x0106ff94, 374→0x0106fec8, 375→0x0106fe2c, 376→0x0106ff98, 382→0x0107010c, 383→0x01070104, 601→0x010714d0, 615→0x01071564). GD-C1 objects likewise (244→0x0106dcf8, 665→0x01072344, 681→0x01072544, 682→0x0107255c). Initial VALUES: .data raw ends at RVA 0xC6C800; all 17 GD-B globals, all 4 GD-C1 objects and 20/21 GD-A objects lie above it (BSS = zero); the remaining GD-A object 0x0106c778 is in raw with 16 zero bytes. So every modelled static starts zero/null in canon, exactly as the port models them. (One exception outside claim 5: see line 261 below.)

## Dtor traces I verified directly (ra-out.txt)
- List teardown 0x006c8220: if [obj+4]==0 skip loop; per node: next=[node+4]; [node+4]=0; recursive call on node (its link already zeroed, so recursion only zeroes [node+0]); pool-free node (0x86ba60, ecx=0x1090a78); [obj+4]=next; repeat. Finally [obj+0]=0. Port teardown_list_object matches (per-node FieldCleared(+0) event → PoolFree, chain order, final field0=0; empty → field0=0 only).
- Composite 0x004051c0: member dtor call 0x4050a0 FIRST, then call 0x006c8220 on same object. Port matches.
- A4 0x005e4e20: member dtor call 0x5e3010 FIRST; then ptr=[obj+0], null→done; decrement via [0xd9b064] on ptr+4; non-zero→done; zero→call [vtable+4]. Port matches (incl. refcount 1/2/null test states).
- A5 0x00565db0: per element: next=[elem+0x28] read first; call elem dtor 0x562d30 (ecx=elem); pool-free elem; loop; finally [obj+0]=0 (also when empty). Port matches.
- GD-B thunks (all 17, individually): load global, test, je ret; push esi; decrement via [0xd9b064] on ptr+4; jne → pop esi, ret; zero → vtable load, edx=[vt+4], ecx=ptr, pop esi, jmp edx. Port release_refcounted matches; global slot is NOT cleared by canon and NOT cleared by port.
- GD-C3 thunk 0xd89f60 = single `ret`. Port Empty no-op matches.

## Blast-radius (shared helpers, per-site)
- pool_free (0x86ba60, ecx=0x1090a78): sites = list-teardown body (serves all 13 A2 objects + composite tail), A5 body, 4 GD-C1 thunks — every site disassembled by me; semantics identical (single release call, argument = object being freed, after that object's field-zeroing). Port: one helper used at all corresponding sites. PASS at every site class and every individual C1/A2 thunk.
- refcount-release (decrement [0xd9b064] + zero-test + [vt+4] dispatch): 18 sites = 17 GD-B thunks (individually verified identical shape) + A4 tail (same trace; uses `call eax` instead of tail `jmp edx`, observably equivalent). Port: single release_refcounted shared by GD-2 and A4. PASS at all 18 sites.
- list teardown 0x006c8220: 14 sites = 13 A2 thunks + composite 0x4051c0 tail call. Port: single teardown_list_object shared. PASS at all 14 sites.

## TEST-PIN gate
Every conditional store/call in the canon traces is exercised in an observable non-no-op test state in the committed tests (14 new tests, all read by me): list populated 3-node chain (order + zero-before-free) and zero-state census ×13; container populated with count reaching 0 (flush exactly once, at last element), count-not-reaching-0 (no flush), empty (final fields zeroed, no element events); composite member-before-list; A4 refcount 1 (dispatch) / 2 (no dispatch) / null (member only); A5 per-element dtor→free interleave; GD-2 null ×17 census, decrement-to-nonzero, decrement-to-zero; GD-C1 populated (free + word order +6 then +4) and buffer-null (zeroing still runs); GD-C2 buffer-present (vtable first, release, +4/+12/+8) and buffer-null (vtable only, words preserved); GD-C3 registration + observable no-op; GD-1/GD-2/all-44 registration censuses with exact LIFO run order. No in-principle-impossibility items were claimed by the impl lane and none are needed — I judge every conditional element testable and tested. No impossibility accepted.
**My own re-run**: fresh snapshot of 9edef18 via `git archive` (uncompressed tar) to A:\tmp\ra-gd-snap on PC, all mtimes reset, private CARGO_TARGET_DIR=A:\tmp\ra-gd-target, CARGO_BUILD_JOBS=2, windowless ssh: **fo3_ui 237 passed / 0 failed** (lib 234 + 1 + 2 + 0) — exactly the impl-reported count (baseline 223 + 14 new).

## Ledger state
audit/chunks/ledger-S025.tsv: all 44 rows (lines/VAs spot-verified against gd-table for every row) still read field 5 == 関数がない未実装. Nothing flipped. I edited no port code, no ledgers, no STEP2-STATUS.md.

## Per-row verdicts
| line | slice/shape | verdict | evidence / divergent element |
|---|---|---|---|
| 25 | GD-1 A1 composite | PASS | thunk→0x4051c0; member dtor before list teardown; obj 0x0106c778 zero-init |
| 258 | GD-1 A2 list | PASS | obj 0x0106e1e0 → 0x006c8220 |
| 259 | GD-1 A2 list | PASS | obj 0x0106e01c → 0x006c8220 |
| 260 | GD-1 A2 list | PASS | obj 0x0106e1c4 → 0x006c8220 |
| 369 | GD-1 A3 container | PASS | obj 0x0106ffc0 → 0x00bd12d0 |
| 370 | GD-1 A3 container | PASS | obj 0x0106fe64 → 0x00bd12d0 |
| 371 | GD-1 A3 container | PASS | obj 0x0106feb0 → 0x00bd12d0 |
| 372 | GD-1 A3 container | PASS | obj 0x0106ff10 → 0x00bd12d0 |
| 377 | GD-1 A3 container | PASS | obj 0x0106fe70 → 0x00bd12d0 |
| 379 | GD-1 A2 list | PASS | obj 0x0106fffc → 0x006c8220 |
| 388 | GD-1 A2 list | PASS | obj 0x01070338 → 0x006c8220 |
| 612 | GD-1 A2 list | PASS | obj 0x01071588 → 0x006c8220 |
| 613 | GD-1 A2 list | PASS | obj 0x01071590 → 0x006c8220 |
| 614 | GD-1 A4 member+virtual | PASS | obj 0x010715b0 → 0x005e4e20; member first, then refcount-release on [obj+0] |
| 632 | GD-1 A2 list | PASS | obj 0x01071bac → 0x006c8220 |
| 633 | GD-1 A2 list | PASS | obj 0x01071bbc → 0x006c8220 |
| 634 | GD-1 A2 list | PASS | obj 0x01071bc8 → 0x006c8220 |
| 635 | GD-1 A2 list | PASS | obj 0x01071bf0 → 0x006c8220 |
| 658 | GD-1 A2 list | PASS | obj 0x01072254 → 0x006c8220 |
| 690 | GD-1 A5 +0x28 list | PASS | obj 0x01072678 → 0x00565db0 |
| 698 | GD-1 A2 list | PASS | obj 0x010728f8 → 0x006c8220 |
| 256 | GD-2 B | PASS | global 0x0106dfbc, BSS zero start |
| 319 | GD-2 B | PASS | global 0x0106f8d8 |
| 320 | GD-2 B | PASS | global 0x0106fcfc |
| 321 | GD-2 B | PASS | global 0x0106fd24 |
| 362 | GD-2 B | PASS | global 0x0106ff08 |
| 365 | GD-2 B | PASS | global 0x0106fe4c |
| 366 | GD-2 B | PASS | global 0x0106fe50 |
| 367 | GD-2 B | PASS | global 0x0106fdc0 |
| 368 | GD-2 B | PASS | global 0x0106ff0c |
| 373 | GD-2 B | PASS | global 0x0106ff94 |
| 374 | GD-2 B | PASS | global 0x0106fec8 |
| 375 | GD-2 B | PASS | global 0x0106fe2c |
| 376 | GD-2 B | PASS | global 0x0106ff98 |
| 382 | GD-2 B | PASS | global 0x0107010c |
| 383 | GD-2 B | PASS | global 0x01070104 |
| 601 | GD-2 B | PASS | global 0x010714d0 |
| 615 | GD-2 B | PASS | global 0x01071564 |
| 244 | GD-3 C1 string | PASS | obj 0x0106dcf8, BSS zero start; order +0x00/+0x06/+0x04 |
| 665 | GD-3 C1 string | PASS | obj 0x01072344 |
| 681 | GD-3 C1 string | PASS | obj 0x01072544 |
| 682 | GD-3 C1 string | PASS | obj 0x0107255c |
| 261 | GD-3 C2 special | **FAIL (minor, state-only)** | Cleanup TRACE matches 100% (vtable store unconditional after buffer test; conditional zeroing +0x04/+0x0c/+0x08). Divergent element: modelled static initial state of the object — canon file image at 0x00f4bf78 has +0x00 = 0x00dbf320 (the base vtable itself) with +0x04/+0x08/+0x0c = 0, but the port's GD3_SPECIAL static (and test reset) starts vtable = 0. Buffer/word initial values (all zero) match. No behavioural difference in the cleanup itself (the store is unconditional), but the initial-state element is not a 100% match. Fix is one constant: initialise GD3_SPECIAL.vtable to GD3_SPECIAL_BASE_VTABLE. |
| 628 | GD-3 C3 empty | PASS | thunk = single ret; port registers observable no-op |

## Execution-risk notes
- None. No tool output was flagged; no work parked.
