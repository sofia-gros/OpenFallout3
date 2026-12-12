# S2-GEN-THUNK-GD-IMPL — Status

Lane: implement GEN-THUNK G-D remainder (44 rows, GD-1/GD-2/GD-3) in fo3_ui.
Base required: 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c on A:\Project\openfo3-int6 (verify HEAD first; STOP if advanced).
Worktree: A:\Project\openfo3-s2-w112, branch port/s2-w112. Never push.

## Verified state
- [x] SPEC.md + gd-table.tsv read fully (44 rows: GD-1 21, GD-2 17, GD-3 6)
- [x] gd-sample.txt traces read (list teardown 0x006c8220, container clear 0x00bd12d0, list+0x28 0x00565db0, composite 0x004051c0, member+vdtor 0x005e4e20, heap sample, string-free sample, special sample)
- [ ] Per-row thunk disassembly for ALL 44 thunks (pointer globals for GD-B, string objects for GD-C1) — IN PROGRESS
- [ ] int6 HEAD verified == required base
- [ ] setting_collection.rs precedent read
- [ ] Baseline fo3_ui test count recorded
- [ ] Implementation GD-1 / GD-2 / GD-3
- [ ] Scoped tests green, commit, record hash

## Remaining-work checklist
- Extract per-row params from binary; verify row bodies are onexit-registration skeleton
- Create worktree, implement, test (~12 new tests expected), commit

## TEST-PIN notes
- (to fill per element during implementation)

## Execution-risk notes
- None yet.

## Progress log
- Binary extraction complete: extract.py + extract-out.txt in lane scratch. All 44 row bodies verified uniform: push thunk; call onexit wrapper; pop ecx; ret.
- Per-row params extracted from binary (this lane): GD-B pointer globals (17): lines 256/319/320/321/362/365/366/367/368/373/374/375/376/382/383/601/615 -> 0x0106dfbc, 0x0106f8d8, 0x0106fcfc, 0x0106fd24, 0x0106ff08, 0x0106fe4c, 0x0106fe50, 0x0106fdc0, 0x0106ff0c, 0x0106ff94, 0x0106fec8, 0x0106fe2c, 0x0106ff98, 0x0107010c, 0x01070104, 0x010714d0, 0x01071564.
- GD-C1 string objects (4): line 244 -> 0x0106dcf8, 665 -> 0x01072344, 681 -> 0x01072544, 682 -> 0x0107255c. Canon store order verified from bytes: buffer +0x00, then word +0x06, then word +0x04 (SPEC text listed +0x04/+0x06 without order; binary governs).
- GD-C2 special: object 0x00f4bf78, buffer at +0x04, vtable value 0x00dbf320 stored at +0x00 unconditionally AFTER the buffer null-test; zeroing (+0x04, +0x0c, +0x08 in that order) happens ONLY when buffer was non-null (stores are past the je). SPEC §3.2 wording does not state this conditional; binary governs.
- int6 HEAD verified == 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (required base). Worktree A:\Project\openfo3-s2-w112 created via git clone --local, branch port/s2-w112, git identity set, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git (same as int6). Never push.
- Baseline fo3_ui tests at base in w112 (CARGO_TARGET_DIR=target-w112): lib 220 passed + 1 + 2 other targets = 223 total, 0 failed. Matches INT-39 smoke (ui 223).
- Precedent read: setting_collection.rs G-E section (modelled statics, named seams, Mutex registry Vec, LIFO run_*_exit_cleanups, in-file tests). New code goes in sibling module exit_cleanup_thunks.rs per SPEC allowance.

## RESULT — COMPLETE
- Commit: 9edef1860596b4f35222335945bb5eca5ea70cee on branch port/s2-w112 (worktree A:\Project\openfo3-s2-w112, base 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c). NOT pushed.
- Files: crates/fo3_ui/src/exit_cleanup_thunks.rs (new, sibling module per SPEC allowance) + crates/fo3_ui/src/lib.rs (one line: pub mod exit_cleanup_thunks;). 2 files, 1383 insertions. SHA-256 verified after scp (exit_cleanup_thunks.rs 2e5409c4..., lib.rs 6f9ad937...).
- Tests: cargo test -p fo3_ui (CARGO_TARGET_DIR=target-w112, CARGO_BUILD_JOBS=2): lib 234 passed / 0 failed (baseline 220 + 14 new), other targets 1 + 2 + 0; total 237 / 0 failed. All 14 new tests verified by name in a filtered run.
- No ledger rows flipped. STEP2-STATUS.md untouched.

## Full row list (ledger S025; line / row VA / thunk VA) — all 44 implemented
GD-1 (21): 25/0x00c832d0/0x00d86790, 258/0x00c8adc0/0x00d878c0, 259/0x00c8add0/0x00d878d0, 260/0x00c8ae20/0x00d878f0, 369/0x00c8f040/0x00d88b60, 370/0x00c8f050/0x00d88b30, 371/0x00c8f060/0x00d88b40, 372/0x00c8f070/0x00d88b50, 377/0x00c8f0c0/0x00d88b70, 379/0x00c8f170/0x00d88dd0, 388/0x00c90020/0x00d88e40, 612/0x00c974e0/0x00d89ce0, 613/0x00c974f0/0x00d89cf0, 614/0x00c97500/0x00d89c80, 632/0x00c98bb0/0x00d89f80, 633/0x00c98bc0/0x00d89f90, 634/0x00c98bd0/0x00d89fa0, 635/0x00c98be0/0x00d89fb0, 658/0x00c9ab90/0x00d8a0a0, 690/0x00c9be90/0x00d8a290, 698/0x00c9cab0/0x00d8a380.
GD-2 (17): 256/0x00c8abb0/0x00d877a0, 319/0x00c8d9f0/0x00d87e10, 320/0x00c8daf0/0x00d886b0, 321/0x00c8db00/0x00d886e0, 362/0x00c8ee70/0x00d88980, 365/0x00c8f000/0x00d889b0, 366/0x00c8f010/0x00d889e0, 367/0x00c8f020/0x00d88a10, 368/0x00c8f030/0x00d88a40, 373/0x00c8f080/0x00d88a70, 374/0x00c8f090/0x00d88aa0, 375/0x00c8f0a0/0x00d88ad0, 376/0x00c8f0b0/0x00d88b00, 382/0x00c8f5e0/0x00d88de0, 383/0x00c8f5f0/0x00d88e10, 601/0x00c96ef0/0x00d89b60, 615/0x00c97520/0x00d89c90.
GD-3 (6): 244/0x00c89ed0/0x00d876e0, 261/0x00c8ae30/0x00d87930, 628/0x00c985a0/0x00d89f60, 665/0x00c9b0a0/0x00d8a100, 681/0x00c9bab0/0x00d8a1f0, 682/0x00c9bac0/0x00d8a230.

## TEST-PIN coverage (every conditional store/call exercised in observable non-no-op state)
- List teardown: populated 3-node chain (order + per-node field-zero-before-free events) + all-13 zero-state census.
- Container clear: populated 3 elements with count reaching 0 (flush fires once, at last element) + count-not-reaching-0 (no flush) + empty container (fields zeroed, no element events).
- Composite A1: member-dtor event strictly before list frees.
- A4: pointee refcount 1 (virtual dispatch), 2 (no dispatch), null (member only).
- A5: per-element dtor/free interleave in chain order.
- GD-2: null slots (17, no events), decrement-to-nonzero, decrement-to-zero dispatch.
- GD-C1: populated (free + word order +6 then +4) and buffer-null (zeroing still runs).
- GD-C2: buffer present (vtable reset first, release, zero order +4/+12/+8) and buffer null (vtable reset only, words PRESERVED — binary-conditional stores).
- GD-C3: registration exists, run is observably no-op.
- Registration/LIFO: GD-1 census (21, exact line order + exact reverse run order), GD-2 census (17), all-44 census (exact 44 line order, LIFO endpoints).
- No in-principle-impossibility items: every conditional element above has an observable test state.

## BLAST-RADIUS (shared helpers, verified at every call site against the binary)
- pool_free (shared pool release): call sites = list teardown (per node, after field-zero), A5 teardown (per element, after element dtor), C1 string free (buffer). Same semantics at all 3 site classes: single release call, argument = object being freed, order = chain/buffer order. Verified in extract-out.txt thunk/dtor traces.
- release_refcounted (decrement + zero-check + virtual dispatch): call sites = GD-2 x17 thunks + A4 dtor tail. Identical instruction shape at all 18 sites (load, null-test, decrement via import, zero-test, vtable+4 dispatch). Verified per-thunk in extract-out.txt (all 17 GD-B first-instruction pointer globals extracted individually).
- teardown_list_object: call sites = 13 A2 objects + composite A1 tail. Same dtor target for all 14 sites.

## Binary-vs-SPEC disagreements recorded (binary governed)
1. GD-C1 zeroing order is +0x00, +0x06, +0x04 (SPEC §3.2 listed fields without order).
2. GD-C2 zeroing is conditional on buffer non-null (SPEC §3.2 did not state the condition); vtable store is unconditional but occurs AFTER the buffer load/test.
3. Container-clear final zeroing order is +0x08, +0x00, +0x04 and runs even for empty containers; per-element trace includes shared free-list push with count decrement and a flush call when the count reaches exactly 0 (SPEC summarised as "unlink/clear each element, zero fields").

## Remaining-work checklist
- [x] All items complete. Nothing outstanding in this lane.
