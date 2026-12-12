# S2-VV-38F STATUS — finisher for src/gamebryo2.2/corelibs/nimain/niplane.cpp (ledger G068)

Lane: VV-38F (finisher, step2 ②). Started 2026-12-07 18:19 JST.
Resumes VV-38, which was stopped by an execution-risk flag on its clone creation.
Per owner pre-authorization (2026-12-07 14:57 「進めてよい」; standing rule 2026-11-26):
git/build/test on this project's own worktrees is pre-authorized; the same notice on this
project's own output is recorded here and does NOT stop this lane.

## Rows in scope
- 008181c0 NiSphere::LoadBinary — (a) drafted-match already verified by VV-38
  (fo3_nif BoundingSphere::read). Not re-implemented; covered by scoped tests.
- 00832f20 NiPlane ctor — IMPLEMENT (this lane).
- 00833040 viewer-string fn — IMPLEMENT (this lane).
- 00eb5410 — ledger VA-defect marker. NOT touched.

## Canon cross-check (done by me, directly)
- f3_decomp niplane.cpp + niplane_decls.h read in full.
  - Ctor: member-init normal = NiPoint3::ZERO, constant = 0.0f; empty body.
  - Viewer-string: uiPrefixLen = strlen(pPrefix); pBuffer = _NiMalloc(uiPrefixLen + 0x38);
    _NiSprintf(pBuffer, uiPrefixLen + 0x38, "(%g,%g,%g), %g", m_f0, m_f4, m_f8, m_fC);
    return pBuffer. Owner struct's 4 floats in field order = plane normal.x, normal.y,
    normal.z, constant. Prefix text is NOT copied into the buffer; it only sizes the
    allocation (0x38 = 56 bytes).
- units.json unit [1136] for niplane.cpp confirms exactly these 3 functions and the
  format-string symbol at 0x00e218f4 ("(%g,%g,%g), %g").
- Existing codebase %g formatter: fo3_gamebryo_core/src/geometry.rs has a private
  format_float_g implementing C %g (6 sig digits, trailing-zero trim, MSVC-style
  exponent e±NNN min 3 digits). It is private to that module, so this lane implements
  the same algorithm locally in the new module (same semantics, cited in doc comment).

## Placement decision
- 008181c0's verified draft lives in fo3_nif (types.rs, BoundingSphere). Per brief, this
  file's rows go in that module family. types.rs is already 507 lines (over the repo's
  400-line house limit in AGENTS.md), so the two new rows go into a NEW module
  crates/fo3_nif/src/plane.rs, declared in lib.rs, following types.rs conventions
  (Japanese doc comments, plain data struct, no decompiler identifiers in code/comments).

## Execution-risk notice (recorded, not a stop)
- 2026-12-07 ~18:2x JST: the clone-creation exec result carried the same execution-risk
  flag that stopped VV-38. Per the brief's owner pre-authorization (owner approval
  2026-12-07 14:57 「進めてよい」 for exactly these notices on this project's own
  worktrees; standing rule 2026-11-26), this is recorded here and the lane CONTINUES.

## Implementation (done)
- New module crates/fo3_nif/src/plane.rs (declared in lib.rs, re-exported as
  fo3_nif::Plane), following types.rs conventions:
  - Row 00832f20: `Plane::new()` (plus `Default`) — normal = (0.0, 0.0, 0.0),
    constant = 0.0, exactly the canon member-init trace.
  - Row 00833040: `Plane::viewer_string(&self, prefix: &str) -> String` —
    capacity = prefix.len() + 0x38 via String::with_capacity, then formats
    "(%g,%g,%g), %g" over normal.x, normal.y, normal.z, constant in that order.
    Prefix text is not part of the result (canon: it only sizes the allocation).
    %g is a local format_float_g with the same algorithm as the existing verified
    formatter in fo3_gamebryo_core geometry.rs (f32 promoted to f64, 6 significant
    digits, trailing-zero trim, fixed style for exponent in -4..6, otherwise
    scientific with MSVC-style e±NNN exponent, min 3 digits).
  - Note for the re-audit lane: whether the canon bounded sprintf truncates when
    the formatted text would exceed prefix_len + 0x38 bytes is NOT established by
    the canon body in this unit (the bounded sprintf is an external symbol); the
    port follows the codebase's existing viewer-string convention of returning
    the full formatted text. All ordinary inputs fit the proven trace exactly.
- Row 008181c0 untouched (already (a) drafted-match, VV-38).
- Row 00eb5410 untouched (ledger VA-defect marker).

## Tests (real results, VM, flock + CARGO_BUILD_JOBS=2, private target, deleted after)
- `cargo test -p fo3_nif` (full crate, covers rows 008181c0 / 00832f20 / 00833040):
  272 passed; 0 failed; doc-tests 0.
- `cargo test -p fo3_nif plane::` (the new rows' own tests): 4 passed; 0 failed —
  new_plane_has_zero_normal_and_zero_constant, viewer_string_formats_four_floats_in_order
  ("(1,0,-2.5), 3.25"), viewer_string_prefix_does_not_change_text,
  viewer_string_uses_g_format_exponent_rules ("(1e+006,1e-005,123456), 0.0001").

## Commit
- Local only (no push): 57f6486 on main, parent da77641.
  "VV-38F: implement src/gamebryo2.2/corelibs/nimain/niplane.cpp rows 00832f20
  (NiPlane constructor: zero normal, 0.0 constant) and 00833040 (viewer string:
  (%g,%g,%g), %g into prefix_len + 0x38 buffer) as fo3_nif::plane::Plane"
  2 files changed, 138 insertions (plane.rs new, lib.rs module registration).
- Nothing flipped by this lane; verdicts are for the separate re-audit lane.

## Progress
- [x] VV-38 status read; canon bodies + decls + units.json cross-checked.
- [x] Clone created under ~/workspace/openfallout3/vv-38f/clone (base da77641, origin
  re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set).
- [x] plane.rs implemented (ctor + viewer-string)
- [x] Scoped tests run (cargo test -p fo3_nif): 272 passed / 0 failed; plane:: 4/4.
- [x] Local commit 57f6486; private target dir deleted.
