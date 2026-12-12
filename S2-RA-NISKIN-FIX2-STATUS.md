# S2-RA-NISKIN-FIX2 STATUS — scoped independent element re-audit of the 10 NISKIN rows fixed by S2-W2-NISKIN-FIX2 (VM lane, read-only)

Lane: S2-RA-NISKIN-FIX2. No builds, no tests, no code changes, NO flips
made in this lane — the coordinator applies flips from the certified
PASS list below.

OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and tests
on this project's own worktrees via the PC SSH helper, and reading this
project's own git/build/test output (standing instruction 2026-11-26;
direct order 2026-12-04 23:33). Local commits only — NO pushes, no
GitHub writes. (No tool result was flagged in this lane.)

## Evidence base

- Port code: PC worktree A:\Project\openfo3-s2-w29 @
  **a84a6047c53fc6d700db75073dc54f1327dbcf2d** (verified via SSH helper:
  `git rev-parse HEAD` = that commit, tree clean; base 7d2e099).
  Full diff 7d2e099..a84a604 (+94/−57, geometry.rs + skin_partition.rs
  only) and both complete files at a84a604 were pulled into VM scratch
  ~/workspace/openfallout3/step2-scratch-ra-niskin-fix2/ and audited
  there (geometry.rs 1138 lines, skin_partition.rs 1995 lines).
- Canon: f3_decomp C++ — nimain/nigeometry.cpp (LinkObject body read
  verbatim), nimain/nigeometry_decls.h:271-274 (PreviousBound inline),
  nimain/niskinpartition.cpp (EqualBuffers line 750 + per-element
  compare body lines 783-818 read verbatim; set-size body
  FUN_00a82710 lines 176-194 read verbatim), nimain/console/
  nimatrix3.cpp lines 340-362 (FUN_00a588a0 compose body read verbatim,
  all 9 entries checked). Ledger traces G067/G069 cross-checked per row.
- Binary arbitration (VM copy playercam-work/Fallout3.exe, objdump +
  raw-byte scans performed by THIS lane):
  - 0x84aa40 NiBound::TransformPoint tail 0x84aaed-0x84aaf3 RE-VERIFIED:
    `flds 0x30(%eax)` (transform scale) / `fmuls 0xc(%ecx)` (bound
    radius) / `fstps 0xc(%ecx)` — the radius IS multiplied by the world
    transform's scale.
  - 0x84b2b0 UpdateWorldBound RE-DISASSEMBLED in full (see row 0084b2b0
    — this lane's binary work settles BOTH halves of seam (a), one of
    them against the fix).
  - 0x84afd0 RegisterStreamables RE-DISASSEMBLED: data pointer at
    +0xb8 is dereferenced with NO test (`mov (%ecx),%eax` straight
    after the load); skin pointer at +0xbc IS tested (`test %ecx,%ecx;
    je`) before its call — canon's own check confirmed in the binary.
  - Fallback-bound global (PreviousBound's null case): the binary uses
    address **0x108edc8** (mov at 0x84b2bf), NOT the decomp's
    placeholder name DAT_011f4288. 0x108edc8 lies in .data's
    zero-initialized tail (section VMA 0xf46000, raw end VA 0x106c800,
    virtual end 0x117b79c). A static initializer at 0x854275-0x854299
    writes it exactly once: it copies the three dwords at
    0x108ec68/0x108ec6c/0x108ec70 (the same triple UpdateWorldBound
    itself loads as the ZERO center at 0x84b320-0x84b33a) into
    0x108edc8/0x108edcc/0x108edd0 and stores fldz (0.0f) to the radius
    word 0x108edd4. A binary-wide store scan shows the 0x108ec68 triple
    is NEVER stored anywhere — it is BSS-zero for the process lifetime.
    The fallback bound's contents are therefore proven: center
    (0,0,0), radius 0.0.
- Build/test evidence: S2-CK-NISKIN-FIX2 VM check at a84a604 is
  CHECK-PASS (on record in STEP2-STATUS.md). No PC batch has run yet;
  every PASS below is flip-eligible pending the coordinator's PC batch
  at a84a604.
- Naming grep: `FUN_|DAT_|Cls_|param_|unk_|GlobalObject` over the full
  fix diff AND over both complete edited files at a84a604: **ZERO**.

## Verdict counts

- **PASS: 8**
- **MISMATCH: 2** (0084b2b0, 0084d5c0)
- **UNPROVEN: 0**
- Total audited: 10. Every row was compared element by element against
  the decomp body / ledger trace, with binary arbitration as noted.

## Seam judgements

### (a) 0084b2b0 — SPLIT verdict: the fallback does NOT block; the flag-22 element DOES block (as a proven MISMATCH, not merely UNPROVEN)

- **No-bound fallback — PROVEN CORRECT, does not block.** Canon's
  PreviousBound null case returns the global at binary 0x108edc8,
  whose contents are proven above to be center (0,0,0), radius 0.0
  (BSS-zero source triple, copied by the one static initializer;
  radius set by fldz). The port's `self.world_bound.unwrap_or_default()`
  (NiBound::default() = center Vec3::ZERO, radius 0.0, lib.rs:127-134)
  is therefore EXACT, not an approximation. The fix lane's "contents
  not in the file image" caveat is superseded by this binary evidence.
- **Flag-22 bound-changed test — the binary settles it, and the port
  is INVERTED.** The decomp callee FUN_00a92660 has no body in
  f3_decomp, but the binary call site at 0x84b38c calls **0x7ff810**,
  whose body this lane disassembled in full: it fucompp-compares all
  four bound floats (center +0/+4/+8, radius +0xc) of the world bound
  (ecx) against the previous copy (stack arg) and returns 1 iff ALL
  FOUR ARE EQUAL (any inequality or NaN/unordered → 0); it is a plain
  NiBound equality test (the same body is called as an equality test
  from 0x7ff8ed). At the call site, `test %al,%al; je clear` — return
  TRUE (bounds EQUAL) falls through to `or $0x400000` (SET flag 22);
  return FALSE (bounds differ) jumps to `and $0xffbfffff` (CLEAR).
  Canon therefore SETS flag 22 when the new bound EQUALS the previous
  bound and CLEARS it when it differs. The port (geometry.rs,
  update_world_bound) does the exact opposite:
  `if world != previous { saved_flags |= 0x400000 } else { saved_flags
  &= !0x400000 }` (NiBound's derived PartialEq is ordinary component
  equality — lib.rs:119). This is a proven element inversion on every
  input where the flag-22 block runs, including the -0.0 case (x87
  fucompp treats -0.0 == +0.0 as equal → canon sets; port's derived
  PartialEq also treats them equal → port clears). The fix is one
  operator: set on `world == previous`, clear on `!=`. Because the
  element is now proven wrong (not unproven), the row stays MISMATCH
  and is NOT flip-eligible; elements (i) and (ii) of the row are
  individually PASS (below).

### (b) 0084b710 — mismatched-type pop clearing the field does NOT block PASS

Canon (nigeometry.cpp LinkObject, read verbatim): both assignments are
unconditional raw casts — `m_spGeometryData = (NiGeometryData*)
stream.GetLoadedObject(); m_spSkinningInstance = stream.GetLoadedObject();`.
The port now assigns both pops unconditionally in shape: correct-type
pop → Some, anything else (empty queue OR wrong type) → None (field
cleared). Judged per input class:
- Empty queue: canon writes null; port writes None. MATCH (this was
  the predecessor's primary differing element — fixed).
- Correct-type pop: assigned in both. MATCH.
- Mismatched-type pop: canon's field becomes a type-confused pointer.
  That state has NO defined canon observable: every subsequent canon
  use treats the object as NiGeometryData (vtable dispatch and field
  reads on a NiSkinInstance object are type confusion, undefined at
  the source level), and the state is unrepresentable in the port's
  typed ownership model — no port code can construct or hold it, so
  no constructible port input can be made to expose the difference
  through any defined behaviour. The one property both share is the
  one that matters: the field IS overwritten (the pop is consumed and
  the old value does not survive), which is exactly what the fix
  restored. Under the same adjudication used for canon-UB states
  elsewhere in this audit series, the seam does not block the row.
  PASS.

### (c) 0084f9e0 — the i32::MIN sentinel does NOT block PASS

Canon allocates the mapping with NiMalloc and never initializes it;
in group-ID mode an entry whose map lookup fails (found == -1, both
the all-equal path and the low/high path) is simply never assigned.
The port initializes the mapping to i32::MIN. Judgement: no
canon-reachable DEFINED read can observe a difference — reading
canon's entry yields uninitialized heap contents, which have no
defined value to match or mismatch. The sentinel is never assigned by
any port path (-1 remains genuinely assigned: degenerate triangles
and failed FindMatchingItem in the non-group branch, exactly as
canon), so within the port the never-assigned entries are
distinguishable from every assigned one, and the compaction sweep's
renumber test (`mapping[tri] == old_index`) can never fire on a
sentinel. In the non-group branch every entry is assigned before the
sweep, so no sentinel survives there either. The used-flags leak on
the failure path has no observable port state (recorded by the fix
lane; agreed). PASS.

## Overlap judgements

- **set_size growth path (flipped rows 0084e350 / 0084f3e0) —
  CONFIRMED byte-identical; both flips STAND.** The only two call
  sites of SortedIndexList::set_size in the tree (verified by git grep
  on the PC worktree at a84a604) are push (skin_partition.rs:512) and
  MatchingIndexList::append_matching_indices (line 1062, = row
  0084e350), and 0084f3e0's sets grow through the same push. Both call
  it ONLY when count == capacity, with next = capacity>0 ?
  capacity*2 : 1 — strictly greater than the current capacity in all
  cases (0→1, n→2n). On that path the pre-fix body copied
  min(count, next) = count elements and never truncated (count ==
  capacity < next), and the post-fix body does exactly the same; the
  removed truncation branch was unreachable from both call sites.
  Growth behaviour is identical before/after; only the shrink path
  changed, which is row 0084dd20's own element.
- **multiply_compose — single caller confirmed.** git grep at a84a604:
  the only caller is apply_transform itself (geometry.rs:784, row
  0084ab10). No other row's behaviour changes.
- **buffers_equal_* — private helpers, single consumer confirmed.**
  Used only by partition_equals (row 0084d5c0 itself), including its
  tri-list / strip-length comparisons, which are the same canon body.
- **previous_world_bound field removal — contained.** The name no
  longer appears anywhere in geometry.rs at a84a604 (this lane's grep:
  zero), and the fix lane's tree-wide scoped search found no other
  references; the field was private to update_world_bound.
- **build_triangle_set_mapping signature change — contained.** git
  grep at a84a604 finds NO callers of build_triangle_set_mapping
  anywhere in crates/ (only the definition at skin_partition.rs:1360);
  the new previous_count parameter reaches no other row.
- **Unconditional unwrap() sites vs the adjudicated 00826550
  translation — each site's canon body verified unconditional:**
  0084ab00 (ledger G067: data at +0xb8 -> CalculateNormals slot, no
  test), 0084afd0 (binary-verified by this lane, above), 0084b010
  (ledger G067: final return calls the data equality function on both
  +0xb8 pointers unconditionally), 0084b4e0 (ledger G067: the
  SetDataConsistency call on the +0xb8 pointer has no test),
  0084ab10 (ledger G067: m_spGeometryData dereferenced on the body's
  first lines). The KEPT skin-instance guard in register_streamables
  matches canon's own check — binary-verified: +0xbc is tested before
  the call at 0x84aff5-0x84affd. All sites conform.

## Per-row verdicts

1. **0084b2b0 update_world_bound (geometry.rs) — MISMATCH.**
   (i) Previous bound: FIXED and proven — the never-assigned
   previous_world_bound field is removed (struct + Default + read all
   gone, grep zero); `previous` is now the entry copy of the current
   world bound, used for both the radius early-out test and the
   flag-22 comparison, exactly as canon's PreviousBound copy
   (nigeometry_decls.h:271-274; binary 0x84b2b6-0x84b2e1 copies the 4
   dwords at entry). The no-bound fallback is proven exact (seam (a)).
   Early-out shape re-checked against the binary (flag19/flag13 gate,
   radius != 0 return, NaN radius also returns in both). (ii)
   Skin-branch radius: FIXED and binary-re-verified by this lane —
   port stores `radius: world.radius * world_transform.scale`;
   TransformPoint's tail at 0x84aaed-0x84aaf3 multiplies bound+0xc by
   transform+0x30. Skin-branch center math (rotation * (center *
   scale) + translation) equals the binary's component order up to
   scalar commutation. (iii) Flag-22 test: PROVEN INVERTED (seam (a))
   — canon sets flag 22 on bound equality, the port sets it on
   inequality. Row NOT flip-eligible; the remaining fix is the single
   inverted comparison.
2. **0084b710 link_object (geometry.rs) — PASS.** Both pops are now
   assigned unconditionally (empty queue clears the field; correct
   type assigns), matching canon's two unconditional cast-assignments
   (nigeometry.cpp LinkObject body read verbatim). Mismatched-type
   seam judged non-blocking (seam (b)).
3. **0084d5c0 partition_equals / buffers_equal_* (skin_partition.rs)
   — MISMATCH (one remaining element, NOT the one the fix targeted).**
   The targeted element is FIXED: count == 0 returns true with no
   dereference (canon EqualBuffers with bytes == 0 reads nothing —
   niskinpartition.cpp:750 body verified), otherwise both buffers are
   unwrap()ed, expressing canon's unconditional dereference under the
   adjudicated 00826550 translation; the bone-index buffer keeps its
   canon presence check at the call site (presence-mismatch → false,
   helper only when present — the helper's unwrap is unreachable-as-
   None from that site, since a self-Some/other-None pair is caught
   by the preceding is_none-mismatch return). REMAINING DIFFERING
   ELEMENT (not named by the predecessor audit): buffers_equal_f32
   compares with Rust f32 slice equality (IEEE), while canon's
   EqualBuffers is a BYTE comparison (u32 chunks + byte tail) of the
   vertex-weights buffer (niskinpartition.cpp:800-801, count *
   sizeof(float)). They differ on constructible inputs: -0.0 vs +0.0
   weights (canon: not equal; port: equal) and bit-identical NaN
   weights (canon: equal; port: not equal) — both patterns are
   loadable verbatim from a NIF stream's raw f32 bytes into
   vertex_weights. The u16/u8 helpers are unaffected (integer equality
   IS byte equality). Row NOT flip-eligible; the remaining fix is to
   compare the f32 buffer by bit pattern (e.g. to_bits / u32 view).
4. **0084dd20 SortedIndexList::set_size (skin_partition.rs) — PASS.**
   The count truncation is removed: on a capacity change the buffer
   is replaced, the first min(count, new_capacity) elements are
   copied, and `count` is left exactly as canon leaves m_uiItemCount
   (canon FUN_00a82710 body read verbatim: copies m_uiItemCount
   elements, frees the old buffer, assigns capacity = n, never
   touches the count field). Canon's copies past the new capacity are
   a heap overflow and are not reproduced; the count VALUE — the
   proven observable — now matches. Growth path byte-identical
   (overlap judgement above).
5. **0084f9e0 build_triangle_set_mapping (skin_partition.rs) —
   PASS.** (i) Failure-path count FIXED: the function takes the new
   previous_count parameter and the all-distinct early return yields
   it unchanged, matching canon (the `count = sets->count` assignment
   is the body's last statement; the early `return false` assigns
   nothing — ledger G069 trace verified); success still returns
   sets.count(). No in-tree callers exist for the changed signature
   (overlap judgement). (ii) Uninitialized mapping rendered as the
   i32::MIN sentinel — judged non-blocking (seam (c)). The rest of
   the body was already element-matched by the predecessor and is
   untouched by the diff except these two elements (diff-verified).
6. **0084ab00 calculate_normals (geometry.rs) — PASS.** The
   `if let Some(data)` guard is replaced by an unconditional
   `unwrap()` dereference; canon dereferences the +0xb8 data pointer
   and calls its CalculateNormals slot with no test (ledger G067;
   decomp body FUN_00a7ff60 read verbatim). Adjudicated translation
   conforms.
7. **0084afd0 register_streamables (geometry.rs) — PASS.** Geometry
   data is registered via unconditional `unwrap()`; the
   skin-instance guard is KEPT. Both verified against the binary by
   this lane (0x84afd0: +0xb8 dereferenced untested, +0xbc tested
   before its call) and against the ledger trace. Call order
   base → data → skin unchanged.
8. **0084b010 is_equal_to (geometry.rs) — PASS.** The final
   geometry-data comparison now `unwrap()`s BOTH sides and compares —
   (None, None) → true and mixed-presence → false are gone. Canon's
   final return calls the data equality function unconditionally on
   both objects' +0xb8 pointers (ledger G067). Skin-instance part
   unchanged (already matched).
9. **0084b4e0 update_data_consistency (geometry.rs) — PASS.** The
   final set_data_consistency call is now an unconditional `unwrap()`
   dereference; canon calls the setter on the +0xb8 data pointer with
   no test (ledger G067). All value elements (0x4000 default,
   target-controller scan with break, skin/tool/renderer branches)
   unchanged and previously matched.
10. **0084ab10 apply_transform + multiply_compose (geometry.rs) —
    PASS.** (i) multiply_compose is now the transposed-first-operand
    product result[i][j] = Σ_k self[k][i] * other[k][j] — this lane
    checked all 9 entries against nimatrix3.cpp:340-362 verbatim
    (e.g. [0][0] = m[0][0]·k[0][0] + m[1][0]·k[1][0] + m[2][0]·k[2][0];
    [2][2] = m[0][2]·k[0][2] + m[1][2]·k[1][2] + m[2][2]·k[2][2]).
    The composition argument is unchanged (local ∘ (matrix · local),
    feeding both the vertex transform and the normal inverse in the
    on-left branch, as canon). (ii) The None early return is removed:
    geometry_data is `clone().unwrap()`ed at the head; canon reads
    the data (active vertex count, vertex/normal pointers) on its
    first lines with no test (ledger G067). All other elements
    unchanged (already matched).

## Exact flip scope (flip-eligible pending the coordinator's PC batch at w29 @ a84a604; VM check S2-CK-NISKIN-FIX2 already CHECK-PASS at that HEAD)

**8 rows**: 0084b710, 0084dd20, 0084f9e0, 0084ab00, 0084afd0,
0084b010, 0084b4e0, 0084ab10.

NOT flipped: 0084b2b0 (flag-22 polarity proven inverted — one-operator
fix), 0084d5c0 (buffers_equal_f32 IEEE vs canon byte comparison —
compare by bit pattern). Both stay pending as MISMATCH with the exact
remaining element named above.

No totals in STEP2-STATUS.md were changed by this lane; only the
one-line summary entry was appended at the top of Per-file state.
