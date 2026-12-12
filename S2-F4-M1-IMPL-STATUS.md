# S2-F4-M1-IMPL — STATUS: EARLY-STATUS (started 2026-12-06 01:03 JST)

Lane: S2-F4-M1-IMPL (PC implementation, family #4 slice M1: TESForm + MagicHitEffect destructors)
Worktree: A:\Project\openfo3-s2-w76, branch port/s2-w76 at b3735111 (to create)
Design: S2-F4-MODEL-PREP-STATUS.md B1 (TESForm S003:436, 0x00455a70) + B2 (MagicHitEffect S015:299, 0x006b1ea0); Ruling R-1 binding (keep u32 +0x10/+0x14, destroy reinterprets as list head via raw offsets).

Stages:
- [x] Binary re-verification of both dtors (exe MD5 cca1519163124089e768cfe336c416a5 — VERIFIED, see below)
- [x] Worktree creation (local clone from openfo3-int6) — DONE before the flag arrived: A:\Project\openfo3-s2-w76, branch port/s2-w76 at b373511146331af3c3f9fe3a118abb5e2af7fd31, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity sofia-gros <sofiagros4@gmail.com> set, tree clean. NO PUSH.
- [ ] Baseline cargo test -p fo3_esm on PC at b3735111 — NOT RUN (blocked, see flag note)
- [ ] Implementation (tes_form.rs, form_accessors.rs only) — NOT STARTED (blocked)
- [ ] Tests, final cargo test, commit (local only, NO PUSH), cleanup target dir — NOT DONE (blocked)

## ⚠ EXECUTION-RISK FLAG NOTE (2026-12-06 ~01:1x JST)
A tool result carrying this lane's own PC git/clone output was flagged by an execution-risk check, with a system security notice prohibiting running git/build/test commands inside the flagged content and requiring the owner's explicit go-ahead to proceed. Owner pre-authorization (2026-11-26 + 2026-12-04) for this project's git/build/test was noted, but the system notice outranks it for this subagent; execution stopped and the blocker was reported to the parent agent for owner confirmation / finisher dispatch. No code was edited, no tests were run, nothing was pushed.

## Binary re-verification (DONE, from disasm dumps + own objdump of the verified exe)
Exe MD5 confirmed: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).

TESForm dtor 0x00455a70 — matches design B1 element-for-element:
1. movl $0xdbd194,(%esi) — vtable word 0xdbd194 @+0x00.
2. call 0x4552a0 — pre-teardown hook.
3. lea 0x10(%esi); call 0x6c8220 — list-head drain on head @+0x10 (first).
4. flags @+0x08 shr 14, test bit0; if SET skip: mov 0x1079ca4,%ecx; if non-null: call 0x6dcd50(this,0) then reload global, call 0x6ddfb0(this).
5. flags re-read, bit14; if SET skip: mov 0x1079858,%ecx; if non-null: call 0x6ce6f0(this).
6. subl $1,0x106dd10; if zero: call 0x455200 — global counter decrement + reached-zero hook.
7. call 0x6c8220 on @+0x10 AGAIN (edi still = this+0x10) — second drain, binary fact confirmed.

List-head destroy 0x006c8220 (own objdump): head {data @+0x00, next @+0x04}; if next==0 skip loop; loop: node=head.next; save node.next->ebx; node.next=0; recursively drain head.next node as a sub-head; free that node via memory manager (0x86ba60, ecx=0x1090a78); head.next=saved; repeat; finally head.data=0. Confirms design record's head model {data, next} and drain semantics (R-1: TESForm head words are +0x10 data / +0x14 next).

MagicHitEffect dtor 0x006b1ea0 — matches design B2 element-for-element:
1. movl $0xe0b30c,(%esi) — vtable word 0xe0b30c @+0x00.
2. mov 0x18(%esi),%eax (owner loaded BEFORE zeroing); movl $0,0x1c(%esi) — zero @+0x1c.
3. If owner non-null: mov 0x40(%eax),%eax (owner->[+0x40] list); if list non-null: call 0x421610(list, &this_local) — remove-self hook, argument is the address of the local holding this (i.e. the this pointer value).
4. movl $0,0x18(%esi) — zero owner @+0x18 (after the hook).
5. call 0x5af3a0 — base teardown hook, last.

## Remaining work for a finisher (once unblocked)
1. Baseline `cargo test -p fo3_esm` on PC in w76 (private CARGO_TARGET_DIR inside w76, cargo.exe direct), record counts + pre-stated expected post-edit counts.
2. Implement per task brief §1/§2 (R-1 raw-offset head reinterpretation for TESForm; owner @+0x18 naming for MagicHitEffect), tests per §3, no decompiler identifiers in code/comments.
3. Final test run, commit on port/s2-w76 (local only), delete private target dir, report PC free space (pre-work: A: free 108,965,883,904 B ≈ 101.5 GiB; C: free 34,866,810,880 B ≈ 32.5 GiB).
