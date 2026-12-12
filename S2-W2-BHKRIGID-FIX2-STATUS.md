# S2-W2-BHKRIGID-FIX2 STATUS

Lane: S2-W2-BHKRIGID-FIX2 (one-word compile fix). Worktree
A:\Project\openfo3-s2-w22, branch port/s2-w22.

## Change made

- File: crates/fo3_physics/src/bhk_rigid.rs, line 921, in
  `copy_body_to_clone`: parameter declared mutable —
  `body: Option<&mut ScalableBody>,` → `mut body: Option<&mut ScalableBody>,`.
- This resolves E0596 ("cannot borrow `body` as mutable, as it is not
  declared as mutable") at bhk_rigid.rs:927 (`if let Some(b) = &mut body`),
  the sole build failure recorded by S2-V-BHKRIGID.
- Verified before edit: the pattern occurred exactly once in the file;
  post-edit `git diff` shows exactly 1 insertion / 1 deletion, nothing
  else touched.

## Commit

- **12e318e** "STEP2 bhkrigid fix2: declare body parameter mut in
  copy_body_to_clone (E0596)" — stacked on 8be37e4 (FIX1) on 5133124.
  Local commit only, no push. Working tree clean after commit.

## No build/test (per assignment)

No builds or tests were run in this lane. Next step is the
S2-V-BHKRIGID build re-run (cargo check + cargo test, fo3_physics
only); the S2-V-BHKRIGID re-audit already PASSed and stands — on a
passing re-run, flip bhkrigidbody.cpp 18 rows + nibsplinebasis.cpp
divergent row 008cbd70 + G004 hkRigidBodyInfo layout row to
verified-PASS.

Scratch: ~/workspace/openfallout3/step2-scratch-bhkrigid-fix2/
(edit script fix2.ps1, also staged on PC at
A:\Project\openfo3-re\staging\fix2.ps1).

S2-W2-BHKRIGID-FIX2 done.
