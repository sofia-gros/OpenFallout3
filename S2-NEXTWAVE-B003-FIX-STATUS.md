# S2-NEXTWAVE-B003-FIX — STATUS (final)

Fix lane for RA-NEXTWAVE-B003 defects D1–D3. Tree: step2-scratch-nextwave-b003/work,
branch nextwave-b003-draft. Base 89a604d → 3 fix commits (one per defect, below).
VM only; cargo under flock -w 1800, CARGO_BUILD_JOBS=2, private target dir
step2-scratch-nextwave-b003-fix/target, toolchain 1.99.1.
The 41 flip-eligible rows and 33 holds were NOT touched; the only files changed are
crates/fo3_gamebryo_core/src/nextwave_b003_a.rs, nextwave_b003_d.rs,
nextwave_b003_tests.rs.

## Result
Scoped suite on the final committed tree (run twice, identical):
`cargo test -p fo3_gamebryo_core nextwave_b003` → **20 passed / 0 failed**.
Warnings on touched files: 0 (17 warnings in the build log, all pre-existing in
other files of the crate; none reference nextwave_b003_a/d/tests).

## D1 — ledger-G042:312 — dispatch_mode_switch — FIXED — commit 283afbe
Trace re-read (ledger-G042 row, src/f3twins/small_11060602_14.cpp): SWITCH(v);
no-op group 197/200/204/207/211/214/219/222/237/240/256/263/280/286/307/310/319/322;
CASE 228/231/246/249: CALL A(5); CALL B(6); CASE 269/275/291/297: CALL A(6);
CALL B(7); DEFAULT forwards v.
Before: trait ModeSwitchActions had apply_first_pair()/apply_second_pair()
(parameterless); each group collapsed to one callback; constants 5/6/7 and the
two callee identities appeared nowhere.
After: trait exposes the two callees as separate argument-taking seams
(apply_callee_a / apply_callee_b, bundle seam precedent for identified-but-
unmodelled callees); dispatch performs A(5) then B(6) for the first group and
A(6) then B(7) for the second, in order. No canon address identifiers in code.
Case sets and the default forward unchanged.

## D2 — ledger-G051:138 — run_with_swapped_position — FIXED — commit c8bc4ea
Trace re-read: saved = *pos (the const Vec4* ARGUMENT); m = entity->motion;
m->pos = *pos; lockCount++; two calls in order; IF(--lockCount==0 && !unk8c &&
unk80) release call; m->pos = saved.
Before: `let saved = entity.motion_position;` … restored that old value.
After: `let saved = new_position;` (the argument) … `entity.motion_position =
saved;` — save source and restore value both the argument value. Lock-count
decrement check, call order, release condition unchanged (already matched).

## D3 — ledger-G041:393 — zero_eleven_entry_table — FIXED — commit 714131f
Trace re-read: p = &v[0]; FOR(i=10; i>=0; --i){ p->a=0; p->b=0; p->c=0; p->d=0;
++p } — entries zeroed in index order 0,1,…,10 while the counter runs 10→0.
Before: cursor started at index 10 and stepped down (wrapping_sub), zeroing
entry 10 first — side-effect order reversed.
After: cursor starts at 0 and advances forward; counter still runs 10→0;
per-entry field order a,b,c,d unchanged.
Scope note (flagged delta): to make the write ORDER observable in a test, the
function gained an `observe_write: &dyn Fn(usize)` seam argument, called with
each entry index immediately before that entry's writes (bundle seam
precedent: other B003 drafts model canon callees the same way). The seam adds
no canon-visible computation; the writes themselves are exactly the trace's.
Only caller is the bundle test.

## Test corrections — all 3 rewritten as independent canon literals, fail-on-prefix verified
Each corrected test was run against a scratch revert of ONLY its defect's
pre-fix semantics (fixed tree restored afterwards, git status clean):
- mode_switch_branches: Recorder now logs per-callee literals; expectation
  ["a:5","b:6","a:6","b:7","default:12345"] for inputs 197/249/291/12345.
  Scratch run with groups collapsed to a single constant-less callback →
  FAILED (assertion panic, tests.rs:58). Fixed code → ok.
  (log: step2-scratch-nextwave-b003-fix/d1-scratch.log)
- world_swap_restores_position: now asserts the entity ends at the ARGUMENT
  [9,8,7,6], not the old position [1,2,3,4]. Scratch run with save source
  reverted to entity.motion_position → FAILED. Fixed code → ok.
  (log: step2-scratch-nextwave-b003-fix/d2-scratch.log)
- zero_tables: now also asserts the recorded write order equals the literal
  [0,1,2,3,4,5,6,7,8,9,10] (plus the final all-zero state). Scratch run with
  traversal reversed (cursor 10→0) → FAILED. Fixed code → ok.
  (log: step2-scratch-nextwave-b003-fix/d3-scratch.log)

## Commits (branch nextwave-b003-draft)
- 283afbe B003 fix D1: dispatch_mode_switch performs the two ordered callee calls per group
- c8bc4ea B003 fix D2: run_with_swapped_position saves/restores the argument value
- 714131f B003 fix D3: zero_eleven_entry_table traverses forward from index 0

## Environment note
Several cargo/cp operations hit transient "Disk quota exceeded (os error 122)"
on the shared VM during this lane (filesystem itself had 44G free; failures
correlated with parallel lanes' build bursts). Each affected step was retried
to a verified success; no step was left in an unknown state — after every
interruption the tree was restored from saved copies and `git status` verified
clean against the commits above.
