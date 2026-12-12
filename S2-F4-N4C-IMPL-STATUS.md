# S2-F4-N4C-IMPL STATUS
Lane: implementation slice N4-C (BSScrapArray 3 + D-SEH 2 = 5 bodies)
Base: b16892b11a7a82663e398776e1f408f6e8d2e88e (PC A:\Project\openfo3-s2-w93, port/s2-w93)
Worktree: A:\Project\openfo3-s2-w101, branch port/s2-w101 (LOCAL clone, origin re-pointed to GitHub sibling URL, no push)
State: COMPLETE 2026-12-06
Commit: ee9a7dc642d7a5924f81fe4e5ecd6fba3424d7b7 (local only)

## Rows implemented (all verified field5 == 関数がない未実装 before work; NOT flipped by this lane)
- (ledger-S020.tsv, 157, 007a9ed0) BSScrapArray<CombatPlanNode*> own 0xe1ab6c base 0xe1ab58 -> destroy_bs_scrap_array_combat_plan_node
- (ledger-S020.tsv, 159, 007a9f90) BSScrapArray<CombatPlanLink*> own 0xe1ab94 base 0xe1ab80 -> destroy_bs_scrap_array_combat_plan_link
- (ledger-S020.tsv, 167, 007aa270) BSScrapArray<AStarNode<...>*> own 0xe1aba8 base 0xe1ab44 -> destroy_bs_scrap_array_a_star_node
- (ledger-G014.tsv, 5, 005e0120) BSScrapArray<NavMeshObstacleEdge*> own 0xe01b08 base 0xe01ad8 -> destroy_bs_scrap_array_nav_mesh_obstacle_edge
- (ledger-G014.tsv, 234, 005f38c0) BSScrapArray<CrossedTriangle> own 0xe02154 base 0xe02100 -> destroy_bs_scrap_array_crossed_triangle

## Binary verification (own objdump of Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5, all 5 bodies, 133 B each)
- Shared shape CONFIRMED for all 5 (incl. both D-SEH rows — census artefact, as SPEC said).
- Per body: own/base table stores match SPEC §4 exactly; release call is INDIRECT through [table+0x08] (own+8 then base+8); zero-store order +0x04,+0x0c,+0x08 in both runs; NO InterlockedDecrement / checked decref anywhere (no-checked-decref claim CONFIRMED).
- F-N4-4 CONFIRMED: C-5 trace calls slot address 0xe0215c as a function — binary is `call dword ptr [0xe0215c]` (indirect through the slot); trace zero-store order also wrong vs binary.

## SPEC corrections (binary governs)
1. Zero stores are INSIDE the non-null branch (the je skips call AND stores together) and they run AFTER the release call returns. SPEC §4 wording lists them after the call without the branch scope; the BSSimpleArray sibling precedent has the same inside-branch shape.
2. Consequence of (1): the second teardown is PROVABLY dead, stronger than SPEC's "dead (fields zeroed)" — even if the first release entry writes a new buffer word during its call, the post-call zero stores clobber it before the reload. Pinned by the per-wrapper rearmed-buffer tests. Port keeps the dead second teardown in position, as emitted.

## Implementation
- New module crates/fo3_gamebryo_core/src/bs_scrap_array_dtors.rs (registered in lib.rs, +1 line): one parameterised destroy_bs_scrap_array (own/base table words + own/base release hooks) with five thin wrappers carrying per-body verified table constants. State = 16-byte header (vtable, buffer@+4, size@+8, capacity@+0xc). No decompiler identifiers in code/comments.

## Tests (PC, private CARGO_TARGET_DIR=A:\Project\openfo3-s2-w101\target-w101, scoped -p fo3_gamebryo_core)
- Baseline at b16892b: 555 passed / 0 failed.
- After: 570 passed / 0 failed (+15, exactly the estimate; 3 per wrapper: non-null release pins own table word at call time + call + all three zero stores; null path pins no-call + size/capacity preserved + base store; rearmed path pins post-call zero-store clobber + base entry stays dead).
- No new warnings referencing the new module.

## In-principle pin limits
- Second (base-table) teardown's release call and its zero stores: unreachable in the binary itself (buffer word is always null at the reload — proven above), so they cannot be pinned in an observable state; modelled in position and documented as dead in the module.
- Own table word store on the null-buffer path: overwritten by the base store with no intervening observable call; pinned instead on the non-null path (hook records the stored word at call time).
- Relative order of the three zero stores (+0x04,+0x0c,+0x08): each store individually pinned (all three words end zero; null path proves they are branch-scoped), but their mutual order has no observable intermediate state.

## Remaining checklist
- [x] All work items done. Ledger flips / STEP2-STATUS are later lanes (RA/CK) — not touched.
