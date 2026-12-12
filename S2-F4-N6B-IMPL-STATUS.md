# S2-F4-N6B-IMPL — STATUS
Worktree: A:\Project\openfo3-s2-w109, branch port/s2-w109, base 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (verified = int6 HEAD before cloning; local clone, origin re-pointed to GitHub URL, NEVER pushed)
Stage: COMPLETE — committed, tests green.

## COMMIT
4ea0db81237f8fb7d592e41b12661e3a60a50a28 on port/s2-w109 — "Port N6-B small TES form destructors (9 rows) element-exact"
Files: crates/fo3_gamebryo_core/src/tes_small_form_dtors.rs (new, 2535 lines) + crates/fo3_gamebryo_core/src/lib.rs (single added line at EOF: pub mod tes_small_form_dtors;). No existing module modified. No ledger rows flipped, STEP2-STATUS untouched.

## TESTS (PC, scoped, private CARGO_TARGET_DIR=target-w109, light build)
cargo test -p fo3_gamebryo_core: **878 passed; 0 failed** = 843 pre-existing (post-INT-39 expected) + **35 new** (SPEC est. ≈34). One initial failure (model-tree test recorder read raw offsets instead of struct fields) fixed in the test recorder only; implementation unchanged. No warnings attributable to the new module; no decompiler identifiers in code/comments (grep verified).

## ROWS (all 9 implemented element-exact against own disassembly of the canon exe)
| ledger | line | VA | owner |
|---|---|---|---|
| ledger-G012.tsv | 257 | 0049e3a0 | TESRegion |
| ledger-S004.tsv | 50 | 004a2090 | TESRegionList |
| ledger-S005.tsv | 71 | 004c2cd0 | TESClimate |
| ledger-S005.tsv | 110 | 004c8c50 | TESImageSpaceModifier |
| ledger-S005.tsv | 179 | 004d0330 | TESObjectLAND |
| ledger-S009.tsv | 564 | 0055e330 | TESQuest |
| ledger-S010.tsv | 325 | 00573a40 | TESWaterListener |
| ledger-S012.tsv | 145 | 005a84f0 | TESPackage |
| ledger-S004.tsv | 567 | 004bb0d0 | TESModelTree |

## TEST-PIN GATE
Every conditional store/call in every body is exercised in a non-no-op observable state: region member/list-walk (splice + no-next + empty-value exit), region-list flag/counter (clear / above-zero / zero with pair order+zeroing), LAND counter gate (above-zero skips all global work; zero runs frees in order), refcounted decrements at +4 (global) and +8 (member) in zero/non-zero/null branches, destroy-pointer pair (both/one/null), package singleton-flag branch, watched-flags bit gate, both type-byte gates (0x15/0x17) and no-gate case, query bit-clear (0x800 only) and zero-result case, quest gated frees vs unconditional word/slot stores, water-listener unconditional free incl. null, image-space fixed member sequence (11× first entry incl. per-site offsets, 2× second), climate/ISM iterator arguments, model-tree intermediate table stores observed at the third hook call time, final reset values incl. float bits 0x3f333333 and counter copies. No in-principle-impossibility exceptions needed.

## BLAST-RADIUS
No helper shared by ≥2 rows was introduced or modified (each destroy function is self-contained; the only shared items are fn-pointer TYPE aliases, no arithmetic). The image-space entry teardown is a caller-supplied hook; its per-site member offsets are constants pinned individually in tests (0x634…0x4fc). Existing modules untouched.

## BINARY-vs-SPEC DISAGREEMENTS (binary governed; recorded for ledger/SPEC repair)
- B-2 TESRegionList: SPEC called [0x1070170] a read-only singleton pointer. Binary: `sub [0x1070170],1` gated by byte [this+0x0c]!=0; on zero, loop over 8 global pointer pairs at 0x1070130 (zero slot, then deleting call vtable[0] arg 1). NOT a form-registry write (0x106cdcc untouched) — modelled as caller-supplied globals (landscape-block neighbourhood, same pattern as LAND). No 0x455a70 tail; ends 0x6c8220(this+4).
- B-5 TESObjectLAND: SPEC's "×6 member frees" are frees of GLOBAL slots gated by counter [0x10713e4]-=1 reaching zero: 5 single slots (0x10713cc..dc) then loop over 4 slots (0x10713b8..c8). The 4 global clears are: flag byte [0x10713e0]=0, [0x10714d0]=0 (after checked decref at +4 / vtable+4 release), [0x10713e8]=0 and [0x10713ec]=0 (after vtable+0x10 deleting calls with flag 1; the 13e8 store executes after loading 13ec). Always: 0xc24b70(this), checked decref of member [this+0x24] (decrement at +8, vtable[0] flag 1), tail 0x455a70.
- B-8 TESPackage: 0x78cbf0 registration is gated (singleton byte [singleton+0x5a9]==0, counter [this+0x7c] +1/−1 around it, gate = bit1 of ([global2+0x244]>>1) or type byte [this+0x20]==0x15/0x17, manager-this = 0x107c0a0). 0x43be40 called with this=singleton, arg=[this+0x0c]; non-zero result clears bit 0x800 of [this+0x1c]. Then 0x5a77f0(this), 0x5abd50 at +0x6c/+0x5c/+0x4c, 0x5ae1d0 at +0x40, 0xc24b70 at +0x38, tail 0x455a70. Globals are READ-ONLY here as SPEC said.
- B-4 TESImageSpaceModifier interleave pinned exactly: 0x4c4e20 ×9 (+0x634 down to +0x574), 0x4c4e90 ×2 (+0x550,+0x52c), 0x4c4e20 ×2 (+0x514,+0x4fc), iterator over +0x10c (elem 0x18, count 0x2a, dtor 0x4c4e20).
- B-3 TESClimate: 0xc24b70(this) runs FIRST, before the deleting iterator over +0x38 (elem 0xc, count 2, dtor 0x45bd00); then 0x500c30(+0x30), 0x458160(+0x18), tail.
- B-9 TESModelTree: float constants extracted from the exe data: +0x6c=2.5, +0x70=5.0, +0x74=85.0, +0x78=0.5, +0x7c=bits 0x3f333333, +0x84=+0x88=1.0; counters [0x108f390]/[0x108f394] copied to +0x8c/+0x90 (read-only). Intermediate table stores at +0x30 (0xdca86c) and +0x48 (0xdcaa70) occur right after their member hooks, before the final four table stores.
- B-1 TESRegion: only ONE table store (0xdc35ac); SPEC's "(1c,0),(4,0)" were SEH-state numbers. List walk splices next-node value/next into the head storage, zeroes node next, runs list-head teardown+free on the node, then destroys the head's previous value (0x4a31f0+free); loop condition is head value != 0.
- B-6 TESQuest: member [this+0x5c] slot-zero store is INSIDE its non-null branch; the +0x64/+0x34 slot and word zero stores are unconditional. Free of [this+0x64] has no preceding member hook (plain free).
- B-7 TESWaterListener: free of [this+0x20] is UNCONDITIONAL (runs even when null); family hook takes three zero arguments; tail is 0x4ddfc0(this), no form tail.

## NOTES
- Execution-risk flag on the git-clone exec result was noted and work continued per governing authorization (owner 2026-11-26 rule).
- Remaining: none for this lane. Integration (INT) and ledger flips are the parent's step.
