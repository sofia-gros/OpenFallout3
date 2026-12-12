# S2-RA-SYNTAX-B4-FIX — Independent Element Re-Audit

- Lane: S2-RA-SYNTAX-B4-FIX (read-only, VM-side). Date: 2026-12-05.
- Scope: commit `3308d7c2d861272f68cf331380a6f629202c5db1` on port/s2-w57, parent int6 @ 0865b66c5718b03d8a08e8b45982f57b573be767.
- Evidence (independently fetched via PC worktree A:\Project\openfo3-s2-w57, NOT the impl summary): `git show` diff saved to step2-scratch-ra-b4fix/diff-3308d7c.txt; full file at commit saved to step2-scratch-ra-b4fix/particles-3308d7c.rs.
- Blob identity VERIFIED: parent blob eb2efb90ee9aafa3a2d575ade6892cb479d971e5 → commit blob 70fcf01d4d7858baefce7c5e9d5bfead610a66a9; diffstat = 1 file, +386/−0 exactly as briefed.

## Per-row verdicts — PASS 8 / FAIL 0

| # | Struct | Ledger (ledger-G072.tsv) line | Verdict | Element check |
|---|---|---|---|---|
| 1 | GrowFadeModifier | 286 | **PASS** | modifier.is_equal (name/order/active, target excluded) → grow_time → grow_generation → fade_time → **base_scale → fade_generation** — canon tail order exact (RA-B4A row 1 swap corrected). |
| 2 | PlanarCollider | 262 | **PASS** | collider.is_equal base (bounce → spawn_on_collide → die_on_collide → spawn_modifier presence+resolver → parent presence-only → next_collider presence+resolver) → collider_object (+0x2C) presence+resolver → width → height → x_axis → y_axis. Exact canon sequence. |
| 3 | ColliderManager | 358 | **PASS** | modifier.is_equal (target excluded) → collider presence+resolver only; nothing else compared. |
| 4 | BombModifier | 375 | **PASS** | modifier.is_equal → bomb_object presence+resolver → bomb_axis → decay → delta_v → decay_type → symmetry_type. Exact. |
| 5 | GravityModifier | 192 | **PASS** | modifier.is_equal → gravity_object presence+resolver → gravity_axis → decay → strength → force_type → turbulence → turbulence_scale → world_aligned. Exact. |
| 6 | BoxEmitter | 148 | **PASS** | core.is_equal (pre-existing EmitterCore chain via modifier.is_equal, target excluded) → emitter_object **presence-only** `(>=0)==(>=0)` → width → height → depth. Presence-only at exactly this site. |
| 7 | AgeDeathModifier | 380 | **PASS** | modifier.is_equal → spawn_on_death → spawn_modifier presence+resolver. Exact. |
| 8 | Collider | 435 | **PASS** | bounce → spawn_on_collide → die_on_collide → spawn_modifier presence+resolver → parent (manager) **presence-only** → next_collider presence+resolver; **collider_object NOT compared**; no field dropped or added (all 7 struct fields accounted: 6 compared + collider_object deliberately skipped). |

## Cross-cutting checks

- **Target excluded everywhere**: all modifier-based rows route through the pre-existing `NiPSysModifier::is_equal` (file line 341: name_index + order + active only), matching canon base 0x00ac5f20 which never reads +0x10. Collider row has no modifier base (canon likewise starts from the RTTI gate + scalars).
- **Presence-only sites**: exactly two — BoxEmitter emitter_object and Collider parent — both implemented as raw `(a >= 0) == (b >= 0)` with no resolver call. Every other link goes through `linked_is_equal` (presence-XOR + resolver).
- **Resolver contract**: `linked_is_equal` — presence = index ≥ 0; presence mismatch → false; `!a_present || sub_is_equal(a, b)` short-circuits so the resolver is invoked only when both present. Matches the in-tree NiPSysMeshEmitter pattern (&dyn Fn(i32,i32)->bool, resolver only when both present). && chains preserve canon short-circuit order throughout.
- **Scalar semantics**: plain f32 `==` (false on unequal or NaN — result-equal to canon fucompp idiom per both RA records); Vector3 derived == (result-equal to canon inverted Point3 compare per RA-B4A shared facts). No scalar order changed in any row.
- **NAMING GREP over the whole diff: CLEAN** — no FUN_/DAT_/Cls_/GlobalObjectO2 identifiers, no canon VAs (no 0x00ac…/hex addresses) in code, comments, or tests. Added comments are Japanese prose describing element order only.
- **Derived PartialEq retained** on the 8 structs — same as the pre-existing correct-pattern structs (NiPSysModifier/EmitterCore/Cylinder/Mesh all keep the derive with the inherent is_equal as the canonical route); not a discrepancy.

## Tripwire — CONFIRMED

- Impl status record states baseline 110/0 → post-edit 118/0, pre-stated delta +8. Diff independently confirms exactly **8 new #[test] functions**, one per struct, all named `*_is_equal_*`.
- Discriminating cases asserted (verified in the diff, per test):
  - differing-target-equal: GrowFade (10 vs 99), BoxEmitter, AgeDeath, Gravity, Bomb, ColliderManager.
  - resolver-equal distinct objects: AgeDeath (5 vs 42, always_equal true / never_equal false), Gravity, Bomb, ColliderManager, Collider (50/70), Planar (collider_object 80).
  - presence mismatch unequal: BoxEmitter (−1), AgeDeath, Gravity, Bomb, ColliderManager, Collider (parent −1), Planar (collider_object −1).
  - resolver NOT invoked when both absent: AgeDeath and ColliderManager assert both-−1 pairs equal under never_equal.
  - presence-only sites: BoxEmitter emitter_object 5 vs 42 equal; Collider parent 6 vs 60 equal.
  - Collider's skipped collider_object: 8 vs 80 equal, and vs −1 also equal.
  - differing scalar unequal in every test (e.g. GrowFade base_scale and fade_generation each flipped separately — pinning the corrected tail order).

## Bottom line

**8 PASS / 0 FAIL.** Every element of the fix matches the canon element sequences proven in S2-RA-SYNTAX-B4A/B4B at the exact ledger lines above; no element discrepancy found. No code or ledger changes made (read-only lane).

S2-RA-SYNTAX-B4-FIX done.
