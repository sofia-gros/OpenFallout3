# S2-W2-BHKRIGID-FIX1 STATUS

Lane: S2-W2-BHKRIGID-FIX1, worktree A:\Project\openfo3-s2-w22 (branch port/s2-w22).
Scope: values only — replace the seven 0.0 `TODO(verify)` placeholder
constants in crates/fo3_physics/src/bhk_rigid.rs (base commit 5133124)
with the values resolved in S2-W2-BHKRIGID-RDATA-STATUS.md.

State: **COMPLETE (2026-12-05).** Commit **8be37e4** on port/s2-w22
(local only, no push). No builds/tests (verification lane's job).

## Constants applied

| Constant | Value | Type |
|---|---|---|
| BUILD_FIELD_D0_MAX | 0.20000000298023224 | f64 |
| BUILD_FIELD_D0_CLAMP | 0.15 | f32 |
| BUILD_FIELD_C4_LIMIT | 1.9900000095367432 | f64 |
| BUILD_FIELD_C4_CLAMP | 1.98 | f32 |
| BUILD_AABB_EXTENT_LIMIT | 2.0 | f32 |
| BUILD_SCALE_THRESHOLD | 25.0 | f32 |
| SHAPE_SWAP_AMOUNT | 0.3 | f32 |

## Declaration adjustments

None needed: the existing declarations already matched the evidence
widths (f64 for BUILD_FIELD_D0_MAX / BUILD_FIELD_C4_LIMIT, f32 for the
other five), and all use sites already promote/compare accordingly
(e.g. `settings.field_d0 as f64 > BUILD_FIELD_D0_MAX`). Only the values,
the `TODO(verify)` marker, and the surrounding doc comments changed
(11 insertions / 12 deletions, single hunk in the constant block).
The TODO markers were replaced with a provenance comment ("values
resolved from the original executable's data section; evidence in the
step-2 audit records") containing no decompiler identifiers.

## Verification of the edit

- File fetched from the worktree, edited in
  ~/workspace/openfallout3/step2-scratch-bhkrigid-fix1/, scp'd back;
  SHA-256 of the PC copy matches the staged copy
  (832ad876c76938a70580d7e752af03e0da590a4fc3e2f07f8bc8508d0d48fa97).
- `git diff` on the PC confirmed the change is confined to the constant
  block; `git status` clean after commit.
- No `TODO(verify)` remains in bhk_rigid.rs.

Ready for the S2-V-BHKRIGID verification entry (17 bhkrigidbody rows +
basis rows) in queue order.
