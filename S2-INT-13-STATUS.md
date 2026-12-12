# S2-INT-13 STATUS
Scope: PC integration round int6 — merge w27 cap 333da37, then w31 cap 9c12fe2, then w32 cap 40a3662 into A:\Project\openfo3-int6 branch port/int-20261205. Merge + mechanical union only, no ledger edits, no new implementation, no pushes.
Baseline expected: HEAD 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed (INT-12 final), tree clean — verifying.
Stage: baseline check started 2026-12-05 15:26 JST
- Merge 1 (w27 333da37): GEN-F005 + GEN-S001-GA in fo3_gamebryo_core — pending
- Merge 2 (w31 9c12fe2): GEN-ACC-1 (fo3_esm) + GEN-ACC-2 (fo3_combat ai_process.rs) — pending
- Merge 3 (w32 40a3662): GEN-ACC-3 (fo3_combat ai_process.rs) — pending, expected ai_process.rs union conflict
- Smoke: cargo check + test fo3_gamebryo_core / fo3_combat / fo3_esm — pending
- Contained verified-PASS target: 4,828

## RESULT: STOPPED at Merge 1 — non-mechanical conflict in extra_data.rs (2026-12-05)
- Baseline PASS: int6 HEAD 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed, branch port/int-20261205, tree clean.
- Caps verified in their worktrees (clean): w27 333da379853274e0041cec8c7e41f6c625826029, w31 9c12fe2c9f1a2fe3561e3dd47c191571e824ad99 (parent 853c0cb GEN-ACC-1), w32 40a3662fe6a1a71361ff9024470654c3e059d7b4 (parent = int6 HEAD 12498f1). Fetched into int6 as refs/int13/{w27,w31,w32}.
- Merge 1 (w27 333da37) FAILED with add/add conflict in crates/fo3_gamebryo_core/src/extra_data.rs (2 conflict hunks spanning the whole file). lib.rs auto-merged; reserved_noops.rs (GEN-F005) added cleanly. Brief expected at most a lib.rs union — this conflict is outside that expectation.
- WHY IT IS NOT A PURE MECHANICAL UNION (verified from the three versions, copies in step2-scratch-int-13/):
  - int6 already has its own extra_data.rs (3,748 lines, from the S2-W2-BSEXTRADATA line, e.g. 3bd286e / 1f3aced / 525ac36): `pub struct ExtraDataList { entries: Vec<ExtraData>, presence: [u8; 0x12], cache: [Option<usize>; 0x8D] }` with 296 pub fns and its own `ExtraDataList::new()`.
  - w27's GA extra_data.rs (562 lines) defines a SECOND, incompatible `pub struct ExtraDataList { head: Option<Box<BsExtraData>>, present_flags: [u8; 21] }`, its own `new()`, plus `BsExtraData` and the 54 GA accessors as methods on that type (57 pub fns; only name overlap with int6's type is the type itself + `new`).
  - The w27 impl lane had searched its own older base tree and found no ExtraDataList (its STATUS records this), so the collision only exists against int6's current state.
  - A textual union in one module = duplicate `pub struct ExtraDataList` + duplicate `new()` = does not compile. Any fix (rename w27's types, or re-home the 54 accessors onto int6's Vec<ExtraData> representation, or submodule split) is a semantic/design decision, explicitly out of this lane's scope ("do not improvise semantics").
- ACTION TAKEN: `git merge --abort`; int6 restored to HEAD 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed, tree clean (verified). Scratch refs refs/int13/* deleted. Merges 2 (w31) and 3 (w32) NOT attempted (mandated order; merge 1 is a hard stop). Smoke NOT run. No ledger edits, no pushes, no code written.
- UNBLOCK OPTIONS for coordinator (not taken here): (a) a dedicated lane re-homes the 54 GA accessors + 6 tests onto int6's existing ExtraDataList representation (or renames w27's types into a submodule) with its own audit, then a fresh INT lane merges all three caps; (b) merge only the F005 half of w27 (98cc802, reserved_noops.rs — it merged cleanly) in a separate lane and hold GA. Note w31/w32 ai_process union was not reached/tested.
- Contained verified-PASS remains 4,447 (INT-12) in int6; the 4,828 figure was NOT reached.
