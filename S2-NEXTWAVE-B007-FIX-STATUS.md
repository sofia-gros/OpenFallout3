# S2-NEXTWAVE-B007-FIX — STATUS: COMPLETE

Commit **f85aea1** on branch `nextwave-b007-draft` (on top of draft 0c3b8a4),
tree clean. Full fo3_gamebryo_core suite: **1041 passed / 0 failed**
(RA baseline 1031 + 10 new pinning tests). Diff confined to the 13 rows'
functions in nextwave_b007_b/c/d/e.rs + nextwave_b007_tests.rs; no PASS-row
function bodies, partials, or holds touched.

Fix lane for the 13 RA-FAIL rows in bundle B007 draft (commit 0c3b8a4,
branch `nextwave-b007-draft`, clone ~/workspace/openfallout3/step2-scratch-nextwave-b007/work).
RA record: S2-RA-NEXTWAVE-B007-STATUS.md (read). VM-only, no PC work.

## Files (all in crates/fo3_gamebryo_core/src/)
- nextwave_b007_b.rs — G029:319 (heightfield_collide_spheres), G031:102 (convex_face_test), G031:350 (build_hull_planes)
- nextwave_b007_c.rs — G033:121 (build_and_dispatch), G046:6 (write_state_buffer), G046:8 (forward_input_state)
- nextwave_b007_d.rs — G042:30/:32 (resolve_reference_list), G043:38 (forward_with_local), G051:46 (validate_script_name_tables), G051:72 (validate_texture_name)
- nextwave_b007_e.rs — S033:136 (init_descriptor_table_a), S033:187 (init_descriptor_table_b)
- nextwave_b007_tests.rs — pinning tests for each fixed row

## Plan
1. Read each row's ledger trace (audit/chunks/ledger-*.tsv) + draft code.
2. Fix each to element-level trace fidelity; diff confined to the 13 rows' functions + tests.
3. Per-row tests with independent trace literals; demonstrate pre-fix failure for
   return-routing group (G033:121, G043:38, G046:8, G051:72), iteration order (G029:319),
   cached-value group (S033:136/:187); report pre-fix behaviour for the rest.
4. Scoped full test run of fo3_gamebryo_core under flock, private CARGO_TARGET_DIR (deleted after).
5. Commit on nextwave-b007-draft; tree clean.

## Progress
- [x] traces read (traces.txt blocks for all 13 rows) / fixes applied (detail below)
- [x] tests + pre-fix failure evidence (below)
- [x] full crate run: 1041 passed / 0 failed (flock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR, deleted after; demo target likewise deleted)
- [x] commit f85aea1, tree clean

## Pre-fix failure evidence
A pristine copy of draft 0c3b8a4 was made (step2-scratch-nextwave-b007-fixdemo,
deleted after the run) with a demo test module asserting the trace behaviour
through the OLD signatures. Result: **9/9 demo tests FAILED at runtime** on the
pre-fix code, covering: G029:319 (sample order was [2,1,0], outputs reversed),
G031:102 (returned 3 instead of -1), G031:350 (flipped support arg w was 1.0,
the previous plane's d, instead of 0.0), G033:121 (returned literal true),
G043:38 (returned a1 = 10 instead of the callee result), G051:72 (returned
literal true on the set_name path), G046:8 (returned the state argument 5
instead of the API result), G046:6 (final write recorded (0x11, 4) instead of
the 4-byte word (0x44332211, 4)), S033:136+:187 (entries[1].cached was 0
instead of the written cached value). The committed fix_* tests assert the
same literals through the fixed code and pass.
Not runtime-expressible against the old signatures (reported honestly):
G042:30/:32 — the old function had no bookkeeping surface at all (no events
parameter existed; the calls were simply absent), and G051:46 — the old
function returned (), so RET this could not be asserted; for both, the
absence itself is the pre-fix defect and the new tests pin the corrected
behaviour (tex_swap first / sounds last / initialized ⇒ neither; return
value == this token 4242).

## Fixes applied (real tree, uncommitted yet)
1. G029:319 (b.rs) — heightfield_collide_spheres now iterates spheres forward
   (enumerate, j = sphere index); doc comment corrected (was "逆順ループ").
2. G031:102 (b.rs) — convex_face_test return scan limited to distances[0..3].
3. G031:350 (b.rs) — build_hull_planes: flipped support argument's w is now
   -direction_w (direction w = 0, captured before the plane w is written),
   not -plane_w.
4. G033:121 (c.rs) — build_and_dispatch takes a `dispatch` seam closure and
   returns dispatch(input_value) instead of literal true.
5. G042:30 (d.rs) — resolve_reference_list gains ResolveListKind + events;
   HeadParts pushes "tex_swap" as the first body statement (after the
   initialized early-return, matching the trace position).
6. G042:32 (d.rs) — NoteEntries pushes "sounds" at the end of the body.
7. G043:38 (d.rs) — forward_with_local takes a `call` seam, returns
   call(a1, a2, 0) as i32 instead of a1.
8. G046:6 (c.rs) — write_state_buffer final write records all 4 text bytes
   (little-endian packed word, size 4) instead of byte 0 alone.
9. G046:8 (c.rs) — forward_input_state takes a `get_state` seam and returns
   get_state(user_index, state) instead of the state argument.
10. G051:46 (d.rs) — validate_script_name_tables takes this_token and
    returns it (RET this).
11. G051:72 (d.rs) — validate_texture_name takes a `forward_check` seam and
    returns its result instead of literal true.
12. S033:136 (e.rs) — init_descriptor_table_a: entry[1] written field-by-field
    (name/aux/category/attributes/aux_e/aux_10/id/tail), cached preserved.
13. S033:187 (e.rs) — init_descriptor_table_b: same field-wise fix.

Tests: 10 new pinning tests (fix_*) in nextwave_b007_tests.rs with independent
trace literals; 2 existing tests updated for the new signatures
(script_tables_and_forward now also asserts RET this; resolve_list_removes_missing
passes kind/events). No PASS-row function bodies touched.
