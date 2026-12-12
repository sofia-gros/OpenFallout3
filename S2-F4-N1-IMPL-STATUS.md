# S2-F4-N1-IMPL — Status

Lane: S2-F4-N1-IMPL (OpenFallout3 STEP 2, slice N1: 7 bhk destructors)
Worktree: A:\Project\openfo3-s2-w91 (local clone of w90, branch port/s2-w91, base 31e065d68c5c2fea7cd0684e32720979a026d77c)
Target file: crates/fo3_nif/src/bhk_runtime_dtors.rs

## Stage log
- [x] SPEC read (step2-scratch-f4-next-prep/SPEC.md §2 slice N1)
- [x] Ledger field 5 re-verified for all 7 rows: all 関数がない未実装
  - G027:136 009491e0, G027:149 0094af60, G027:155 0094b760, G027:171 0094c590, G027:201 0094de30, G027:221 0094eea0, G349:349 009dd850
- [x] Own disassembly verified for all 7 bodies (prep-lane dumps re-read instruction by instruction)
  - 6 simple rows: vtable store -> call 0x8f7ef0 -> sub [counter],1 -> base call. Counters/bases match SPEC table exactly. N1-6 true counter 0x11697b4 confirmed at 0x9dd88b (ledger F-2 defect confirmed).
  - N1-7 (0094eea0) SPEC CORRECTION: both checked decrefs load member at +0x14 (0x94eee4 and 0x94ef0b), NOT +0x28/+0x24 as SPEC stated. First decref: if non-null { InterlockedDecrement(+4); if 0 -> vtable[+4] call; store 0 -> +0x14 } (zero store inside non-null branch, 0x94ef04). Second decref: reload +0x14, same checked decref, NO zero store. Since first step zeroes the field, second step is a no-op reload step (member-destroy position pattern). Base 0x96ab10.
- [~] Worktree w91 created: git clone --local of w90 completed, branch port/s2-w91 checked out at 31e065d ("Port BSStripPSysData, NiTimeController, NiSkinInstance and the bhk list/mopp tree shape destructors (F4 M7)"), origin re-pointed, git identity set, working tree clean (0 porcelain entries) — per the clone command's own output.
- [ ] M7 pair presence in bhk_runtime_dtors.rs NOT yet verified
- [ ] Implementation appended + tests — NOT STARTED
- [ ] Scoped test run cargo test -p fo3_nif — NOT RUN
- [ ] Local commit — NOT MADE

## STOPPED — execution-risk flag (2026-12-06)
The tool result carrying the w91 clone/checkout git output was flagged by an execution-risk check and this lane's work stopped at that point, per the governing authorization: noted here and reported to the coordinator for a finisher lane to be re-dispatched. No implementation, test, or commit work was done after the flag. Remaining work: verify M7 bhk pair in crates/fo3_nif/src/bhk_runtime_dtors.rs at w91 HEAD, append the 7 N1 destroys (designs fully verified above, including the N1-7 +0x14 correction), add ~23 tests, run cargo test -p fo3_nif, commit locally (no push).

## Notes
- Counters (binary): Triangle 0x1169210, RagdollLimits 0x11691b0, Prismatic 0x11691c8, Fixed 0x11691d4, BallSocketChain 0x11691ec, Generic 0x11697b4, ExtendedMesh 0x1169228.
- Bases: Triangle 0x90c430 (flipped), RagdollLimits/Prismatic/Generic 0x8fbad0 (modernization hook), Fixed -> 0x9dd850 (Generic, in-slice), BallSocketChain 0x9e0c50 (modernization hook), ExtendedMesh 0x96ab10 (flipped).
