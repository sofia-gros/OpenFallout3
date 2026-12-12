# S2-RA-SHADOWSCENE-R status — scoped re-audit of FIX1 commit 88fa58e

- Lane: S2-RA-SHADOWSCENE-R (VM re-audit, NEW PROTOCOL 2026-12-05 00:39 JST).
  NO builds/tests run in this lane, by brief.
- Target: A:\Project\openfo3-s2-w25 @ **88fa58e** (stacked on a71015e),
  crates/fo3_render/src/shadow_scene.rs only (+29/−16, 1 file).
  PC worktree clean, HEAD 88fa58e; PC file SHA-256
  3E214EC764C6EEEAAFF7FC7BBAE25F05F7E4BC5D2E7BDE058CA4A64A55BCAA0D ==
  the fix lane's recorded hash (S2-W2-SHADOWSCENE-FIX1-STATUS.md).
  Full diff a71015e..88fa58e read line-by-line (saved in
  step2-scratch-ra-shadowscene-r/diff-88fa58e.txt); it contains exactly
  the 6 scoped items below, nothing else.
- Scope: ONLY the elements changed by the fix stack. The original
  audit's other 53/54 PASS findings (S2-V-SHADOWSCENE-STATUS.md) stand
  untouched and were not re-audited.

## Verdict: **PASS** (scoped element re-audit)

No mismatching element found in any of the 6 scoped items.

## Item-by-item

1. **Blend row 00ae2550 — element-exact.** Full new body compared
   line-by-line against the a71015e body: the ONLY changes are the doc
   sentence and the final return. Final return is now
   `u32::from(used > 0)` (0/1), matching canon (`return used > 0;`,
   ledger-G008 "RET used > 0", f3_decomp shadowscenenode.cpp).
   Doc comment now reads "Returns 1 when any direction contributor was
   used, otherwise 0." — describes canon. Internal counter behaviour
   unchanged, verified in the body: `used` still starts 0, is set to 1
   in the main-light branch, increments once per non-detached point
   light while indexing `weights[used]` / `deltas[used]`, breaks the
   loop at `used >= MAX_BLEND_LIGHTS`, drives the
   `for i in 0..used` normalisation loop, and is forced to 1 in the
   no-positive-weight fallback; the early no-main-light return is
   still literal 0 (= `used > 0` when no contributor exists). The
   `*result = point + direction` write still precedes the return.
   Row 00ae2550 is now element-exact.

2. **E0599 flatten ×2 (pop_first_marked_entry) — unchanged values.**
   `free_list: &mut Vec<Option<T>>`; `Vec::remove(0)` already returns
   the element type `Option<T>`, exactly the type of `item`. Both call
   sites now assign the remove result directly. Same element popped,
   same loop order, same marked-check/return flow. Type-identity fix
   only.

3. **E0502 @ apply_shader_lights_to_geometry — statement order and
   every value unchanged.** New scoped block performs, in the original
   order: none-check → return true; lighting-property check → return
   false; `lighting_reset_calls += 1`. Then, in original order:
   bound copy (`geometry.own_bound()`), source selection
   (owner A → owner B → scene list), one
   `applied_light_keys.push(light.borrow().key())` per source light in
   order, `remove_items_after_calls += 1`, `flags |=
   OBJECT_FLAG_LIGHTS_APPLIED`, return true. The per-statement
   re-borrows are guarded by `if let Some(shader)`, which is provably
   always Some at those points (the None case returned true inside the
   scoped block, and nothing between can clear `geometry.shader` —
   `key()` borrows the light, not the geometry). No constructed value
   changes.

4. **E0502 @ collect_and_apply_lights — unchanged.** The container
   light list is cloned into a local first:
   `ShadowLightRef = Rc<RefCell<ShadowSceneLight>>`, so
   `object.container_lights.clone()` yields the same shared handles in
   the same order (handle clone, no pointee copy). The owner-A /
   owner-B slice selection by container kind (TypeA / TypeB) is
   unchanged and is still evaluated before the mutable
   `apply_shader_lights_to_geometry(object, …)` call; the slices now
   borrow the local clone instead of the field. `object`'s own list is
   not mutated. No evaluation-order or element change beyond the
   clone itself (transient Rc refcounts only).

5. **E0277 SceneObject: Default — via the existing constructor.**
   Added `impl Default for SceneObject { fn default() -> Self {
   Self::new(SceneObjectKind::Node) } }`. `SceneObject::new` itself is
   untouched in the diff, so every field value a default construction
   produces is exactly what that constructor builds (kind Node, bound
   None, flags 0, empty children/container_lights, all counters 0,
   shader/apply_target None, …). No pre-existing constructed value
   changes (SceneObject had no Default before; the derived Default of
   GroupLightEntry at the old 2111 error site now resolves through
   this impl).

6. **Naming check on the fix diff — PASS.** No `FUN_` / `DAT_` /
   `Cls_` / `GlobalObjectO2` / `param_N` identifiers in any added line
   of the diff (grep over added lines clean; the commit message is
   likewise descriptive only).

## Caveat (protocol, not a mismatch)

- This lane ran NO build/test (per brief). Element-level PASS means
  the changed elements are canon-exact and the restructures preserve
  statement order/values on inspection; actual compile success is for
  the downstream VM cargo-check pre-check / PC crate batch to confirm
  (pipeline: re-audit PASS → VM check → PC batch → flip).
