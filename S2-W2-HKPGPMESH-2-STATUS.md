# S2-W2-HKPGPMESH-2 lane status — FINAL

Worktree: A:\Project\openfo3-s2-w24 (branch port/s2-w24).
Commits (local only, no push): **fe48607** (hull family) and
**bb72c17** (cutting family) on top of bce9e9b. NO builds/tests in
this lane (coordinator verification queue — the 12 new rows join the
HKPGPMESH verification entry). Static review only; SHA-256 of the
transferred geometry_mesh.rs verified on the PC for both commits.
The 22 arbitration rows were NOT touched; the 17 rows of the first
lane were NOT re-done.

Canon file: src/havok/common/internal/geometryprocessing/mesh/
hkgpmesh.cpp (f3_decomp bodies in
~/workspace/openfallout3/step2-scratch-hkgpmesh/bodies/).

## Constants resolution — RESOLVED (binary evidence chain)
- Global vector at VA 0x01267e30 (rows 00e11a60 / 00e157f0 /
  00e191a0): the workspace Fallout3.exe (v1.7.0.3, imagebase
  0x400000) contains NO raw bytes and NO code reference for this
  address — it is an uninitialized (BSS) slot beyond every section's
  raw data, hence zero at runtime. Corroboration inside f3_decomp:
  hkaabbtreequeryutils.cpp:688 annotates it "zero vector (bss)" and
  hkaragdollinstance.cpp:868 binds it to a variable named `zero`.
  Value used: (0,0,0,0), named ZERO_VECTOR in the port.
- Row 00e22320 constants: VA 0x010c7160 lies in .data's BSS tail
  (RVA 0xCC7160, beyond .data raw end RVA 0xC6C800, within virtual
  size) = zero vector; hkgpmesh.cpp's own decomp annotation (line
  4014) calls it "constant vector (zero)" and the body uses it as the
  negation base (_mm_sub_ss(zero, dist)). VA 0x010c8440 (also .data
  BSS) is annotated in the same place (line 4015) as the
  point-in-triangle tolerance -FLT_EPSILON; FLT_EPSILON also appears
  literally in the body as the d*d threshold. Values used:
  0.0 base and -f32::EPSILON. No invented values.
- Bonus (cutting family): the edge-split product threshold in
  00e1bd30 (extern double at VA 0x01012060) maps to .data raw bytes
  00*8 in the workspace exe = 0.0; decomp cross-uses of the same
  address (alpha clamps) are consistent with 0.0. Port condition is
  a*b < 0.0.

## Implemented this lane: 12 rows (29/155 total now)
Hull-construction family (commit fe48607), all appended to
crates/fo3_physics/src/geometry_mesh.rs:
- 00e13750 BuildHull (builder + option flags as seams; status != 3
  discards the builder and returns false)
- 00e12960 connectivity flood-fill component count (visit tags,
  packed-link stack walk, (9>>2k)&3 / (18>>2k)&3 index maps)
- 00e12bc0 vertex replacement (collect from/to triangles with
  duplicates, bind matching naked edge pairs, vertex removal as a
  callback seam — the vertex-list remove body is not a row here)
- 00e126c0 geometry export (vertex map in list order, base index,
  -1 for missing vertices, material copy, optional winding flip)
- 00e18ed0 edge split (naked and linked cases; new triangles are
  pool clones inserted at the face-list tail in the port — canon
  pool allocation; corners/bind order verbatim; plane recompute as
  callback seam in canon order)
- 00e155b0 descriptor cover check (triangle/edge/vertex descriptor
  face collection, then per-descriptor membership, returns 1/0)
- 00e11a60 node-vector reset (zero-vector assignment + hit-normal
  recompute per list node; assumes the node's stored vector at word
  offset 8 is the field the hit-normal routine writes — the two
  decomp layouts agree on the node being the routine's argument)
- 00e157f0 builder state reset (release seam, zero vector, two item
  lists cleared, two flags cleared)
- 00e191a0 spawned split object (pool push with -1/-1 markers as a
  callback seam, zero-vector + position assignment, split callback)
- 00e22320 ray cast against one triangle body (epsilon threshold,
  Dot4xyz1 distance, t=(0-dist)/d, point-in-triangle as an injected
  seam with -FLT_EPSILON tolerance — that routine is another file)
- 00e17f40 edge-collapse simplification (repeat-until-stable passes;
  fan context / fan walk / finish / release / tag kept as seams —
  the fan walk and finish bodies are not rows of this file;
  mark-count common==2 test and RemoveEdge call verbatim)
Mesh-cutting family (commit bb72c17):
- 00e1bd30 plane cut, including its in-file helpers implemented from
  the extracts bundled with 00e1b820: vertex classification
  (distance = dot3 + plane w, summed y+x/z/w, zeroed when square <=
  tolerance; code 1/2/3), edge master test (start position
  lexicographic compare <= end, or naked), unlink and side-separate
  helpers. Cloned triangles are inserted at the HEAD of the face
  list, matching the canon pool allocation, so a pass never revisits
  a triangle it just created. Repair (00e14a90), subobject release
  and link resolution are callback seams (00e14a90 is itself a
  remainder row of the repair family).

## Remainder: 104 rows NOT implemented (116 − 12), itemized
Precise list = the first lane's 116 minus this lane's 12
(verified programmatically, count and set exact):
00e11a90, 00e11e10, 00e120e0, 00e121c0, 00e12260, 00e12360,
00e124d0, 00e12890, 00e13210, 00e13660, 00e136c0, 00e13870,
00e13b00, 00e13fa0, 00e14160, 00e142d0, 00e144d0, 00e14620,
00e14a90, 00e14bd0, 00e14d10, 00e14fa0, 00e14fe0, 00e15020,
00e150e0, 00e15220, 00e153f0, 00e15830, 00e15e50, 00e160f0,
00e16e50, 00e17010, 00e175b0, 00e17b00, 00e18a50, 00e1a7a0,
00e1aec0, 00e1b750, 00e1b820, 00e1ce10, 00e1d900, 00e1d960,
00e1de00, 00e1f360, 00e1f4e0, 00e21100, 00e21dd0, 00e21e00,
00e21e30, 00e21e60, 00e21fc0, 00e22050, 00e22270, 00e22480,
00e224d0, 00e22580, 00e22640, 00e226b0, 00e227f0, 00e22a50,
00e22c80, 00e22ca0, 00e22d80, 00e22de0, 00e22f20, 00e22f90,
00e23530, 00e235d0, 00e23670, 00e23710, 00e237b0, 00e23800,
00e23900, 00e239c0, 00e23a10, 00e23b50, 00e23bb0, 00e23d70,
00e23df0, 00e24200, 00e24650, 00e247a0, 00e247c0, 00e24850,
00e248b0, 00e24aa0, 00e24b70, 00e24de0, 00e24f70, 00e24fa0,
00e25570, 00e25ba0, 00e25cd0, 00e25f00, 00e25fb0, 00e26010,
00e27400, 00e27450, 00e275d0, 00e27850, 00e27ae0, 00e27b50,
00e27c90, 00e27df0.
(Count check: 104. Families left for follow-up lanes: mesh repair
00e14a90/00e14bd0/00e14d10/00e13b00, split-hull 00e1aec0, part
splitting 00e1b820, merge 00e1d900/00e1d960/00e1ce10, fill-holes
00e1f4e0, triangulation/constraint 00e24200/00e24650/00e248b0/
00e24aa0/00e26010/00e27ae0, broadphase/collide 00e160f0/00e144d0/
00e14620, plus the many small query/utility rows.)
Note: 00e224d0 remains a one-line threshold wrapper over an
external Evaluate routine; 00e1b750 is a constructor body.
