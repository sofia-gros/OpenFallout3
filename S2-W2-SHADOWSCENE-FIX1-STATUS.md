# S2-W2-SHADOWSCENE-FIX1 lane status
- Worktree: A:\Project\openfo3-s2-w25 (port/s2-w25), stacked on a71015e.
- Commit: **88fa58e** (local only, no push) — 1 file changed,
  crates/fo3_render/src/shadow_scene.rs only (+29/−16). PC file SHA-256
  3E214EC764C6EEEAAFF7FC7BBAE25F05F7E4BC5D2E7BDE058CA4A64A55BCAA0D ==
  VM scratch copy edited and audited line-by-line (diff vs a71015e copy
  contains exactly the items below, nothing else; CRLF preserved).
- NO builds/tests in this lane (per brief; S2-V-SHADOWSCENE re-run verifies).

## Per-item disposition

1. **Blend row 00ae2550 — FIXED.** Canon verified first: f3_decomp
   src/bsshader/shadowscenenode.cpp blend body ends `return used > 0;`
   (return type unsigned), ledger-G008 trace agrees ("RET used > 0").
   Port change: `blend_light_direction` final return is now
   `u32::from(used > 0)` (0/1); the internal contributor counter is
   unchanged (it still indexes the weight/delta arrays and drives the
   loop exactly as before), and the early no-main-light return was
   already 0. Doc comment changed from "Returns the number of
   direction contributors used." to "Returns 1 when any direction
   contributor was used, otherwise 0." No decompiler identifiers in
   added lines.

2. **E0599 `flatten` on Option at 784:36 and 791:40 — FIXED.**
   `free_list: Vec<Option<T>>::remove(0)` already returns the element
   type `Option<T>`, which is exactly the type of `item`; both call
   sites now assign the remove result directly. Element semantics
   identical (same element popped, same loop).

3. **E0502 at 1223:23 (`apply_shader_lights_to_geometry`) — FIXED.**
   The mutable shader borrow is now scoped to the presence check,
   lighting-property check, and the reset-counter increment; the bound
   copy is taken after that borrow ends, and the applied-key pushes /
   remove-items increment re-borrow the shader field per statement.
   Statement order is unchanged: none-check → lighting check → reset
   increment → bound copy → source selection → pushes in order →
   remove-items increment → lights-applied flag.

4. **E0502 at 1355:9 (`collect_and_apply_lights`) — FIXED.** The
   object's container light list is cloned into a local vector first
   (light references are shared handles, so the cloned list holds the
   same entries in the same order); the owner-A / owner-B slice
   selection by container kind is unchanged and still evaluated before
   the mutable call. No evaluation-order or element change.

5. **E0277 `SceneObject: Default` at 2111:5 — FIXED.** Added
   `impl Default for SceneObject` delegating to the existing
   constructor with the node kind (`Self::new(SceneObjectKind::Node)`),
   so every field value is exactly what that constructor builds; no
   existing constructed value changes. The group light entry's derived
   Default now holds.

## Compile risk (for the re-run)
- Low. The flatten fix is a direct type identity; the Default impl
  reuses the existing constructor; the container clone relies on the
  light reference type being Clone (it is a reference-counted handle,
  cloned elsewhere in the same file). The borrow restructures use only
  field re-borrows after scoped borrows end. No local rustfmt/cargo was
  available VM-side and this lane is build-free by brief, so first
  compile confirmation is the S2-V-SHADOWSCENE re-run.
