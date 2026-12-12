# S2-W2-SHADOWSCENE-FIX status — implementation lane (8 MISMATCH rows) — DONE

- Lane: S2-W2-SHADOWSCENE-FIX (implementation only; NO PC build/test —
  verification is the separate queue).
- Worktree: A:\Project\openfo3-s2-w25, branch port/s2-w25, base 88fa58e.
- **New commit: 88b741097d7d052360d9244ed5cc78fbcd8074d1**
  ("STEP2 S2-W2-SHADOWSCENE-FIX: fix 8 MISMATCH rows in
  shadowscenenode.cpp (fo3_render shadow_scene)"), local only, NO push.
  Tree clean after commit; git identity was already set
  (sofia-gros <sofiagros4@gmail.com>).
- Files changed: **crates/fo3_render/src/shadow_scene.rs only,
  +116 / −62 lines** (git diff --stat at commit). File SHA-256 verified
  identical VM-side and PC-side before commit
  (fdbecbb6a61b25a533ee72db7abbd25bc6590226a17e9fade2caf36d6fd14eaf).
- Naming grep over the changed file (decompiler identifier prefixes):
  ZERO hits.
- Optional VM compile check (this lane, flock rule, private target dir,
  CARGO_BUILD_JOBS=2, rustc 1.99.1, on a PC `git archive` of the new
  commit, tar SHA-256 8c4aeaac… verified both sides):
  `cargo check -p fo3_render` **exit 0, 0 errors**; warnings only, and
  the two warnings touching shadow_scene.rs (unused_assignments at the
  untouched attenuation helper, unused variable in the container match)
  are pre-existing on untouched lines. No tests run (verification queue's
  job). Scratch for this lane: ~/workspace/openfallout3/s2-w2-shadowscene-fix/
  (edited source copy + the edit/transfer scripts; check tree removed).

## Per-row account (all 8 MISMATCH rows of S2-RA-SHADOWSCENE-FULL)

- **005e4fb0 (remove_at, resize path)** — the resize path's second copy
  now moves **count − 1 elements** from data[index + 1 ..] into the new
  buffer (was: only the valid tail count − 1 − index, zero-filling the
  rest), so the stale slots at data[count .. index+count−1] are carried
  past the new count exactly as the canon raw element copy does. The
  copy length is clamped only to the port buffers' actual extents
  (source/destination), which cannot bind in any shrink scenario where
  the canon copy stays inside its own allocation. Evidence: audit
  record + ledger-G008 trace (second copy count = self->count - 1).
- **00ae1d60 (CalculateLightingAtPoint)** — the ambient/diffuse tail now
  reads the **sun entry** (the node's directional_light field, the entry
  set_sun_light writes and the constructor wraps with the default light)
  instead of the never-populated ambient_light field; and the black
  fallback on an unset light is gone — the entry's light is dereferenced
  unconditionally (expect, mirroring canon's unchecked dereference of
  the +0xe0 entry's light at binary @0xae1dce / +0xf8 / +0xc8).
  Aggregation loop unchanged (was element-exact).
- **00ae1eb0 (weighted lighting)** — two parts.
  (1) The per-light evaluation is now a real implementation of the
  binary body @0xb1e0c0 (verified by this lane directly from
  Fallout3.exe): early-outs on light == ignore, entry shadow-enabled
  (+0xec), and light flags +0x30 bit 0 (detached); cached attenuation
  = 1.0 for non-point lights, else 1 − clamp01(|position − light
  position| / radius)^2 using the +0xe0 radius (port `radius`);
  direction factor = dot of the negated unit (target − position) with
  the unit (position − light position), clamped to [0, 1] (binary
  doubles @0xdb38a8 = 1.0, @0xdb38b0 = 0.0, re-read by this lane);
  result = cached attenuation × direction factor × brightest
  dimmer-scaled diffuse component. The caller chain now passes an
  `ignore: Option<&LightRef>` (the binary compares the evaluation's
  third argument against the light pointer; the old port `flags: i32`
  parameter could not represent it — see seam note below).
  (2) The ambient/diffuse/direction tail now reads the sun entry, same
  fix as 00ae1d60 (binary @0xae1f53 reads this+0xe0 unconditionally).
  Aggregation/counting around the evaluation unchanged (was exact).
  NOTE on the audit record's shorthand: it phrases the direction factor
  as "dot of the light's negated direction with unit(target −
  position)"; the binary itself computes
  (−unit(target − position)) · unit(position − light position), which
  is what is implemented — the record's own instruction is "implement
  Evaluate per @0xb1e0c0", and the binary is the arbiter.
- **00ae3600 (shadow-light reorder)** — ShadowSceneNode::new now
  defaults shadow_sort_range to **1.0** (was 0.0). Evidence: the global
  at 0x1067b74 is file-backed .data storing 1.0f (audit record, binary
  read). No other element of the row changed.
- **00ae2ff0 (light stats)** — output lines now use the canon format
  separator: "light count = N" / "shadow light count = N" (was ": ").
  Evidence: binary format strings "%s = %hu" / "%s = %d" (audit
  record). Argument widths (u16 / i32) already matched.
- **00ae4330 (collect_and_apply_lights)** — the non-bound branch now
  forwards the caller's list into both callees instead of an empty
  list: collect_and_apply_lights takes a new `scene_lights:
  &[ShadowLightRef]` parameter (the port's modelling of the canon list
  argument for the shader callees; the function has no callers anywhere
  in the workspace — verified by grep over all crates) and passes it to
  apply_shader_lights_to_geometry / check_bound_and_children_via_shader.
  The container (pA/pB) arguments are now forwarded in the via-shader
  branch too, as the canon trace passes them to both callees (the
  predicate branch already did). Bound branch unchanged.
- **00b1fe60 (light_affects_bound)** — the always-affects kind is now
  **Directional** (was Ambient). Evidence: binary @0xb1fe7b compares
  against the RTTI object at 0x108f468, identified by the audit as the
  directional light class (ctor sets direction triple (1,0,0), type
  byte 3). All other elements unchanged.
- **00b20120 (wrap_light)** — the +0xf5 kind flag is now set from
  kind == **Ambient** (was Directional). Evidence: binary @0xb201e0
  compares against the RTTI object at 0x1090974, identified by the
  audit as the ambient light class (size 0xf0, type byte 0). The field
  is renamed is_directional_light → is_ambient_light so the name says
  what the flag is (field had no readers outside wrap_light/new —
  verified by grep). The +0xf4 point flag and the cached-position /
  attenuation-1.0 elements are unchanged.

## Seams / notes for the re-audit lane

1. **00ae1eb0 signature change**: calculate_lighting_weighted's third
   parameter changed from `flags: i32` to `ignore: Option<&LightRef>`,
   because the binary's evaluation compares that argument against the
   light pointer (an ignore-light), which an i32 cannot represent.
   Verified: no caller of calculate_lighting_weighted /
   calculate_lighting_at_point / light_affects_bound exists anywhere in
   the workspace outside shadow_scene.rs (grep over all crates), so no
   flipped row's call site is affected.
2. **00ae4330 parameter addition**: collect_and_apply_lights gained the
   `scene_lights` parameter (see row account); it likewise has no
   callers in the workspace. The via-shader branch's container
   forwarding was aligned with the trace at the same time — flagged
   here explicitly so the re-audit can judge it.
3. **00b20120 field rename** (is_directional_light → is_ambient_light):
   no external readers; create_shadow_light and other wrap_light
   consumers use wrap_light itself, whose other elements are untouched.
4. Nothing outside these 8 rows was edited: the diff touches only the
   functions/fields named above (single file, +116/−62). The 2 UNPROVEN
   rows (00ae50f0 / 00ae1460, default colour runtime value) were NOT
   touched, per scope.
5. No PC build/test was run by this lane (per brief); the VM cargo
   check above is the optional pre-check only. Rows stay pending until
   the scoped re-audit + PC batch at 88b7410.
