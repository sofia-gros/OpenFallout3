# S2-W2-ANIMCTL-FIX2 status — fix lane for the 7 ANIMCTL re-audit MISMATCH rows

Lane: S2-W2-ANIMCTL-FIX2 (implementation only; no builds/tests — verification is the coordinator's pipeline: scoped re-audit → VM check → PC batch).
Worktree: A:\Project\openfo3-s2-w21, branch port/s2-w21. Base verified via PC SSH helper: HEAD f5705c0, tree clean.
**Commit: 1aedccf** — "S2 ANIMCTL fix2: resolve 7 re-audit mismatches in nicontrollermanager.cpp and nigeommorphercontroller.cpp" (2 files, +92/−27; tree clean after commit; local only, no push).
Files changed: crates/fo3_render/src/controller_manager.rs (sha256 ee7cd5af…), crates/fo3_render/src/geom_morpher.rs (sha256 fa72053b…) — PC-side Get-FileHash matched the VM scratch copies exactly before commit.
Naming grep over the diff/files (FUN_|DAT_|Cls_|param_|unk_|GlobalObject): **zero hits**.

OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and tests on this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-* trees) via the PC SSH helper, and reading this project's own git/build/test output (standing instruction 2026-11-26; direct order 2026-12-04 23:33). Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES. (No such flag occurred in this lane.)

## Per-row changes + canon evidence

1. **008b5070 (geom_morpher.rs)** — `MORPH_SETTER_FORCED_TIME` changed 0.0 → **-f32::MAX**. Evidence: re-audit binary read at 0x008B5070 — the flag-bit-5 path loads the dword at 0x00E2CC48 = 0xFF7FFFFF = −f32::MAX into the time field.

2. **008b4be0 (geom_morpher.rs)** — `GeometryBound::compute_bounding_sphere` rewritten from centroid-average to the canon **AABB-extremes algorithm**: per-component min/max corners over the vertices → centre = (min+max)×0.5 → radius = sqrt of the maximum squared distance from the centre; empty input keeps centre (0,0,0), radius 0. Evidence: canon body Bound88::ComputeBoundingSphere in f3_decomp `src/gamebryo2.2/corelibs/nimain/console/nibound_console.cpp` (lines 351–~500; the 4-wide unrolled min/max loop and tail loop are semantically plain per-component min/max), binary-arbitrated by the re-audit at 0x00849DD0.

3. **008a8830 (controller_manager.rs)** — `link_sequences_to_target` now takes `stream: &mut dyn ManagerStream` and `base_link: &mut dyn FnMut(&mut Self, &mut dyn ManagerStream)` (same shape as the existing `link_object`) and calls `base_link(self, stream)` FIRST, before binding sequences to the target. Evidence: ledger-G061 trace (base LinkObject call is the first element) + binary 0x008A8830: first call is 0x78C030 with ecx=this, stream pushed.

4. **008a8e50 (controller_manager.rs)** — `post_load_fixup` rebuilt to the full canon element order. All three previously-unresolved callees were resolved from canon bodies + binary, never by name:
   - First call: binary 0x008A8E50 calls 0x8381D0 with ecx=this (the manager) and the source pushed — ledger-G069 row 008381d0 identifies 0x8381D0 as the **base time-controller LoadBinary**: NiObject base load, then object flags / frequency / phase / lo & hi key times read from the stream with version-gated flag remapping. Port: new first parameter `load_base_fields: &mut dyn FnMut(&mut Self)`, invoked first.
   - Notifier: the notifier pointer is read from the source stream at +0x24C (binary: `mov esi,[edi+0x24C]`); its notification function (field at +8) is called with (first-output slot, count 1, active flag = 1, trailing 1); the return value is **added to the notifier's pending field at +4** (binary: `add [esi+4], eax`); the first output byte decides `use_cumulative_animation` (stored at this+0x68). Port: `notify: &mut dyn FnMut(&mut bool, bool) -> i32` called with the active flag set, result accumulated into the new `notifier_pending: &mut i32` parameter, first output stored to `use_cumulative_animation`.
   - Source refresh: binary then calls 0x82B620 on the source — ledger-G069 row 0082b620 body: reads a count from the stream context at +0x24C, appends it to the count array at +0x264 (growing by doubling), and runs the per-object load step that many times. Port: `refresh_source: &mut dyn FnMut()` invoked at exactly that position.
   - Version gate unchanged (>= 0x0A010068, read from source +0xD8). The replacement palette comes from the source stream's DeserializeObject (binary call 0x82B5D0; ledger-G069 row 0082b5d0: reads a link id, 0xFFFFFFFF → null, else the loaded-object table entry) — the existing `source_palette` parameter models its result. The swap now follows the canon refcount protocol: old palette dec-ref (delete-at-zero via the port's flag), store replacement, replacement inc-ref. (Canon's pointer-identity skip cannot arise under the port's ownership model — a caller cannot hand the manager's own stored palette back — so no identity branch is modelled; noted for the re-audit.)

5. **008a9780 (controller_manager.rs)** — `process_clone` gains a first parameter `base_process_clone: &mut dyn FnMut(&mut Self)`, invoked before all existing steps. Evidence: ledger-G061 + binary 0x008A9780: first call is 0x837CA0 (base ProcessClone) with ecx=this and the cloning argument pushed.

6. **008b5540 (geom_morpher.rs)** — fresh-controller `update_enabled` changed true → **false** (in the `Default` impl that `GeomMorpherController::new()` uses). Evidence: canon ctor body in f3_decomp nigeommorphercontroller.cpp (Obj_b10413F3 ctor, ~line 1999): object flags 0, morph data = argument (null from the factory), no items, update-enabled / update-normals / needs-update / update-bounds all false. All other elements already matched.

7. **008b5a60 (geom_morpher.rs)** — `copy_member_data` now performs the base CopyMemberData step FIRST. The base callee was resolved from the binary: 0x008B5A60's first call is 0x8A8470, a thunk (`jmp`) to 0x837BC0 — ledger-G069 row 00837bc0, the time-controller CopyMemberData body: base object copy, then dest gets object flags, frequency, phase, lo/hi key times, start time, last time, weight-adjusted last time; target remapped through the cloning process's clone map (found + type-matching clone → dest target, otherwise no target); next controller cloned when present. Port: copies frequency / phase / lo_key_time / hi_key_time / start_time / last_time / weight_adjusted_last_time into dest, then `dest.target = target_clone_lookup(source target)` via the new `target_clone_lookup: &dyn Fn(&MorphGeometry) -> Option<MorphGeometry>` parameter (only when the source has a target), all before the existing flags copy and morph-data step — so the morph-data step's can-update test now reads the remapped dest target, as canon does. `create_clone` passes a lookup that finds nothing (its entry point carries no cloning process; the fresh clone keeps no target, as before).

## Overlaps with already-flipped rows (named per brief)

- `GeometryBound::compute_bounding_sphere` is called only by `update_geometry_bound` (row 008b4be0 itself, two call sites) — no other flipped row's behaviour changes.
- `update_enabled = false` in `Default` also reaches row 008b5b70 (`create_clone`'s fresh controller, previously PASS): canon's clone factory constructs through the same ctor, so false is the canon value there too — the change makes that row more, not less, faithful.
- `copy_member_data`'s new signature is used by `create_clone` (008b5b70) — updated at its single call site; its own elements (allocate, copy, return) are unchanged.
- No other callers of `post_load_fixup` / `link_sequences_to_target` / `process_clone` / `copy_member_data` exist anywhere in the worktree's fo3_render sources (verified by scoped findstr over that one directory on the PC).

## Seams left

- **008b5a60 next-controller sub-element**: the base time-controller copy also clones the source's next controller into dest when present. The port's GeomMorpherController has no next-controller field at all (no controller in geom_morpher.rs models a next chain), so this sub-element has no port counterpart to write into; left unimplemented and named here rather than inventing a new field. All elements the re-audit named for this row (the time-controller fields) are implemented.
- **008a8e50 palette identity check**: see row 4 note — unrepresentable under the port's ownership model, not a behavioural gap for any constructible input.

## Not done (by design)
No builds, no tests in this lane. Verification path for the coordinator: scoped re-audit of the 7 rows → VM check → PC batch at HEAD 1aedccf.
