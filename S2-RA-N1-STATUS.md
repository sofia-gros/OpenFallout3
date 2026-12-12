# S2-RA-N1 Status — independent re-audit of W91 N1 slice (7 destroys)

Target commit: 6ffe97962a7d86905f4764a978a26fdf027a5db7, branch port/s2-w91, base 31e065d
File: crates/fo3_nif/src/bhk_runtime_dtors.rs

## Stages — ALL DONE, overall verdict: PASS (7/7 rows PASS)
- [x] Stage 0: staged full file git-blob cf325110fbaef7a543171ec929c7ade8cf87cb1e == PC `git rev-parse 6ffe9796:crates/fo3_nif/src/bhk_runtime_dtors.rs`. Pure append: PC git diff = single hunk @@ -2587,3 +2587,1048 @@, 1045 insertions / 0 deletions, at file tail only.
- [x] Stage 1: full file context read (destroy_havok_shape order: vtable store → teardown_havok_shape_members → counter hook → base hook; shared teardown 0x8f7ef0 modelled exactly: [obj+8]!=0 gate → table[+0x8c] flag 0, then table[+0xa4] flag 1 — verified against own disasm at 0x8f7ef3–0x8f7f11).
- [x] Stage 2: own objdump disassembly of Fallout3.exe (md5 cca1519163124089e768cfe336c416a5) for all 7 bodies + bases + deleting wrappers + IAT slot 0xd9b064 (= InterlockedDecrement, proven by RVA scan). Scratch: step2-scratch-ra-n1/my_disasm.txt.
- [x] Stage 3: per-row element verdicts (see final report), decompiler-identifier scan of appended 1045 lines: no FUN_/DAT_/Cls_ anywhere.
- [x] Stage 4: final report delivered to parent.

## Per-row verdicts (binary citations)
- N1-1 bhkTriangleShape 0x94de30 PASS — store 0xe7b2bc @94de58; call 0x8f7ef0 @94de66; subl $1,[0x1169210] @94de6b (plain); call 0x90c430 @94de7c; extent 0x14 (push @94df1f in deleting wrapper 0x94df10).
- N1-2 bhkRagdollLimitsConstraint 0x9491e0 PASS — store 0xe7a9e4 @949208; call 0x8f7ef0 @949216; subl [0x11691b0] @94921b; call 0x8fbad0 @94922c; extent 0x10 (@94926f).
- N1-3 bhkPrismaticConstraint 0x94af60 PASS — store 0xe7ab5c @94af88; call 0x8f7ef0 @94af96; subl [0x11691c8] @94af9b; call 0x8fbad0 @94afac; extent 0x10 (@94afef).
- N1-4 bhkFixedConstraint 0x94b760 PASS — store 0xe7ac54 @94b788; call 0x8f7ef0 @94b796; subl [0x11691d4] @94b79b; call 0x9dd850 @94b7ac (= Generic body, call form); extent 0x10 (@94b8af).
- N1-5 bhkBallSocketConstraintChain 0x94c590 PASS — store 0xe7af3c @94c5b8; call 0x8f7ef0 @94c5c6; subl [0x11691ec] @94c5cb; call 0x9e0c50 @94c5dc; extent 0x10 (@94c65f).
- N1-6 bhkGenericConstraint 0x9dd850 PASS — store 0xe7ad2c @9dd878; call 0x8f7ef0 @9dd886 (ledger trace's FUN_00c876a0 is wrong, binary direct); subl [0x11697b4] @9dd88b (TRUE counter; ledger's DAT_01268f80 is sibling defect F-2, impl follows binary); call 0x8fbad0 @9dd89c; extent 0x10 (@94b7ef).
- N1-7 bhkExtendedMeshShape 0x94eea0 PASS (corrected design, NOT prep SPEC's +0x28/+0x24) — store 0xe7b5fc @94eeca; call 0x8f7ef0 @94eed9; sub edi(=1),[0x1169228] @94eede (plain); 1st checked decref: load [esi+0x14] @94eee4, InterlockedDecrement via [0xd9b064] on member+4 @94eef5, if 0 → vtable[+4] call @94ef02, zero store [esi+0x14]=0 @94ef04 INSIDE non-null branch (null jumps 94eee9→94ef0b skipping it), and AFTER the release — impl's release-then-zero order matches exactly; 2nd: reload [esi+0x14] @94ef0b, same decref @94ef1b, NO zero store; base call 0x96ab10 @94ef34; extent 0x18 (@94f09f). Dead-second-step reasoning HOLDS rigorously: zero store @94ef04 is the last write before reload @94ef0b with no intervening call, so reload always sees null (or slot was already null); impl pins observable consequences (exactly one release, count −1, slot null).

## Tests (+23, as claimed)
18 simple-row tests (3/row: full order with table word visible in every hook event, null-member gate, counter wrap-at-0; Fixed's 3rd test wires base hook to the real destroy_bhk_generic_constraint and pins the nested body) + 5 ExtendedMesh tests (order, count 2→1 no teardown, count 1→0 teardown inside release, null skips both steps, second step never re-releases, empty-state wrap, extent/offset/table consts). Every conditional in the binary bodies is pinned in an observable state.

Finished: 2026-12-06 JST
