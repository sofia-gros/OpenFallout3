# S2-VV-10F2 STATUS — RA-10 mismatch fixes, f3blk_00a40000_o2_3.cpp (ledger-G031)

Started/finished: 2026-12-07 16:33–16:47 JST (fix lane VV-10F2, implementer only)
Scope: ONLY the 3 MISMATCH rows RA-10 found in VV-10's class-(b) set. These fixes are class (b) fixed-by-me — NOT flip-ready; a separate lane's independent re-audit is required before any flip.
Clone: fresh LOCAL clone `vm-drafts/vv-10f2` of `vm-drafts/vv-10` @ 4a7c3e3 (branch nextwave-b075-draft, origin re-pointed to the GitHub URL, identity sofia-gros <sofiagros4@gmail.com>). Never pushed.
Commit: **dba29a2** "VV-10F2: f3blk_00a40000_o2_3 RA-10 mismatch fixes (G031)" on top of 4a7c3e3. Working tree clean. Files changed: crates/fo3_physics/src/b075_constraint.rs, b075_constraint_b.rs, b075_hull_b.rs (190 insertions, 11 deletions).

## Method
Each mismatch was re-verified against the canon body itself (ra-10-scratch/canon/<va>.cpp splits of f3_decomp/src/f3staging/f3blk_00a40000_o2_3.cpp) before editing; RA-10's spec was the starting point, the canon body the authority. Fixes are canon-trace only. No decompiler identifiers were introduced into port code/comments.

## The 3 rows — class (b) fixed by me

### 00a4f7f0 emit_linear_bilateral_pair — angular_a.w factor (b075_constraint.rs)
- Canon body (verified by me): this row's pair-form core writes `angular[0](3) = 1.0f / diag` and `angular[1](3) = diag` (diag = getDiag + epsilon); virtMassFactor is never read in this section. (Differing element visible only in the canon body, not the ledger trace — confirmed.)
- Port before: routed through the shared `build_linear_bilateral_core`, which sets `angular_a.w = virt_mass_factor / diag`.
- Fix: `emit_linear_bilateral_pair` now overwrites `row.angular_a.w = 1.0 / row.angular_b.w` after the core call (angular_b.w is the core's diag). The shared core is unchanged, so the other core users 00a4ebf0 / 00a4f230 / 00a4f510 / 00a4fb30 keep their canon tau/diag behaviour (RA-10 PASSed those).
- New test `pair_angular_w_is_reciprocal_diag`: with virt_mass_factor = 4.0 and identity bodies (inv-mass w 1+1), angular_b.w = 2+eps and angular_a.w = 1/(2+eps) (not 4/(2+eps)); field30/field34 plain copies and stamp 6 also asserted. PASS.

### 00a57690 expand_edge — visited-edge equality (b075_hull_b.rs)
- Canon body (verified by me): the visited-list search matches `(o.a == e.a && o.b == e.b) || (o.b == e.a && o.a == e.b)` — UNDIRECTED, and the edge's tri pointer is NOT compared.
- Port before: `e.a == edge.a && e.b == edge.b && e.tri == edge.tri` — directed only, plus tri equality.
- Fix: visited check is now exactly the canon undirected (a,b) test with no tri comparison. Recursion order, neighbour-plane push and e1/e2 construction untouched (RA-10 PASSed those elements; the flag-set-with-empty-list guard deviation is canon-undefined and was not counted).
- New test `expand_edge_visited_undirected_ignores_tri`: a visited entry (2,1,tri=99) and a visited entry (1,2,tri=99) both stop expansion of edge (1,2,tri=7) — visited length stays 1, neighbour seam never called, no planes pushed. PASS.

### 00a4e900 emit_single_entry — build helper implemented (b075_constraint_b.rs)
- Canon body (verified by me): the row first calls its own build helper (same namespace/file): entry->linear = direction; da = position − A.position, db = position − B.position; angularA = rotate(cross(da, direction), A); angularB = rotate(cross(direction, db), B) (rotate = copy xyz when the body's identity flag is set, else core-matrix rotation, w = 0); va = angularA²·A.inertia + angularB²·B.inertia (componentwise, all 4), va.w overwritten = A.inertia.w + B.inertia.w; denom = (x+y+z+w sum) + eps; angularB.w = denom; angularA.w = pair.f20 / denom; entry->linear.w = input holder f04 · pair.f1c. Then the outer function: f30 = input.f20 · pair.f04, linear.x += eps, type byte 8.
- Port before: `emit_single_entry` took the built row from an unspecified caller closure; no function in the crate implemented this build body (build_motor is a different row's canon, 00a507b0, and was NOT reused).
- Fix: implemented `build_single_entry(input, pair)` concretely with new `SingleEntryInput` / `SingleEntryPair` structs (bodies modelled by the existing ConstraintBody: position = center_of_mass, inertia weights = inv_masses, identity flag = matrix_is_identity, rotation = core_from_world — the same modelling build_motor uses), and rewired `emit_single_entry(input, pair)` to call it, then apply the already-correct outer elements (f30 product, epsilon add, stamp 8). The closure signature is gone; grep confirms there were no other callers in the crate.
- New tests: `single_entry_build_trace` (position (1,0,0), direction (0,0,1), identity bodies with inv-mass w 2 and 3: angularA = (0,−1,0), angularB = (0,1,0), denom = 1+1+5+eps = 7+eps in angular_b.w, angular_a.w = 14/denom, linear = direction with w = 2·3 = 6) PASS; `single_entry_emit_stamps` (field30 = 4·5 = 20, stamp 8) PASS.

## Test record
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<clone>/.vv10f2-target cargo test -p fo3_physics --lib b075` (rustup toolchain 1.99.1 bin on PATH).
- Result: **26 passed, 0 failed** (40 filtered out). Baseline was 22 passed (VV-10 / RA-10); the +4 are the new tests above (1 pair + 2 single-entry + 1 expand-edge). All 22 pre-existing b075 tests still pass, including the other core users' tests (self_pivot_row, negated_fields).
- Private target dir `.vv10f2-target` deleted after the run. FULLTEST not run (owner stop order; scoped suite only, per brief).

## Untouched / out of scope
- The file's other rows are untouched by me: VV-10's 23 class-(a) rows and RA-10's 17 PASS rows stand as recorded in S2-VV-10-STATUS.md / S2-RA-10-STATUS.md.
- The 3 named holds (00a542a0, 00a59540, 00a59a70 — extern double constants needing the binary data section) were NOT touched and remain unresolved; whole-file integration stays blocked on them regardless of these fixes.
- Note: b075_hull_b.rs was already over the repo 400-line guideline before this lane (471 lines, pre-existing draft condition noted by VV-10); my test addition brings it to 496. Splitting is an integration-phase matter, not a canon-trace issue; left as-is.

## Summary for coordinator
3/3 RA-10 MISMATCH rows fixed from the canon trace and committed locally as dba29a2 in vm-drafts/vv-10f2 (never pushed). Scoped tests 26 passed / 0 failed. All 3 rows are class (b) fixed-by-me and require a SEPARATE lane's independent re-audit before any flip — no flip-readiness is claimed.
