# S2-W2-NIGEOMETRYDATA-FIX1 status — COMPLETE

Lane: S2-W2-NIGEOMETRYDATA-FIX1. Worktree A:\Project\openfo3-s2-w28
(port/s2-w28). Commit: **796eb30** (local only, no push), stacked on
353ce70, tree clean after commit. Files changed:
crates/fo3_gamebryo_core/src/geometry_data.rs and
crates/fo3_gamebryo_core/src/texturing_property.rs only
(24 insertions, 17 deletions). No builds/tests run in this lane (per
brief); the S2-V-NIGEOMETRYDATA re-run verifies the changed functions
+ build. Disk pre-check: A: 122.8 GB / C: 35.1 GB free (both ≥ 30 GB
floor). Scratch copies in step2-scratch-nigeometrydata-fix1/ were
SHA-256-verified identical to the PC files after transfer
(geometry_data.rs 4dd3669b…, texturing_property.rs 4004a5a4…), and the
PC `git diff` before commit matched the intended diff exactly.

Each item was verified against its f3_decomp canon body FIRST
(nigeometrydata.cpp / nitexturingproperty.cpp +
nitexturingproperty_decls.h), ledger traces as check.

## Per-item disposition

1. **GetSizeInBytes (008312c0) — FIXED.** Canon body
   (nigeometrydata.cpp, the size function at that address): the vertex
   term is conditional — `if (m_pkVertex != 0) { total = vertices*3,
   doubled twice } else total = 0`; the normal/color/texture terms
   keep their own pointer conditions. Port `get_size_in_bytes` now
   starts from `total = 0` and computes the vertex term only when
   `self.vertices.is_some()`; the other terms were already conditional
   and are unchanged. Doc comment updated to state the condition.

2. **IsGeometryDataStreamable (00831680) — FIXED.** Canon body
   (nigeometrydata.cpp `IsGeometryDataStreamable`): after the
   packed-additional-data branch, `m_bBoundDirty = bWrite;
   m_bIsDynamic = true; return true` executes for every non-dynamic
   object. Port `is_geometry_data_streamable` now performs the packed
   release/size-query inside the packed branch only, then assigns
   `bound_dirty = write` and `is_dynamic = true` unconditionally
   before returning true. The dynamic early-out (return false) is
   unchanged.

3. **Value ctor (00831e50) — FIXED.** Canon value ctor
   (nigeometrydata.cpp, `@fnv 0x00a67b20`): the init list ends
   `locked(false), writeLocked(false), saveVertices(true)`, and
   saveVertices sits at the same field offset the default ctor names
   vertices-dirty — so a value-constructed object carries
   vertices-dirty = true. Port `from_arrays` now sets
   `vertices_dirty: true` in its struct literal (previously fell
   through to the Default value false). Doc comment updated.

4. **E0277 (OnceLock default property) — FIXED, per-call
   construction.** Canon: the default texturing property is a single
   shared ref-counted instance (`static NiPointer<NiTexturingProperty>`
   in nitexturingproperty_decls.h), assigned once in the
   initialization function (`new NiTexturingProperty`, the plain
   default ctor — no base map, no maps, no texture sources) and
   exposed through the global accessor. A full-tree search of the
   decomp sources found no other read or mutation of that instance:
   canon never mutates it, never attaches a texture source to it, and
   never relies on callers observing shared mutation through it.
   Its entire observable content is the default ctor's plain values
   (apply mode modulate, empty name, no maps, no shader maps, zeroed
   bump parameters, base apply result true) — exactly what the port's
   `NiTexturingProperty::new()` produces, with an empty map array, so
   no `Rc<RefCell<TextureSource>>` is ever present in the default
   instance.
   Decision: `default_property()` and `global_texturing_object()` now
   construct a fresh `NiTexturingProperty::new()` on each call and
   return it by value, with identical values; the `OnceLock` static
   and its import are removed. This preserves every value and
   behaviour canon exercises. The alternative — switching the shared
   texture handle (and with it the whole property type) to an
   Arc-based Send/Sync form — was rejected: canon's sharing semantics
   for this object do not require shared mutation (the instance is
   write-once at initialization and read-only thereafter, and its
   maps are empty), so an Arc conversion would change unrelated
   code for no canon requirement. The only in-worktree callers are
   the two functions themselves and the name-initialization function
   (verified by `git grep` over crates/), so the return-type change
   is contained to this module. Values and public behaviour of
   `NiTexturingProperty` itself are untouched.

## Naming / scope

No decompiler identifiers in added lines; nothing else changed
(diff reviewed line-by-line against the brief before commit).

## Next

S2-V-NIGEOMETRYDATA re-run: re-audit scoped to the four changed
functions + cargo check/test of fo3_gamebryo_core.
