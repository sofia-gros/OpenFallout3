# S2-RA-N4B-2 — Narrow Re-Audit of N4B-FIX (B-4/B-5 only)

**Slice:** Re-audit fix commit 60f0300d5647676198456b0327665a0f9ed75737 on port/s2-w100 (parent a34a1f5)
**Scope:** B-4 (S017:160, 006e84f0 BSTScrapHeapMessageQueue) + B-5 (S018:426, 0073a4d0 BSTLLMessageQueue) drain trace; diff shape; test-pin re-check; ledger rows unchanged.
**Scratch:** ~/workspace/openfallout3/step2-scratch-ra-n4b-2/ (fix_diff.txt, dis_b4.txt, dis_b5.txt — my own objdump of the VM exe copy)
**Binary:** Fallout3.exe v1.7.0.3, MD5 re-verified by me: cca1519163124089e768cfe336c416a5 (p12-3-scratch copy)

## Status: COMPLETE — B-4 PASS / B-5 PASS

- NOTE (2026-12-06): an exec tool result carrying this project's own directory listing was flagged as an execution risk. Per governing authorization (owner standing rule 2026-11-26 + order 2026-12-04 23:33; AGENTS.md execution-risk rule), noted here and CONTINUED with pre-authorized read-only git inspection / objdump / text reads on this project's worktrees. No foreign content was executed.

## 1. Diff shape — CONFIRMED
- `git diff --stat a34a1f5..60f0300` (PC worktree A:\Project\openfo3-s2-w100): **1 file changed, 9 insertions(+), 23 deletions(-)** — crates/fo3_gamebryo_core/src/bst_queue_dtors.rs only.
- Blob identity (git rev-parse on PC): setting_dtors.rs 2eb06a05e090… at BOTH commits; lib.rs c8d6ff15243c… at BOTH commits → byte-identical. bst_queue_dtors.rs 0136d470… → 67c45b5b….
- Cross-check: git blob hash computed locally (LF-normalized) of the FIX-lane scratch copy of bst_queue_dtors.rs = 67c45b5b… = the committed 60f0300 blob, so the file I audited line-by-line IS the committed fixed file. RA-scratch setting_dtors.rs/lib.rs also hash to the same blobs.
- Full diff read: changes are exactly (a) module/drain doc rewrite stating the binary fact, (b) PoppedTaskDestroyFn type removed, (c) QueueDrainHooks.destroy_popped field removed, (d) the single `(hooks.destroy_popped)(local_task);` invocation removed from drain_message_queue, (e) test wiring (Event::DestroyPopped variant, recording_destroy_popped, hooks wiring) removed and DestroyPopped dropped from the 2 expected sequences. No other production code touched — SettingT (B-1/B-2/B-3) and BSTaskManager (B-6) code untouched.
- Decompiler identifiers in changed lines: NONE (grep of full diff for FUN_/DAT_/param_/Cls_ = 0; destroy_popped appears only on removal lines).

## 2. Independent disassembly — fixed trace matches element-for-element

### B-4 006e84f0 (my objdump, dis_b4.txt)
- 0x6e8528: `movl $0xe11294,(%esi)` own-table store; ebp ← [0xd9b06c] (interlocked entry).
- Loop 0x6e853f–0x6e8563, exactly 3 calls per round and NO other call:
  1. push 0 / push 1 / push edi(this+4) / `call *%ebp` → exchange(ptr,1,0); `test %eax,%eax; jne 0x6e8565` → break if old != 0 (no TryPop on acquire-fail).
  2. `mov (%esi),%eax; mov 0x18(%eax),%edx; call *%edx` → TryPop via vtable slot +0x18.
  3. push 1 / push 0 / push edi / `call *%ebp` → exchange(ptr,0,1) release; `test %bl,%bl; jne 0x6e853f` → loop only while popped.
- 0x6e8565: `movl $0xe1115c,(%esi)` final base store. No local ctor/dtor call anywhere in the body (only other call = cookie check 0xc0018c at exit); consistent with RA's EH finding (sole unwind action = base dtor).
- Fixed Rust drain_message_queue is exactly: exchange(1,0)!=0→break; try_pop; exchange(0,1); !popped→break — and destroy_bst_scrap_heap_message_queue stores 0xe11294 → drain → 0xe1115c, no base call. **Element-for-element match, no destruction event anywhere. B-4 PASS.**

### B-5 0073a4d0 (my objdump, dis_b5.txt)
- 0x73a4fd: `movl $0xe15204,(%esi)` own-table store.
- Guard ctor `call 0x607040` at 0x73a50f — exactly ONCE, before the loop, on the local later used as the TryPop slot; state byte set to 1 at 0x73a51a.
- Loop 0x73a522–0x73a546 byte-identical shape to B-4: exchange(ptr,1,0) via [0xd9b06c] → jne exit if old != 0 → TryPop via slot +0x18 → exchange(ptr,0,1) → loop only while popped. Exactly 3 calls/round, NO destruction.
- After exit 0x73a548: one-time leftover checked release — item ptr from guard local [esp+0x1c], null-checked (je skip); decrement via `call *[0xd9b064]` on item+4; deleting call via item vtable slot +0x4 only when decrement returns 0. State byte reset to 0 at 0x73a54e (the one-time guard cleanup RA identified, inlined dtor 0x607340).
- 0x73a56c: `movl $0xe150f0,(%esi)` final base store.
- Fixed Rust destroy_bst_ll_message_queue: 0xe15204 → construct_guard once → shared drain into guard local → leftover: if non-null, decrement count at item+4, deleting_call only on 0 → 0xe150f0. **Element-for-element match. B-5 PASS.**

## 3. Test-pin re-check — NO PIN LOSS
- Fixed file contains ZERO occurrences of DestroyPopped / destroy_popped / PoppedTaskDestroy (grep = 0). Test count unchanged: 12 #[test] in both a34a1f5 and fixed versions; no test added/removed/split/merged.
- The two rewritten sequences use full-vector assert_eq, not weakened assertions:
  - scrap_queue_empty_queue_pops_once_and_releases: exactly [Exchange(0,1,0), TryPop, Exchange(1,0,1)] + lock==0 + base word — pins lock-release pairing for the failed-pop round, with no destruction event.
  - scrap_queue_drains_in_order_until_empty: 3 rounds × the exact same triple via assert_eq on the whole event vec — pins per-round release pairing and loop-while-popped.
- Remaining conditional elements still pinned (all present and asserting):
  - Acquire-fail exit with no TryPop: scrap_queue_acquire_failure_exits_without_popping (scripted exchange result 7; expects exactly [Exchange(0,1,0)], base word still restored).
  - Lock-release pairing: the two sequences above + scrap_queue_exchange_targets_the_lock_word_at_offset_4 (4 exchanges, all on lock word at +0x04).
  - Mid-drain contention: scrap_queue_lock_contention_mid_drain_stops_popping (script [0,0,9]; asserts exactly 1 TryPop).
  - B-5 guard-once + leftover both ways: ll_queue_constructs_guard_before_draining (ConstructGuard is event[0], 2 TryPops, no Decrement/DeletingCall when no leftover); ll_queue_leftover_item_with_live_count_is_not_deleted (Decrement(1) present, no DeletingCall, count now 1); ll_queue_leftover_item_reaching_zero_is_deleted (final two events exactly [Decrement(0), DeletingCall]).
- Judgement: the rewrite removed ONLY the divergent DestroyPopped expectations; every other conditional pin survives at full strength. No pin loss.

## 4. Ledger rows — UNCHANGED
audit/chunks ledgers, field 5 checked by me for all 6 rows (addresses on the rows match the audited bodies):
- S002:371 (004310a0), S010:339 (00575420), S017:189 (006ed320), S017:160 (006e84f0), S018:426 (0073a4d0), S021:77 (00aa4800) — field 5 == 関数がない未実装 for every row. Ledgers NOT flipped by me; STEP2-STATUS.md NOT edited; no code edited.

## Verdicts
- **B-4 (S017:160, 006e84f0): PASS** on fixed commit 60f0300.
- **B-5 (S018:426, 0073a4d0): PASS** on fixed commit 60f0300.
- Diff shape: CONFIRMED (bst_queue_dtors.rs only, +9/−23; setting_dtors.rs/lib.rs byte-identical; no decompiler identifiers).
- Test pins: CONFIRMED (DestroyPopped expectations gone; all remaining conditional pins intact at full assert strength).
- B-1/B-2/B-3/B-6 not re-audited (out of scope); confirmed untouched via blob identity + diff hunks.
