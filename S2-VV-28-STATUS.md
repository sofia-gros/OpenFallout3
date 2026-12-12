# S2-VV-28 STATUS — nipsysfieldmodifier.cpp verification (ledger-G072)

Lane: VV-28 (fresh-eyes verification, step 2 phase ②). Date: 2026-12-07.
File: src/gamebryo2.2/corelibs/niparticle/nipsysfieldmodifier.cpp
Queue: 4 rows (関数がない未実装): 00ad18c0, 00ad1980, 00ad1a50, 00ad1b10.
Out of scope: 00896ab0 (現代化層, Destroy), 008d0ef0 (合格, RTTI name accessor).

## Evidence chain
- Ledger: audit/chunks/ledger-G072.tsv lines 425–428.
- Canon source read in full: f3_decomp/.../niparticle/nipsysfieldmodifier.cpp
  (598 lines), plus base-class bodies in nipsysmodifier.cpp (IsEqual
  0x00c31830, SaveBinary 0x00c31950, GetViewerStrings 0x00c319e0), the base
  LoadBinary trace recorded in ledger-G073 row 00ac4240, and the viewer-string
  format helpers in nimain/niviewerstrings.cpp (0x00a7d330 "--- %s ---",
  0x00a7d5e0 "%s = %s", 0x00a7d550 "%s = %g", 0x00a7d370 "%s = true/false").
- Census: CENSUS-MASTER.tsv marks all 4 rows "drafted" pointing at
  step2-scratch-claude-fleet-b016/rows.json — that file is only a ledger
  working set (no code). TREESCAN.tsv / TREESCAN2.tsv say not_found;
  treescan_unknowns.tsv flags them record_claims_draft_but_scan_not_found.
  => census "drafted" label is a FALSE POSITIVE; no real draft code exists.
- Tree search: b057 (fo3_gamebryo_core) and integrate trees contain only the
  NiPSysFieldModifier RTTI object (rtti_objects.rs), no function bodies.
  fo3_nif has no NiPSysFieldModifier block; fo3_render maps it to NoOp.
- Conclusion: all 4 rows are implemented-from-canon work => class (b) at best.

## Clone
- vm-drafts/vv-28/repo — git clone --local of vm-drafts/b057 @ 4cafbd4,
  origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git,
  identity sofia-gros <sofiagros4@gmail.com>. NEVER pushed.

## Canon layout (offsets, from canon structs; object size 0x30 = 48)
Base particle modifier: name handle +0x08, order +0x0c, target +0x10,
active byte +0x14. Derived: field object +0x18, magnitude +0x1c,
attenuation +0x20, use-max-distance flag +0x24, max distance +0x28,
max-distance-squared +0x2c (derived value, set only by LoadBinary).

## Implementation
New module crates/fo3_gamebryo_core/src/psys_field_modifier.rs (registered
in lib.rs), modelled on the tree's established stream-state patterns
(geometry.rs StreamState/SaveStreamState, in-order save event log).

## Per-row verdicts (element-v1, canon body vs port)

### (a) matched as drafted — NONE
The census "drafted" labels were mention-matching false positives; no draft
code existed for any of the 4 rows (see evidence chain).

### (b) fixed/implemented by this lane (NOT flip-ready; independent re-audit required)

- 00ad18c0 IsEqual — `ParticleFieldModifierState::is_equal_to`.
  Canon elements: base IsEqual first (same-type check, name @+8, order
  @+0xc, active @+0x14, short-circuit &&, target NOT compared); then field
  object null-symmetry (either side null => false) and, when both present,
  the field object's own IsEqual call; then magnitude / attenuation /
  use-max-distance flag / max distance compared in that order with
  short-circuit != => false; else true. Port reproduces every element in
  order. The cached squared distance @+0x2c is NOT compared (canon does
  not compare it) — covered by a dedicated test. Caveat for re-audit: the
  field object's own equality body belongs to the field object's class
  (outside this file); the port delegates to FieldObjectState::is_equal_to
  (name comparison) at exactly the canon call position.
- 00ad1980 LoadBinary — `ParticleFieldModifierState::load_binary`.
  Canon elements: base load (object-level base load; name via fixed string
  if version < 0x14010001 else string-table entry; order u32; stream-state
  reset; active byte, active = byte != 0; target NOT read — resolved by
  the link step), then a second stream-state reset, then magnitude (4 B),
  attenuation (4 B), flag byte -> use-max-distance = (flag != 0), max
  distance (4 B), and max_distance_squared = max_distance * max_distance.
  Port reproduces every element in order, including both resets and the
  per-read byte-count accumulation. Field object is NOT read (link step),
  matching canon.
- 00ad1a50 SaveBinary — `ParticleFieldModifierState::save_binary`.
  Canon elements: base save (object-level base save; name object link;
  order u32; target link; active as one byte), then field-object link ID,
  magnitude f32, attenuation f32, use-max-distance converted to an
  unsigned char and written as one byte, max distance f32. Squared
  distance is NOT saved. Port reproduces every element in order (verified
  against the ordered save-event log in tests).
- 00ad1b10 GetViewerStrings — `ParticleFieldModifierState::get_viewer_strings`.
  Canon elements: base call first, then in order: class heading
  "--- NiPSysFieldModifier ---" (the "--- %s ---" formatter over the class
  name string), "Field Object = <field object name>" or
  "Field Object = None" when absent ("%s = %s"), "Magnitude = %g",
  "Attenuation = %g", "Use Max Distance = true/false", "Max Distance = %g"
  (formats taken from the canon format helpers in niviewerstrings.cpp).
  Port reproduces every derived element in order. Caveat for re-audit:
  the base call's own two data entries (name / order) use label literals
  stored in binary data strings that do not appear in any canon source
  text; the port's base entries use the member names m_kName / m_uiOrder.
  That sub-element of the BASE function (a different file's row) is
  unverifiable from canon text and is flagged here, not hidden.

### (c) named holds — NONE

## Scoped tests
cargo test --offline -p fo3_gamebryo_core psys_field_modifier, under
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR (deleted after the run):
**5 passed; 0 failed** (1039 other tests filtered out).
Tests: load order + squared-distance cache + both stream-state resets +
byte count (22) + field object untouched by load; old-version fixed-string
branch + zero flags; save event sequence (10 events, exact order); IsEqual
(base-first, field-object null symmetry, field-object inequality, each of
the 4 compared values, squared distance NOT compared); viewer strings
exact 9-entry sequence + None/false variants.

## Commit
Clone: ~/workspace/openfallout3/vm-drafts/vv-28/repo
Commit: 60ad09b (on top of b057 @ 4cafbd4). Never pushed.
