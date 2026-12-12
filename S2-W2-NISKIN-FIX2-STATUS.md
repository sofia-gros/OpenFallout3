# S2-W2-NISKIN-FIX2 STATUS — implementation (fix) lane for the 10 MISMATCH rows of S2-RA-NISKIN-FULL

Lane: S2-W2-NISKIN-FIX2. Code only — NO builds/tests run in this lane
(verification is the coordinator's pipeline: scoped re-audit -> VM check
-> PC batch).

OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and tests
on this project's own worktrees (A:\Project\OpenFallout3,
A:\Project\openfo3-* trees) via the PC SSH helper, and reading this
project's own git/build/test output (standing instruction 2026-11-26;
direct order 2026-12-04 23:33). Local commits only — NO pushes, no
GitHub writes. If a tool result carrying this project's own output is
flagged, it is noted here and work CONTINUES. (No such flag occurred.)

## Result

- Worktree: A:\Project\openfo3-s2-w29, branch port/s2-w29.
  Base verified before editing: HEAD 7d2e09983b5a91dc4ce944dee882cc7dbec1b711, tree clean.
- **Commit: a84a6047c53fc6d700db75073dc54f1327dbcf2d** — "STEP2 NISKIN-FIX2:
  fix 10 MISMATCH rows (nigeometry.cpp / niskinpartition.cpp)", local only, no push.
  Post-commit HEAD + clean tree verified via SSH helper.
- Files changed (2, +94/-57): crates/fo3_gamebryo_core/src/geometry.rs
  (SHA-256 98fdb953…f81, verified identical PC side),
  crates/fo3_gamebryo_core/src/skin_partition.rs
  (SHA-256 9406829e…056, verified identical PC side).
- Naming grep over both edited files for decompiler identifiers
  (FUN_/DAT_/Cls_/param_/unk_/GlobalObject): **ZERO**.
- All 10 MISMATCH rows addressed; 2 elements left as named seams (below).
  Rows stay pending the coordinator's scoped re-audit + VM check + PC batch.

## Per-row changes + canon evidence

Canon sources (f3_decomp): nimain/nigeometry.cpp, nimain/niskinpartition.cpp,
nimain/nibound.inl, nimain/nigeometry_decls.h, nimain/console/nimatrix3.cpp;
binary arbitration on the VM copy playercam-work/Fallout3.exe (objdump).

1. **0084b2b0 update_world_bound (geometry.rs)** — (i) PREVIOUS BOUND:
   the never-assigned `previous_world_bound` field is REMOVED (struct
   field + Default init + read); `previous` is now a local copy of the
   current world bound at entry (`self.world_bound.unwrap_or_default()`),
   used for both the radius early-out test and the flag-22 comparison.
   Canon: PreviousBound inline, nigeometry_decls.h:271-274 (`b ? *b :
   <global default bound>`); the no-bound fallback is rendered as the
   port's default bound (zero center/radius) — see seams. (ii) SKIN-BRANCH
   RADIUS: the skin branch now stores `radius: world.radius *
   world_transform.scale`. Canon: TransformPoint at binary 0x84aa40,
   tail 0x84aaed-0x84aaf3 loads transform+0x30 (scale), multiplies
   bound+0xc (radius), stores back — re-verified by objdump in this lane.
   (iii) flag-22 bound-changed test: LEFT AS-IS (full NiBound equality) —
   seam, below.
2. **0084b710 link_object (geometry.rs)** — both pops are now assigned
   UNCONDITIONALLY: `geometry_data = match pop { GeometryData(d) =>
   Some(d), _ => None }`, then the same shape for `skin_instance`. An
   empty queue now clears the field (canon writes the null pop); a
   mismatched-type pop is consumed and also clears the field. Canon:
   nigeometry.cpp LinkObject body — both assignments unconditional with
   a cast. Seam: canon stores a wrong-type pointer as-is; that state is
   unrepresentable in the port's typed ownership model, so a mismatched
   pop renders as a cleared field (the field is overwritten either way;
   any later use of a wrong-type pointer is undefined in canon).
3. **0084d5c0 partition_equals / buffers_equal_* (skin_partition.rs)** —
   the three helpers no longer treat a missing buffer as comparable:
   count == 0 returns true (canon EqualBuffers reads nothing when the
   byte count is 0); otherwise both buffers are `unwrap()`ed — a missing
   buffer panics, expressing canon's unconditional dereference in the
   ownership model (same adjudicated translation as NIAVOBJECT
   00826550). Canon: niskinpartition.cpp EqualBuffers (line 750) reads
   both pointers unconditionally; the per-element comparison (line 783)
   calls it for bone palette, source vertex indices, vertex weights,
   tri list and strip lengths with no presence check. The bone-index
   buffer keeps its canon presence check at the call site (canon:
   presence-mismatch -> false; EqualBuffers only when present), and the
   helper's unwrap is unreachable-as-None from that site.
4. **0084dd20 SortedIndexList::set_size (skin_partition.rs)** — the
   count truncation is removed: on a capacity change the buffer is
   replaced and the first min(count, new_capacity) elements copied;
   `count` is left exactly as it was, including when it exceeds the new
   capacity. Canon: niskinpartition.cpp set-size body (ledger trace
   0084dd20) — copies the COUNT elements, frees the old buffer, assigns
   capacity = n, never touches the count field. (Copies past the new
   capacity are a heap overflow in canon and are not reproduced; the
   count VALUE — the proven observable — now matches.)
5. **0084f9e0 build_triangle_set_mapping (skin_partition.rs)** —
   (i) FAILURE-PATH COUNT: canon's count is a builder member assigned
   only on the success path (`count = sets->count` is the body's last
   statement; the all-distinct early `return false` assigns nothing and
   leaks the used-flags buffer). The port's free function now takes a
   new `previous_count: usize` parameter (the caller-held counterpart of
   that member) and the failure path returns it unchanged; success still
   returns sets.count(). No in-tree callers existed (verified by a
   scoped search of all *.rs under the worktree's crates/), so the
   signature change is contained. The used-flags leak has no observable
   port state and is only recorded here. (ii) UNINITIALIZED MAPPING:
   canon's mapping buffer is heap-allocated uninitialized and entries
   whose group-ID lookup fails keep garbage. Safe-Rust rendering (no
   UB): the mapping is initialized to **i32::MIN**, a sentinel that is
   never assigned by any path (-1 remains a genuinely assigned value:
   degenerate triangles and failed matches), so a never-assigned entry
   is distinguishable from every assigned one. Documented in the
   function's doc comment.
6. **0084ab00 calculate_normals (geometry.rs)** — the `if let Some(data)`
   guard is replaced by an unconditional `unwrap()` dereference of
   geometry_data. Canon: the geometry-data pointer is dereferenced and
   its CalculateNormals slot called with no test (ledger trace 0084ab00).
7. **0084afd0 register_streamables (geometry.rs)** — geometry data is
   now registered via unconditional `unwrap()`; the skin-instance guard
   is KEPT (canon checks the skin pointer before registering it).
   Canon: nigeometry.cpp RegisterStreamables body — data dereferenced
   unconditionally, skin gated on non-null (ledger trace 0084afd0).
8. **0084b010 is_equal_to (geometry.rs)** — the final geometry-data
   comparison no longer returns true for (None, None) / false for mixed
   presence: both sides' geometry_data are `unwrap()`ed and compared.
   Canon: the final return calls the data equality function
   unconditionally on both objects' data pointers (ledger trace
   0084b010). Skin-instance part unchanged (already matched).
9. **0084b4e0 update_data_consistency (geometry.rs)** — the final
   set_data_consistency call is now an unconditional `unwrap()`
   dereference of geometry_data. Canon: the consistency setter is
   called on the data pointer with no test (ledger trace 0084b4e0).
   All value elements (0x4000 default, controller scan, skin/tool/
   renderer branches) unchanged.
10. **0084ab10 apply_transform + multiply_compose (geometry.rs)** —
    (i) `multiply_compose` is now the transposed-first-operand product
    result[i][j] = sum_k self[k][i] * other[k][j], written out element
    by element. Canon: nimatrix3.cpp lines 340-362 (the compose body
    read verbatim in this lane; e.g. entry [0][0] = m[0][0]*k[0][0] +
    m[1][0]*k[1][0] + m[2][0]*k[2][0]). This feeds both the vertex
    transform and the normal inverse in the on-left branch, as before.
    (ii) The None early return is removed: geometry_data is cloned via
    `unwrap()` at the head — canon reads the data (active vertex count,
    vertex/normal pointers) on its first lines with no test (ledger
    trace 0084ab10). All other elements unchanged (already matched).

## Seams left (named, with reasons)

- **0084b2b0 element (iii) — flag-22 bound-changed test UNPROVEN, left
  as-is** per the lane brief: the port models it as full NiBound
  equality; the canon callee's body is not in f3_decomp, so no proven
  replacement exists. Nothing changed for this element.
- **0084b2b0 fallback bound**: when no world bound is allocated, canon's
  PreviousBound returns a global default bound object whose contents
  are not in the file image; rendered as the port's default bound
  (center zero, radius 0). Only its radius (early-out test) and the
  flag-22 comparison can observe it.
- **0084b710 mismatched-type pop**: canon's cast-assignment of a
  wrong-type pointer is unrepresentable in the typed model; rendered
  as a cleared field (see row 2).
- **0084f9e0 uninitialized mapping**: rendered as the i32::MIN sentinel
  (see row 5) — deterministic safe-Rust stand-in for uninitialized heap
  contents; no UB introduced.

## Overlaps with already-flipped rows

- `multiply_compose` has exactly one caller (apply_transform, row
  0084ab10 itself) — no other row's behaviour changes.
- `buffers_equal_*` are private helpers used only by partition_equals
  (row 0084d5c0 itself); the same helper change also covers the tri-list
  / strip-length comparisons inside that same canon body, which call
  the same unconditional buffer compare in canon.
- `SortedIndexList::set_size` is shared with already-flipped rows
  0084e350 (append_matching_indices) and 0084f3e0 (LOD set building):
  both use only the GROWTH path, where behaviour is byte-identical
  before and after this fix (growth never truncated the count); only
  the shrink path changed, and that is exactly row 0084dd20's element.
- The removed `previous_world_bound` field was referenced only inside
  geometry.rs (declaration, Default init, the one read) — verified by a
  scoped search of all *.rs under the worktree's crates/ before removal.
- No other flipped NISKIN row's code was touched: the diff is confined
  to the functions named above (combined diff +94/-57 across the two
  files, verified by diff against the RA scratch copies).

## Verification state

No builds or tests were run in this lane (per brief). The commit is the
deliverable; rows stay pending the coordinator's scoped re-audit ->
VM check -> PC batch at a84a604.
