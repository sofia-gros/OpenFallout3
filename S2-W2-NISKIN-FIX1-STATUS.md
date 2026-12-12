# S2-W2-NISKIN-FIX1 STATUS — two-site E0308 type fix for NISKIN (w29)

Lane: S2-W2-NISKIN-FIX1 (edit + local commit only; NO builds/tests — the
S2-CK-BATCH-B re-check verifies)
Worktree: A:\Project\openfo3-s2-w29 (branch port/s2-w29), base d240a12
(verified before edit: `git rev-parse HEAD` =
d240a126d61e3d862542aa01ce02023c901e9b87, `git status --porcelain` empty).

## Fix
Commit **7d2e099** (stacked on d240a12, local only, no push):
`crates/fo3_gamebryo_core/src/geometry.rs`, exactly 2 lines changed
(+2/−2, nothing else):

- line 794: `*normal = inverse.transform_point_from_left(normal);` →
  `*normal = inverse.transform_point_from_left(*normal);`
- line 805: same change.

`normal` is `&mut [f32; 3]` from `normals.iter_mut()`; the method
(geometry.rs:104) takes `[f32; 3]` by value and returns `[f32; 3]`, and the
assignment target is `*normal`, so passing `*normal` (the compiler's own
suggestion in S2-CK-BATCH-B-STATUS.md) copies the current value in and the
transformed value is written back by the assignment — element semantics
unchanged. No decompiler identifiers in the added lines (the change adds
only a `*` dereference).

## Call-site audit of transform_point_from_left
Whole-tree search (`findstr /s` over all crates' .rs files on the PC
worktree): 1 definition + 3 call sites, all in
crates/fo3_gamebryo_core/src/geometry.rs:

- :104 — definition, `point: [f32; 3]` by value.
- :784 — `local_rotation.transform_point_from_left(moved)` — `moved` is a
  `[f32; 3]` value (result of `point_add`), correct form, NOT defective.
- :794 — defective (E0308), fixed.
- :805 — defective (E0308), fixed.

No other call site has the defect; no other file calls the method.

## Transfer verification
File edited on a scratch copy (CRLF preserved), scp'd back (options inline
and quoted); PC-side SHA-256 of the edited file =
ed76d44de7bfe24d75cfe259c86675f1abcc00ffaf2644c8147e744c94b49769, matching
the scratch copy. `git diff` on the PC showed exactly the 2 lines above
before commit; tree clean after commit.

## Next step
S2-CK-BATCH-B re-run (VM cargo check of fo3_gamebryo_core + fo3_nif) on
7d2e099, then the PC crate batch. The S2-RA-NISKIN re-audit PASS is
unaffected: the fix is type-level only and preserves the audited element
semantics.
