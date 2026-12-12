# S2-RA-NIGEOMETRYDATA-R scoped re-audit — PASS

Lane: S2-RA-NIGEOMETRYDATA-R (VM re-audit only, new protocol; no
builds/tests run in this lane). Scope: ONLY the elements changed by
FIX1 commit **796eb30** on 353ce70, worktree A:\Project\openfo3-s2-w28
(port/s2-w28), files crates/fo3_gamebryo_core/src/geometry_data.rs +
texturing_property.rs. Canon: f3_decomp PRIMARY
(nigeometrydata.cpp / nitexturingproperty.cpp + _decls.h), binary
arbitrates. Fix diff read from the PC worktree read-only and saved to
step2-scratch-ra-nigeometrydata-r/fix-diff.txt; it is exactly the
4 scoped items (24 insertions / 17 deletions, 2 files).

## Per-item verdicts

1. **GetSizeInBytes (008312c0) — PASS.** Canon body (decomp
   nigeometrydata.cpp, FUN_00a66f90 @f3 0x008312c0): vertex term only
   when `m_pkVertex != 0` (`total = vertices*3`, doubled twice), else
   `total = 0`; normal/color/texture terms keep their own pointer
   conditions. Port `get_size_in_bytes` now starts `total = 0` and
   computes the vertex term only under `self.vertices.is_some()`,
   which is the port's exact model of `m_pkVertex != 0`; the other
   terms are unchanged and were already conditional.
   NOTE on the dispatch brief: it described this item's condition as
   `normals.is_some() || tangents.is_some()`. That is NOT what the
   fix contains and NOT what canon requires — the port has no
   tangents field at all, and the implemented condition is
   `vertices.is_some()`, matching canon exactly. The brief's wording
   is recorded as a brief error, not a code divergence.

2. **IsGeometryDataStreamable (00831680) — PASS.** Canon body (decomp
   nigeometrydata.cpp `IsGeometryDataStreamable`, @fnv 0x00a67360):
   dynamic early-out returns false; the packed branch only releases
   (write) or size-queries (read); then `m_bBoundDirty = bWrite;
   m_bIsDynamic = true; return true` executes for every non-dynamic
   object. Port now performs the packed release/size-query inside the
   packed branch only, then assigns `bound_dirty = write` and
   `is_dynamic = true` unconditionally, in canon order, before
   returning true. Exact.

3. **Value ctor (00831e50) — PASS.** Canon value ctor (decomp
   nigeometrydata.cpp, @fnv 0x00a67b20): init list ends
   `locked(false), writeLocked(false), saveVertices(true)`, with
   saveVertices at the field offset the default ctor names
   vertices-dirty. Port `from_arrays` now sets
   `vertices_dirty: true` in its struct literal. Exact.

4. **E0277 / Rc-in-static fix — PASS, no observable behaviour change.**
   Fix: `default_property()` / `global_texturing_object()` construct a
   fresh `NiTexturingProperty::new()` per call and return it by value;
   the `OnceLock` static and its import are removed.
   Fix lane's evidence CHECKED independently by this lane: a full-tree
   grep of the f3_decomp sources for `ms_pDefaultProperty` returns
   exactly two hits — the declaration
   (nitexturingproperty_decls.h:261, `static NiPointer<NiTexturingProperty>`)
   and the single assignment in `InitializePoint3`
   (nitexturingproperty.cpp:143, `ms_pDefaultProperty = new NiTexturingProperty`,
   the plain default ctor). Canon never reads it elsewhere, never
   mutates it, never attaches a texture source, and never
   identity-compares it; its entire observable content is the plain
   default ctor's values, which `NiTexturingProperty::new()` reproduces
   (audited 35/35 in S2-V-NIGEOMETRYDATA). Port-side callers verified
   by `git grep` over crates/: only the name-initialization function
   (result discarded, mirroring canon's write-once assignment) and
   `global_texturing_object()` itself — the return-type change is
   contained to this module. Per-call construction is observably
   identical for every behaviour canon exercises.

## Naming

Clean: zero FUN_ / DAT_ / Cls_ / address-form identifiers in the fix
diff's added lines (code and comments).

## Verdict

**PASS** — all 4 FIX1 changes element-exact vs canon. No builds/tests
run in this lane (new protocol); the row flip rests on this scoped
element PASS plus the coordinator's batch build/test of
fo3_gamebryo_core for the 796eb30 stack.
