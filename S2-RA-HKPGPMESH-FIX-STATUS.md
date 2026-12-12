# S2-RA-HKPGPMESH-FIX — independent element re-audit (READ-ONLY) — FINAL

Scope audited: worktree A:\Project\openfo3-s2-w24 @
b0fef439ee2a6f14a45b01c7e382c06c369f53b8 (branch port/s2-w24, parent
3fd33d5c99dac3281238f2c56f48033001aaaab8), read-only via PC git.
Primary row 00e13660 checked element-by-element against the canon body
in f3_decomp hkgpmesh.cpp and the ledger-G145 trace; all other elements
of the row re-checked against the MISMATCH specification and PASS
verdicts in S2-RA-HKPGPMESH-IMPL-STATUS.md. Secondary duty: byte-level
confirmation that the other 32 rows flipped at 3fd33d5 are untouched by
this commit. No builds, no tests, no flips, worktree not modified
(PC `git status --porcelain` empty, HEAD = b0fef43, HEAD~1 = 3fd33d5,
both verified this audit).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-hkpgpmesh-fix/
(diff.txt, geometry_mesh_3fd33d5.rs, geometry_mesh_b0fef43.rs).

## Headline
- **00e13660: PASS** — the corrected element is canon-exact and every
  other element of the row still matches.
- **Other 32 rows: BYTE-UNTOUCHED — CONFIRMED.** The row can flip on a
  batch at b0fef43.
- Naming grep over the diff: **0 hits** for FUN_ / DAT_ / Cls_ /
  GlobalObjectO2 (also 0 hits over the full new file).

## The commit, verified from the diff itself
PC `git diff 3fd33d5 b0fef43`: **1 file**
(crates/fo3_physics/src/geometry_mesh.rs), **2 insertions / 2
deletions**, name-status `M` for that file only. The two changed lines:
- line 1913 (doc comment of `query_closest_result`): "the output
  vector receives the result's point" → "…result's **direction**"
  (wording only, describing the same correction).
- line 1928 (code): `*out = local.point;` → `*out = local.direction;`

Hash cross-check (independent of the fix lane's record): full-file
extraction of both versions via PC `git show` gives SHA-256
4507f37e34dbec49e7302b60d4b5a549d9db5ddf36528ec62001c328711003c2
(parent) and b69912aa7ff0774c75f04db282935f6e3ff336e594e3cc186a79e5b49630cc40
(b0fef43) — both exactly the hashes recorded in
S2-W2-HKPGPMESH-FIX-STATUS.md, so the extractions are byte-faithful.
A byte-level diff of the two full files (3,167 lines) differs at
**exactly lines 1913 and 1928** and nowhere else.

## Canon for 00e13660 (primary sources read this audit)
Ledger-G145 trace (audit/chunks/ledger-G145.tsv) and the canon body
(f3_decomp/src/havok/common/internal/geometryprocessing/mesh/
hkgpmesh.cpp:4479–4490) agree statement-for-statement:

```cpp
float FUN_00e13660(unsigned int a1, __m128* out, bool* pbFlag) {
    __declspec(align(16)) S_00e13660_Res local;
    FUN_00e13210(a1, &local);
    float r = local.m_40;
    if (pbFlag != 0) { *pbFlag = local.m_44 != 0; }
    *out = *(__m128*)&local;
    return r;
}
```

Layout, read directly from hkgpmesh.cpp this audit:
- `MeshResult` (line 9633): `hkVec4 m_dir` (offset 0x00),
  `m_vHitNormal` (0x10), `m_bary` (0x20), `m_kPoint` (0x30),
  `float m_fHitFraction` (0x40), `ByteFlag m_kHitFlags` (0x44).
- `S_00e13660_Res` (line ~4449): sixteen words 0x00–0x3F, then
  `float m_40` at 0x40 and `unsigned char m_44` at 0x44 — the same
  overlay the prior audit proved.
- Field semantics in the producer FUN_00e13210 (canon body read this
  audit): `m_dir = q.m_closest`, then normalized (all four components
  scaled by 1/len when lenSq ≠ 0); `m_kPoint` = barycentric blend of
  the triangle's vertex positions. The port's `ClosestPointResult`
  fields carry exactly these semantics: `direction` is filled from
  `query.closest` and normalized the same way in
  `query_closest_point`; `point` is the barycentric blend. So
  `local.direction` is the m_dir analogue and `local.point` was the
  m_kPoint analogue — the prior MISMATCH diagnosis was correct.

## Element-by-element verdict for 00e13660 (port at b0fef43)
Port body (geometry_mesh.rs:1917–1930):
```rust
pub fn query_closest_result(point_id: u32, out: &mut Vec4,
    flag_out: Option<&mut bool>,
    run_query: &mut dyn FnMut(u32) -> ClosestPointResult) -> f32 {
    let local = run_query(point_id);
    let fraction = local.hit_fraction;
    if let Some(flag) = flag_out { *flag = local.hit_flags; }
    *out = local.direction;
    fraction
}
```

| # | Canon element | Port element | Verdict |
|---|---|---|---|
| 1 | Signature: float return; (unsigned int a1, __m128* out, bool* pbFlag) | f32 return; (u32 point_id, &mut Vec4 out, Option<&mut bool> flag_out) + the 00e13210 seam callback | ✓ (Option ↔ nullable pointer is the port's model; seam judged NON-BLOCKING in the prior audit and unchanged here) |
| 2 | Aligned local result declared, filled by FUN_00e13210(a1, &local) | `let local = run_query(point_id);` — argument passed unchanged, result consumed by value | ✓ |
| 3 | `r = local.m_40` (fraction at offset 0x40), read before the writes | `let fraction = local.hit_fraction;` read first, same position | ✓ (unchanged by the fix; was PASS) |
| 4 | `if (pbFlag != 0) *pbFlag = local.m_44 != 0;` (byte at 0x44) | `if let Some(flag) = flag_out { *flag = local.hit_flags; }` — bool field is the proven 0x44 byte mapping | ✓ (unchanged by the fix; was PASS) |
| 5 | `*out = *(__m128*)&local;` — copies offset 0 = **m_dir** (the normalized direction), NOT m_kPoint at 0x30 | `*out = local.direction;` — **the corrected element**; `direction` is the m_dir analogue per the producer check above | ✓ FIXED, canon-exact |
| 6 | `return r;` after both writes | returns `fraction` after both writes; statement order (fraction read → flag write → out write → return) identical to canon | ✓ |
| 7 | Doc comment (port-only) | updated "point" → "direction" so the comment describes the corrected behaviour; no code effect | ✓ |

No other statement exists in the canon body (ASN 3 / IF 1 / RET 1 /
CALL 2 per the ledger trace — all accounted for above).

## Byte-untouched confirmation for the other 32 rows
- `git diff --name-status 3fd33d5 b0fef43` lists exactly one modified
  file; no file is added, deleted, or renamed.
- The full-file byte diff (hash-verified extractions, above) shows
  only lines 1913 and 1928 differ. Both lines lie inside
  `query_closest_result` (doc lines 1912–1916, body 1917–1930). All 32
  other flipped rows were implemented in this same file by the 3fd33d5
  commit (single-file +1,478 append, per the prior audit) and none of
  their lines is among the changed lines; no shared helper is touched
  (the changed assignment reads a field of the row's own result type).
- Therefore the 32 PASS verdicts from S2-RA-HKPGPMESH-IMPL-STATUS.md
  carry over unchanged at b0fef43, and the batch flip is safe.

## Summary for the coordinator
**00e13660: PASS.** The one-line fix writes the result's direction
vector (canon offset-0 field m_dir) to the output, exactly as canon's
`*out = *(__m128*)&local` does; the fraction (0x40), flag (0x44, only
when the flag pointer is given), call, and return elements were already
correct and are byte-identical to the audited parent. **The other 32
rows are byte-untouched by b0fef43 (CONFIRMED)** — the 33-row batch can
flip at b0fef43. No builds or tests were run in this audit (per brief);
the fix lane's `cargo check -p fo3_physics` PASS is recorded in its own
status file and was not re-verified here.
