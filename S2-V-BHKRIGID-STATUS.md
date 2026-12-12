# S2-V-BHKRIGID STATUS

Lane: S2-V-BHKRIGID (verification, read-only on the worktree — no commits,
no fixes). Worktree A:\Project\openfo3-s2-w22, branch port/s2-w22, HEAD
8be37e4 (FIX1) on 5133124 (implementation) on base 2413b32; git status
clean at verification time. Disk before build: A: 120.71 GB / C: 32.66 GB
free (both ≥ 30 GB floor).

## Verdict: NOT flipped — re-audit PASS, scoped build FAIL (E0596)

### 1. Independent element re-audit — PASS (all covered rows)

All 18 bhkrigidbody.cpp rows (ledger G353: divergent 2 — 00900840
post-load fixups, 00901070 LoadBinary link registration; missing 15 —
008fa360 PopAndRelease, 008fc0f0 GetLinkedRecordValue, 008feed0
ConfigureBody, 008ff290 UpdateMatchingNodes, 008ff320 UpdateBody,
009003e0 ProcessListNodes, 00900470 world reset, 00900500 recursive
reset, 00900790 spawned-object factory, 00900910 activation,
00900970 AddMotionTypeName, 00900ad0 load registration, 00900bb0
shape-swap, 00900ce0 ApplyHavokOperation, 00900e00 CopyBodyToClone;
data 1 — motion-type name table) were compared element-by-element
against the G353 canon traces AND the f3_decomp bodies (ConfigureBody
read directly from decomp bhkrigidbody.cpp:3015–3060 and matched
exactly: clamp order/conditions, epsilon 1.1920928955078125e-7, saved
motion 10 sentinel, motion 6/7 save-and-restore with temporary
motionType=1/solver=4, solver 0→4 / (fB0==0 && motion==7)→1, unk20/24
copy, AABB axis selection (x>y ? (y>z?2:1) : (x>z?2:0)), quality 3/4
derivation with solver 3↔4 swap, FinishBuild last). Every other row's
conditions, order, masks (0xffffff77, 0xfffffc07, 0x7f, subkind mask
0x1f, subkind 17 / 21–22 via (subkind−21u)<=1), and constants match.
Modelled seams (disclosed, not divergences): canon null-this / null
settings guards and stream-layer calls (base load, trailing slot-count
read, FUN_009316f0 init call) are parameters/trait hooks in the port;
refcount Destroy-at-zero is a `destroyed` flag; the shape-swap flag
test is a trait predicate for canon's `(flags>>2) as u8 != 0`.

G004 hkRigidBodyInfo layout row: the port's RigidBodyInfo +
rigid_body_info_offsets match the canon InspectorInfo variant —
rotation @0x30 BEFORE position @0x40, vectors @0x20–0xA0, inertia
3×[f32;4] @0x70 (48 B), scalar tail mass @0xB0 … penetration @0xCC in
order, motion_type @0xD0, SIZE 0xE0. Claim as scoped by the lane: PASS.

### 2. B-spline basis — PASS (structure + numeric spot-check)

Port structure matches canon: `compute_basis_weights` in
fo3_render/src/animation.rs reproduces the decomp
CubicSplineBasis::ComputeBasisWeights branch-for-branch (bitwise
lastTime cache, span = int(time*(count−3))+3 / count−1, closed forms
for count ≥7 / ==6 (span 3/4/other) / ==5 (span 3/other) / ==4), and
`evaluate_bspline_channel` uses that closed form for degree 3 with
count ≥ 4, keeping Cox-de Boor (bspline_blend) only for the
count < 4 / non-cubic fallback canon does not cover.
Numeric spot-check: the port's CubicSplineBasis code was extracted
verbatim, compiled with rustc on the PC, and run at 5 cases; an
independent Python f32 implementation written from the decomp C++
reproduced every weight **bit-exactly (max diff 0.0)** and the same
(start, end): count 4 t=0.37, count 5 t=0.62, count 6 t=0.45,
count 6 t=0.83, count 9 t=0.71. Scratch kept in
~/workspace/openfallout3/step2-scratch-s2v-bhkrigid/.

### 3. FIX1 constants — PASS

All 7 in crates/fo3_physics/src/bhk_rigid.rs match the RDATA evidence
in value AND width: BUILD_FIELD_D0_MAX f64 = 0.20000000298023224,
BUILD_FIELD_D0_CLAMP f32 = 0.15, BUILD_FIELD_C4_LIMIT f64 =
1.9900000095367432, BUILD_FIELD_C4_CLAMP f32 = 1.98,
BUILD_AABB_EXTENT_LIMIT f32 = 2.0, BUILD_SCALE_THRESHOLD f32 = 25.0,
SHAPE_SWAP_AMOUNT f32 = 0.3. FIX1 commit 8be37e4 touches only that
file's constant block (11 insertions / 12 deletions). No `TODO(verify)`
remains in the file (grep of the full diff's added lines: none).

### 4. Naming — PASS

Full diff 2413b32..HEAD (4 files, 1,275 added lines) scanned: zero
decompiler identifiers (FUN_/DAT_/Cls_ patterns) in code or comments.

### 5. Scoped build+test (PC, windowless) — FAIL

- CARGO_TARGET_DIR=A:\tmp\s2t-w22 (private), CARGO_BUILD_JOBS=6,
  cargo C:\Users\metal\.cargo\bin\cargo.exe.
- `cargo check -p fo3_physics`: **FAIL** — 1 error:
  E0596 "cannot borrow `body` as mutable, as it is not declared as
  mutable" at crates/fo3_physics/src/bhk_rigid.rs:927, in
  `copy_body_to_clone` (`if let Some(b) = &mut body` where the
  parameter is `body: Option<&mut ScalableBody>` without `mut`).
- `cargo test -p fo3_physics`: **FAIL** — same E0596 compile error;
  0 tests ran (0 passed / 0 failed).

## Required follow-up

One-word fix lane on w22: declare the parameter `mut body:
Option<&mut ScalableBody>` in `copy_body_to_clone` (bhk_rigid.rs:921).
No other change needed — the re-audit above is complete and does not
need repeating except a diff check that the fix touches nothing else.
Then S2-V-BHKRIGID build re-run (check + test, fo3_physics only); on
pass, flip: bhkrigidbody.cpp 18 rows + nibsplinebasis.cpp divergent
row 008cbd70 + G004 hkRigidBodyInfo layout row to verified-PASS.
Out of this lane's assigned scope (not audited, not flipped): the 7
nibsplinebasisdata.cpp rows in fo3_nif blocks/animation.rs.

S2-V-BHKRIGID done; slot released.
