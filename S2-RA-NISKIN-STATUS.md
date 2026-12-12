# S2-RA-NISKIN — re-audit of commit ee9355a for canon row 0x0084ba30 (NiGeometry::GetViewerStrings)

Lane: S2-RA-NISKIN (VM, READ-ONLY — no code/ledger edits). Date: 2026-12-06.
Subject: commit ee9355acdd1849dedcb0ccca750f4264b92667a8 on branch port/s2-w73
(PC worktree A:\Project\openfo3-s2-w73), base b373511. Files: geometry.rs, lib.rs (+115/-0).
Ledger row: audit/chunks/ledger-G067.tsv:389 — 0084ba30, nigeometry.cpp,
ViewerGeometry GetViewerStrings (base call + GeomData + shader + skin partitions);
the held element is inside the base call (NiAVObject viewer 0x827590 property walk).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-niskin/ (capx.py, dis_all.txt, diff.txt,
blob-verified geometry.rs / lib.rs / scene_graph.rs).

## VERDICT: PASS — row 0x0084ba30

## Binary verification (this lane, own disassembly; exe MD5 cca1519163124089e768cfe336c416a5 ✓)

- Row body 0x84ba30: call base 0x827590 first; heading via 0x847b50 over [0x108f4d4];
  "GeomData" [this+0xb8] via 0x847e20; shader gated on [this+0xc0]≠0, vtable+8 GetRTTI →
  record+0, via 0x847e70; skin partitions after. Matches the ledger trace exactly.
- Base viewer property walk 0x82793c–0x8279d1 (disassembled this lane):
  0x82793c `cmp dword [edi+0x2c],0` / `je 0x8279dc` (count gate); ebp=[edi+0x24] head,
  null-checked; loop 0x827952: elem=[node+8]; eax=[elem] (vtable); edx=[eax+8] (GetRTTI);
  next=[node+0] saved before the call; ecx=elem, call edx; eax=[eax] (record+0 = name);
  push elem (value); push eax (label); call 0x847e20; formatted string appended
  (grow 0x555790 / store pattern); 0x8279c9 `test ebp,ebp; jne 0x827952`.
- Formatter 0x847e20 disassembled: pushes 0xe23604 as the format — and the string at
  0xe23604 read from the exe bytes this lane is exactly `"%s = %p"`. So each element
  renders `"{RTTI name} = {element's own pointer}"`.
- Position: the entry appended immediately before the gate is "SelUpdatePropControllers"
  (label 0xe20c48, read this lane; formatter call at 0x827904, append completes 0x827937);
  immediately after the loop, at 0x8279dc–0x8279e9, the collision entry reads [edi+0x1c],
  pushes label 0xe20c34 = "m_spCollisionObject" (read this lane) and calls 0x847e20.
  The property lines sit exactly between those two entries in canon.

## Canon RTTI record for NiProperty (from the binary's RTTI registration code)

Records are runtime-constructed by registrar thunks calling 0x7bb010(record, name, parent):
- 0xcffda0: record 0x108ed90, name ptr 0xe20924 = "NiProperty", parent record 0x108ec84.
- Record 0x108ec84's registrar passes name ptr 0xe20868 = "NiObjectNET", parent 0x108ed88.
- 0xcffd80: record 0x108ed88, name ptr 0xe20918 = "NiObject", parent 0 (push 0).
Canon chain: NiProperty → NiObjectNET → NiObject → none. (Subclasses exist in canon —
e.g. record 0x108ed9c "NiAlphaProperty" with parent = the NiProperty record — see the
model question below.)

## Port diff verification

- git ls-tree at ee9355a: geometry.rs blob 1ed00c91b6e2216aba5aad3398d2ed240a37b722,
  lib.rs blob 853cd8aff40b11e672036c7bc18401ebcbc366dd. Files fetched via scp and
  `git hash-object` locally reproduce BOTH SHA-1s exactly — the audited text is the
  committed text.
- Diff shape: 115 insertions, 0 deletions (verified: zero `-` content lines). Hunks =
  Property.rtti field (3 lines), the viewer loop (7), PROPERTY_RUNTIME_TYPE (6),
  4 tests (99). Nothing else.

## Element comparison (held element)

| Element | Canon (binary) | Port (ee9355a) | Verdict |
|---|---|---|---|
| Count gate | [this+0x2c]≠0 else no lines | iterate `self.properties`; empty Vec → zero pushes | MATCH (well-formed states: count == Vec length) |
| Order | head→tail node walk | Vec order | MATCH |
| Name | element's dynamic GetRTTI (vtable+8) record+0 | `property.rtti.name` (per-element &'static record) | MATCH within the port's model (below) |
| %p value | element's own pointer, pushed by value | `Rc::as_ptr(property)` — the element allocation's own address | MATCH |
| %p format | "%s = %p" via 0x847e20 | `"{} = {}"` with `format_pointer` = `{:08X}` — the identical helper used by this function's "this" (geometry.rs:664), collision (738) and GeomData (1302) entries | MATCH (same convention byte-for-byte as the function's other %p entries) |
| Position | after SelUpdatePropControllers, before m_spCollisionObject | loop inserted between the SelUpdatePropControllers push and the collision push in `append_viewer_strings` (blob-verified lines 725–741) | MATCH |
| Row's other entries | heading / GeomData / shader / skin partitions + rest of base output | untouched by this diff (additive only) | MATCH |

## Key model question — can a port Property ever be a subclass instance?

**No — within the port's model at ee9355a there is no subclass differentiation for
geometry::Property anywhere, so the base NiProperty record is the faithful
representation.** Evidence (own grep at ee9355a, repo-wide via git grep on the PC +
blob-verified files):
- geometry::Property struct-literal construction sites repo-wide: ZERO outside the
  4 new tests (geometry.rs:1449/1473/1477/1510), which all set
  `rtti: &crate::PROPERTY_RUNTIME_TYPE`. FIN2's zero-site census re-verified.
- `PROPERTY_RUNTIME_TYPE` is the only record ever assigned to a Property's rtti;
  no per-type record table, no subclass enum, no other rtti assignment exists.
- The only consumers of AvObjectState.properties (Vec<Rc<Property>>, geometry.rs:568)
  are copy_property_list (Rc-clone, unchanged) and update_properties_downward_pass
  (slots by property_type ≤ 7 — the GetType model; canon keeps GetType at vtable+0x8c
  distinct from GetRTTI at +0x8, so the tag is not a name source in canon either).
- The other property-flavoured types are separate models that never convert into
  geometry::Property: scene_graph::SceneProperty (id-indexed arena, its own viewer
  line "Property {} = {}" in a different function) and texturing_property::
  NiTexturingProperty (standalone struct). No push into AvObjectState.properties
  exists outside the new tests.
- Therefore no port state exists in which an element of this list carries a dynamic
  class other than the one its rtti field records, and the only record the model can
  currently produce is the base record — exactly canon's behaviour for a list whose
  elements are all base-class instances. If a future lane introduces a subclass
  construction site, it must set that site's rtti field; the wiring (per-element
  field, read at render time) already covers that case by construction.

## PROPERTY_RUNTIME_TYPE vs canon

Port (lib.rs:222): name "NiProperty", parent Some(&OBJECT_NET_RUNTIME_TYPE);
OBJECT_NET_RUNTIME_TYPE = "NiObjectNET" parent OBJECT_RUNTIME_TYPE = "NiObject"
parent None. Identical to the canon chain proven above (NiProperty → NiObjectNET →
NiObject → none). MATCH.

## Tests

The 4 new tests pin exactly the canon classes: empty list → no "NiProperty =" line
(count-gate class); same Rc twice → two identical lines (same pointer repeated);
two distinct same-class Rc's → two lines with the two distinct Rc::as_ptr values and
assert_ne; position test asserts controller index < property index < collision index.
Expectations are canon-derived (name from the record, pointer = element's own Rc
address under {:08X}). FIN2 reports 433 passed / 0 failed (429 baseline + 4); this
read-only lane did not re-run the suite — the count arithmetic and test bodies were
verified from the blob-verified source.

## Naming / collateral

- Naming grep over the full diff for FUN_/DAT_/Cls_/GlobalObjectO2/??: ZERO hits.
- Diff is purely additive (field + loop + static + tests); the flipped Copy
  (copy_to/copy_property_list) and UpdateProperties (update_properties_downward_pass)
  code paths are byte-untouched, so their behaviour is unchanged.

## Status: COMPLETE — PASS for row 0x0084ba30.
