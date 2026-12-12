# S2-F4-N4B-FIX — Status

**Slice:** Fix RA-N4B FAIL on N4-B (B-4 BSTScrapHeapMessageQueue 006e84f0, B-5 BSTLLMessageQueue 0073a4d0)
**Branch:** port/s2-w100 (PC worktree A:\Project\openfo3-s2-w100), base commit a34a1f5
**Task:** Remove non-existent `destroy_popped` hook from the two BST queue destructors' shared drain; fix pinned tests; core tests green; one new commit, no push.

## Verified state (at lane start)
- RA record read: ~/workspace/openfallout3/S2-RA-N4B-STATUS.md — B-1/B-2/B-3/B-6 PASS, B-4/B-5 FAIL, single divergence = extra per-TryPop destroy_popped hook. RA evidence: B-4 body 006e84f0 EH FuncInfo sole unwind action = base dtor 0x6e84e0 on `this`, no local ctor/dtor; B-5 guard dtor 0x607340 runs exactly once (inlined at 0x73a548), not per pop.
- Scratch: ~/workspace/openfallout3/step2-scratch-f4-n4b-fix/

## Verified evidence
- PC worktree: branch port/s2-w100 at a34a1f5, clean except untracked target-w100/.
- Own disassembly (objdump on RA body bins, Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 matches): B-4 (006e84f0) loop 0x6e853f–0x6e8563 contains exactly 3 calls per round — exchange via ebp [0xd9b06c] (1,0), try-pop via edx ([eax+0x18]), exchange via ebp (0,1) — NO other call; body has no local ctor/dtor call anywhere. B-5 (0073a4d0): guard ctor 0x607040 called ONCE before the loop (0x73a50f); loop identical 3 calls only; leftover-item release after loop exit. => destroy_popped hook has no binary counterpart. Claim CONFIRMED.
- PC-wide findstr: destroy_popped / QueueDrainHooks referenced ONLY in bst_queue_dtors.rs — removing the hook field/type breaks nothing else.
- Edit diff vs a34a1f5 file (verified by diff in scratch): only (a) module/drain doc wording, (b) PoppedTaskDestroyFn type removed, (c) QueueDrainHooks.destroy_popped field removed, (d) the one invocation line in drain_message_queue removed, (e) tests: Event::DestroyPopped variant + recording_destroy_popped + hooks wiring removed, DestroyPopped dropped from the 2 expected sequences (scrap empty-queue test, scrap drains-in-order one_round). No test split/merge; no other assertion touched.

## Checklist
- [x] Verify PC worktree at a34a1f5, clean
- [x] Verify binary claim against own disassembly of 006e84f0 / 0073a4d0
- [x] Edit bst_queue_dtors.rs only: remove destroy_popped invocation (+ minimal hook-signature cleanup)
- [x] Rewrite scrap/ll queue test expected event sequences to true binary trace (no DestroyPopped in drain)
- [x] Prove setting_dtors.rs and lib.rs zero diff (git diff)
- [x] cargo test -p fo3_gamebryo_core on PC (windowless, private target dir target-w100): 0 failed, record exact passed count (pre-fix 575)
- [x] Commit on port/s2-w100 naming RA-N4B FAIL + binary evidence; record hash + diff stat here immediately after

## Result: COMPLETE
- **Fix commit: 60f0300d5647676198456b0327665a0f9ed75737** on port/s2-w100, on top of a34a1f5. NOT pushed.
- Diff stat: `crates/fo3_gamebryo_core/src/bst_queue_dtors.rs | 32 +++++++------------------` — **1 file changed, 9 insertions(+), 23 deletions(-)**. setting_dtors.rs and lib.rs: zero diff (git status showed only bst_queue_dtors.rs modified pre-commit; post-commit tree clean except untracked target-w100/).
- File hash verified both sides before test: SHA-256 c385a80946bd58d1c5b51e0a0b17c1ab5ce3c97ed27f0c5d53e5c32154d09abd (VM scratch == PC worktree).
- **Tests: cargo test -p fo3_gamebryo_core (PC, CARGO_TARGET_DIR=target-w100, windowless SSH): 575 passed; 0 failed** (+0-passed doc suite line). Count UNCHANGED from pre-fix 575 — explained: no test was added, removed, split or merged; only the two expected event sequences that pinned DestroyPopped were corrected, and the recording hook/variant wiring was removed. All 12 bst_queue_dtors tests pass, including scrap_queue_empty_queue_pops_once_and_releases and scrap_queue_drains_in_order_until_empty with the true trace (Exchange(1,0) -> TryPop -> Exchange(0,1) per round, no destruction event). No new warnings from bst_queue_dtors.rs (log warnings are pre-existing in other modules).
- Production change scope: drain_message_queue no longer calls any per-pop destruction; QueueDrainHooks lost the destroy_popped field; PoppedTaskDestroyFn type removed; doc wording updated to state the binary fact. Drain loop structure, interlocked entry model (triples (ptr,1,0)/(ptr,0,1), return semantics), B-5 one-time guard construction + leftover checked release, and all SettingT/BSTaskManager code byte-identical in behaviour.
- No ledger rows flipped. STEP2-STATUS.md not edited. Ready for RA-N4B-2 + CK-N4B-2.

## Log
- Lane started 2026-12-06 ~06:01 JST. Status file created (early-status rule).
- Own disassembly verified (objdump, body bins from RA scratch; exe MD5 matched RA's cca1519163124089e768cfe336c416a5).
- Edited on VM, scp'd to PC with inline quoted options, SHA-256 verified both sides.
- Test run + commit completed 2026-12-06 ~06:1x JST; hash/diff recorded immediately after commit (commit-then-record).
