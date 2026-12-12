# S2-RA-SHADOWSCENE-FULL status — VM FULL per-item re-audit of held SHADOWSCENE rows (READ-ONLY)

- Lane: S2-RA-SHADOWSCENE-FULL (VM, read-only; NO builds, NO tests, NO
  code changes, NO flips — coordinator applies flips from the PASS list).
- Scope: the 21 SHADOWSCENE rows held pending by S2-RR-SHADOWSCENE
  (13 modelled/unproven + 8 spot-verified-only), canon file
  src/bsshader/shadowscenenode.cpp, port crates/fo3_render/src/shadow_scene.rs.
- HEAD audited: **w25 @ 88fa58e9799d518267f9af2f992fcba1225e3485**
  (branch port/s2-w25, clean; verified via PC git through ssh-pc.sh).
  Port file obtained read-only by PC `git archive` (tar SHA-256
  85a431a1120ca5d7c70d88df6d8e1894d1ac438514314ba80008840d832a82b0 —
  identical to the S2-CK-BATCH-A record for the same HEAD).
- Evidence: ledger-G008 canon traces, f3_decomp bodies
  (shadowscenenode.cpp / shadowscenelight.cpp / nimain TUs /
  NiPoint3.h / units.json address map), and binary arbitration on
  ~/workspace/openfallout3/playercam-work/Fallout3.exe (objdump + raw
  section reads; image base 0x400000, .data raw VA 0xf46000–0x106c800,
  BSS to 0x117b79c).

## Counts

- **PASS: 11** — 00ae1630, 00ae2550, 005fca80, 00ae2330, 00ae2490,
  00ae32a0, 00ae3520, 00ae3ab0, 00ae4190, 00ae5ca0, 00b20030
- **MISMATCH: 8** — 005e4fb0, 00ae1d60, 00ae1eb0, 00ae3600, 00ae2ff0,
  00ae4330, 00b1fe60, 00b20120
- **UNPROVEN: 2** — 00ae50f0, 00ae1460
- NOT-IMPLEMENTED: 0. Total 21 ✓

## Binary arbitrations that settled held items

- **NiPoint3::ZERO identity (settles 00ae1630 + 00ae2550):** the canon
  bodies pass `NiPoint3::ZERO` (declared `static const NiPoint3 ZERO`,
  f3_decomp/include/NiPoint3.h:35). In the binary both functions load
  the same 3-float global at **0x108ec68** (00ae1630 @0xae16dc;
  00ae2550 @0xae2594), and units.json types 0x108ec68 as a const
  NiPoint3 in multiple TUs. The canon constant named ZERO is (0,0,0);
  the port's Vec3::ZERO / maximum = 0.0 matches element-for-element.
- **Shadow sort range (settles 00ae3600 against the port):** decomp's
  own address map (units.json) maps DAT_011ad834 → **0x01067b74**,
  which is FILE-BACKED .data; the binary reads there in the reorder
  body (@0xae3687 etc., `flds 0x1067b74`) and the stored value is
  **1.0f** (bytes 0000803f). It is NOT runtime-default-0.
- **Stats format (settles 00ae2ff0 against the port):** the binary
  stats body @0xae2ff0 calls the format helpers @0x847ce0 / @0x847d30,
  whose format strings are binary-read: **"%s = %hu"** (0xe235f0) for
  "light count" and **"%s = %d"** (0xdd7bbc) for "shadow light
  count". Separator is " = ", not ": ".
- **RTTI kind identities (settle 00b1fe60 + 00b20120):** IsKindOf in
  the binary walks the RTTI parent chain (vtable+8 GetRTTI, parent at
  +4) against a target RTTI object; each target's class was identified
  by its GetRTTI stub → vtable → ctor:
  - 0x108f498 = **NiPointLight** (GetRTTI @0x848020, vtable 0xe23624,
    ctor @0x847f00 sets the attenuation triple +0xf0/+0xf4/+0xf8 =
    0.0/1.0/1.0, type byte +0x9d = 2).
  - 0x1090974 = **NiAmbientLight** (GetRTTI @0x865c10, ctor/create
    @0x865be0: size 0xf0 — matching niambientlight.cpp's 0xF0 delete —
    no fields beyond NiLight, type byte +0x9d = 0).
  - 0x108f468 = **NiDirectionalLight** (GetRTTI @0x840280, ctor
    @0x840230 sets the direction triple +0xf0/+0xf4/+0xf8 = (1,0,0),
    type byte +0x9d = 3).

## Per-row verdicts

### PASS (11)

- **00ae1630 (cull-state pass)** — canon (decomp FUN_00b5ac90 + binary):
  per node bA = TestBound(data, 0, NiPoint3::ZERO) && PointTest(camera
  world translate); state = bA ? 1 : 2. Port update_node_cull_states:
  passes = bound_test_passes && point_test_passes; cull_state 1/2 —
  element-exact; the ZERO argument is the binary-verified global
  0x108ec68 (above). The two tests' internals are other rows.
- **00ae2550 (blend direction)** — FIX1 return `u32::from(used > 0)`
  already scoped-PASS (S2-RA-SHADOWSCENE-R). The held element was
  `maximum` derived from a ZERO point: binary @0xae2594 loads global
  0x108ec68 (NiPoint3::ZERO) and computes the component sum / 3,
  which is 0.0 for (0,0,0) — port's maximum = 0.0 and
  direction = Vec3::ZERO initialisation match. All other elements
  were element-exact in S2-V. PASS.
- **005fca80 (RemoveRange)** — canon trace + decomp body
  (FUN_00b5aea0): m = count − start − n, clamped to n; copy
  (data+start ← data+(count−m), m); count −= n. Port remove_range is
  element-identical (the RR grouping with remove_at's resize model
  does not attach to this row: RemoveRange has no resize path). PASS.
- **00ae2330 (SPShader pass)** — full trace comparison (ledger-G008):
  enabled = property type == 1 (default when slot absent); use =
  enabled && data present (default-data count == 0 when slot absent);
  data = slot data or default; early end when an enabled slot's data
  count is 0; single / second-only / pair selection — all match port
  select_shadow_pass_data. The remaining canon calls
  (Begin/AddData/BeginPair/EndPair/Flush/End) are renderer submission,
  modernisation-side per the S2-V boundary judgement, which this audit
  confirms. Named non-blocking seam: for a present-but-null data slot
  canon's early-end check dereferences the null data pointer (crash
  path); the port substitutes the default data's count — crash-path
  representation only, no reachable-state difference. PASS.
- **00ae2490 (process_target_if_eligible)** — canon trace: gate
  type ∉ {1,3} && state == 0 && (u16)source_threshold > (u16)state;
  acceptance callback (object, target+0x2c); state = accepted ? 1 : 2;
  on acceptance walk the list, break at the first type-1 item whose
  state-and-plane check fails. Port is element-identical (its
  absent-inner early return covers a pointer canon dereferences
  unconditionally — crash-path seam only). PASS.
- **00ae32a0 (geometry-tree update)** — canon trace: iterate child
  array, skip nulls; scene node → recurse; kind-of target geometry
  else skip; prepare (FUN_00b5c940(obj, true)); Update; geometry view
  present → revID++, update vector = (time, 0, 0); count++. Port
  update_geometry_tree matches every element. PASS.
- **00ae3520 (create_shadow_light)** — canon trace: entry byte +0xFC
  (cached-position flag) = 1 BEFORE wrapping; fresh light flags &= ~1;
  wrap; SetShadowEnabled(true); byte +0xED = 0; append to owner list;
  refcount decrement (delete at zero); return entry. Port
  create_shadow_light matches in order and value; the refcount drop
  is represented by the port's Rc ownership (ShadowSceneLight carries
  no counter field — the same representation as already-flipped
  rows). PASS.
- **00ae3ab0 (membership rebuild)** — canon trace + decomp
  FUN_00b5d300 body: detach when (light flags & 1) or fade < 0.05
  (port: detached flag || fade_c4 < 0.05 ✓; the canon `(double)0.05f`
  comparison is value-identical for an f32 fade); record root +
  self-refresh; per root item: both membership tests fail → remove
  entry (+ sub-owners lose it for untracked sub-items), pass → add +
  register sub-items/owners; array items, loose sub-items and root
  elements registered; fallback route registers own elements — all
  for a non-global node, only elements [3] and [6] for the global
  node (decomp body lines with m_a0[3] / m_a0[6] verified) — port
  refresh_light_membership matches every element incl. the fallback.
  PASS.
- **00ae4190 (refresh gate)** — canon trace: gate f_f4 (point) &&
  f_fc (cached) && !f_ec (shadow-enabled); detached data flag →
  detach + return; cached-position test against data position &&
  state != 0xff → re-cache (SetTripleInts) + rebuild (FUN_00b5d300).
  Port refresh_light_if_moved matches every element. PASS.
- **00ae5ca0 (add_shadow_light)** — canon trace: scan for an entry
  whose lightData == the new entry's lightData → copy the new entry's
  +0xFC cached flag onto it, rebuild it (FUN_00b5d300), return it;
  else append, create + assign a shadow texture when cast-shadows
  (either texture-manager branch yields an assigned texture), rebuild
  the new entry, return null. Port matches every element (dedupe on
  light-data identity via Rc::ptr_eq, cached-flag copy, rebuild,
  return values); the two canon texture-creation branches are
  represented by the port's single create_rendered_texture, as in
  already-flipped texture rows. PASS.
- **00b20030 (set_shadow_enabled)** — canon trace: bShadows =
  (!flagEC || enable) && renderer_level >= 3 ? (global shadow flag
  bit 0x10) : 0; if !bShadows and a shadow texture exists →
  RemoveRenderedTexture + clear; flagEC = enable. Port
  set_shadow_enabled matches every element (global flag arrives as
  the shadows_globally_enabled input; the AutoMemContextFixed(0x20)
  prologue is memory-context representation). PASS.

### MISMATCH (8) — exact corrections the evidence proves

- **005e4fb0 (remove_at)** — resize path only. Canon (trace + decomp
  FUN_00b5ade0, copy helper FUN_00cb9930 = raw element copy, binary
  @0xcb9930): second copy is (new+index ← data+index+1, **count − 1**
  elements). Port copies only tail_count = count − 1 − index valid
  elements and zero-fills the rest of the new buffer. Correction:
  copy count − 1 elements in the resize path's second copy (canon
  thereby also copies the stale slots at data[count .. index+count−1]
  into the new buffer beyond the new count). All other elements
  (thresholds, new capacity, non-resize path) match.
- **00ae1d60 (CalculateLightingAtPoint)** — two elements. (1) Source
  entry: canon reads the entry at **this+0xe0** unconditionally
  (binary @0xae1dce: eax = [ecx+0xe0]; light = [eax+0xf8]; ambient at
  light+0xc8) — +0xe0 is the sun/default entry that the ctor wraps
  with the default light (binary ctor @0xae5413 + wrap @0xae5419) and
  that set_sun_light replaces. The port reads its separate
  `ambient_light` field, which no port code ever wraps a light into,
  so the port always outputs black where canon outputs the +0xe0
  entry's colours. Correction: read the entry the port's
  set_sun_light writes (its directional_light field). (2) Null path:
  canon dereferences the entry's light with no null check; the port's
  black fallback on an unset light is a behaviour difference on that
  path (same adjudication class as the TESOBJREFR 008f9cf0 overrule).
  The aggregation loop itself is element-exact.
- **00ae1eb0 (weighted lighting)** — two elements. (1) Per-light
  Evaluate is NOT the attenuation core: binary body @0xb1e0c0 (the
  call target from @0xae1f22) early-outs on light == ignore, entry
  +0xec shadow-enabled, AND light flags +0x30 bit 0 (detached);
  computes the point attenuation (1 − clamp01(dist/radius)² via the
  +0xe0 radius) and then a direction factor: dot of the light's
  negated direction with unit(target − position), clamped to [0,1]
  against the binary doubles at 0xdb38a8 / 0xdb38b0. The port's
  evaluate_light_weighted ignores target and flags entirely and
  reuses compute_light_attenuation (no detached check, no direction
  factor, ignore = None). Correction: implement Evaluate per
  @0xb1e0c0. (2) The ambient/diffuse source has the same +0xe0-entry
  defect as 00ae1d60 (port reads its never-populated ambient_light
  field). The aggregation around Evaluate is element-exact.
- **00ae3600 (shadow-light reorder)** — the sort range: canon reads
  the global at 0x1067b74 (decomp DAT_011ad834), binary-stored value
  **1.0f**. The port defaults its shadow_sort_range field to 0.0 and
  nothing ever writes it, so every `fade_distance < range` comparison
  differs. Correction: default the range to 1.0f. Every other element
  of the row was element-exact in S2-V.
- **00ae2ff0 (light stats)** — output format: canon (binary helpers
  @0x847ce0 / @0x847d30) formats "%s = %hu" and "%s = %d" — the lines
  are "light count = N" / "shadow light count = N". The port formats
  "light count: {}" / "shadow light count: {}". Correction: use the
  " = " separator (the port's u16 / i32 argument widths already match
  %hu / %d). All counting elements match.
- **00ae4330 (collect_and_apply_lights)** — the non-bound branch:
  canon (trace) passes the caller's list argument (apList) into both
  callees — FUN_00b5b260 (predicate-geometry) and FUN_00b5c490
  (otherwise) reinterpret that same list. The port passes an empty
  scene list (`&[]`) in both branches. Correction: forward the
  caller's list to apply_shader_lights_to_geometry /
  check_bound_and_children_via_shader instead of an empty list. (The
  bound branch's TestBound/Accum calls match the trace's call shape;
  their internals are the callees' own rows.)
- **00b1fe60 (light_affects_bound)** — the always-affects kind: canon
  (binary @0xb1fe7b) compares the light's RTTI against **0x108f468 =
  NiDirectionalLight**. The port returns true for LightKind::Ambient.
  Correction: the always-affects kind is Directional, not Ambient.
  All other elements (default-light substitution, offset delta,
  length − radius·scale < light radius) match.
- **00b20120 (wrap_light)** — the +0xf5 kind flag: canon (binary
  @0xb201e0) compares against **0x1090974 = NiAmbientLight**. The port
  sets its is_directional_light from kind == Directional. Correction:
  the +0xf5 flag is IsKindOf(NiAmbientLight). The +0xf4 flag IS
  NiPointLight (0x108f498) as the port has it, and the cached-position
  copy / attenuation-1.0 elements match.

### UNPROVEN (2) — exactly what evidence is missing

- **00ae50f0 (ctor)** and **00ae1460 (sun assignment)** — one shared
  element: the default light colour. Canon reads a NiColor global
  (decomp DAT_011f4998; in the binary the ctor @0xae5384 and the sun
  fallback @0xae14ff both read the 3-float global at **0x108f450**).
  That address is in .data's BSS span (above the raw-data end
  0x106c800), so the file carries no value; the binary contains no
  direct store, lea, or mov-this reference to it (searched: store
  opcodes, push, lea, mov ecx patterns — only reads), so its dynamic
  initializer is table-driven and was not isolated by this audit.
  Missing evidence: **the runtime value the dynamic initializer
  writes to 0x108f450** (the port's [1,1,1] is neither proven nor
  disproven). Every other element of both rows was element-exact in
  S2-V (ctor) / the trace (sun assignment). A runtime memory read of
  the live process, or isolation of the table-driven initializer,
  settles both rows at once.

## Naming grep

`FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2` over the audited port file
(shadow_scene.rs, 2,727 lines at 88fa58e): **ZERO hits** — no row is
affected by the naming rule.

## Build/test evidence statement

Build/test evidence at the SAME HEAD is **already on record** — no new
PC batch is needed for the PASS list: S2-BATCH-4 (PC, w25 @ 88fa58e)
records `cargo check -p fo3_render` exit 0 and `cargo test -p
fo3_render` exit 0, **42 passed / 0 failed / 1 ignored** (STEP2-STATUS
Per-file entry for S2-BATCH-4; S2-BATCH-4-STATUS.md; restated in
S2-RR-SHADOWSCENE-STATUS.md "Notes for the coordinator"). The 11 PASS
rows above are therefore eligible for coordinator bookkeeping flips.

## Exact PASS list (11)

00ae1630, 00ae2550, 005fca80, 00ae2330, 00ae2490, 00ae32a0,
00ae3520, 00ae3ab0, 00ae4190, 00ae5ca0, 00b20030

- S2-RA-SHADOWSCENE-FULL done (VM, read-only; no flips by this lane).
