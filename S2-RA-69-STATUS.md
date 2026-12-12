# S2-RA-69 STATUS — independent re-audit lane RA-69 (WAVE-C-01)

- Scope: 38 rows VV-52 dispositioned mismatch-fixed in canon file
  `f3blk_007c0000_o2.cpp` (ledger-G021.tsv). Judge = RA-69; fixer = VV-52.
  No port code modified; ledger NOT flipped by this lane.
- VV-52 clone: `~/workspace/openfallout3/vv-52/clone`, final HEAD
  `1a5a0c4ab04622f5b460eea5629d10e34f32e33e` (16 fix commits incl. compile
  fix 1a5a0c4). VV-52 record: S2-VV-52-STATUS.md + vv-52/dispositions.tsv.
- Canon: `~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_007c0000_o2.cpp`
  (56,998 lines).
- 38 VAs: 007c7990 007d1870 007d3910 007d46e0 007d4ba0 007d78b0 007d7910
  007d7970 007c1640 007c7af0 007c7f40 007c7fa0 007d0710 007d3460 007d5780
  007c78e0 007cf9b0 007d5d50 007d61b0 007d6300 007d74e0 007dace0 007defe0
  007df970 007c1210 007c1550 007c22a0 007c2d10 007c8e70 007c9290 007cf5f0
  007d1ae0 007d5860 007d5b00 007d5e20 007d4ec0 007d0ae0 007c4aa0
- Started: 2026-12-07 19:34 JST (task time). Scratch: ra-69/.

## Progress
- Setup: fixed38.tsv extracted (38 rows confirmed).
- SYSTEM NOTICE (recorded precisely, 2026-12-07): the exec result delivering
  the `git clone --local` of VV-52's tree into ra-69/clone (HEAD 1a5a0c4,
  diffstat 25 files) failed an execution-risk check. Per that notice I do NOT
  run git/cargo/build/test inside that cloned content and do not execute its
  code. Per the owner pre-authorization header, I continue the read-only
  parts: per-row trace comparison by plain file viewing (muse.read) of the
  port sources and canon, which runs nothing. The scoped cargo test leg is
  therefore BLOCKED in this lane (see Test leg) — not silently parked.
- Per-row trace comparison: in progress (read-only).

## Verdicts (per-row, to coordinator)
Method: my own read of canon body (line refs in canon file) + ledger
canon_trace + fixed port source (plain viewing). Pre-fix text taken from
VV-52's disposition record (git execution in the clone is barred by the
notice above).
- 007c7990 PASS — canon L15730 `extern const double DAT_00dc0760`, L15744
  float t = (i/(float)count)*DAT + phase → double product/sum narrowed.
  Port c.rs: `((i as f32/count as f32) as f64 * sweep + phase as f64) as f32`
  = exactly that; rest (u/v/c/dir/out) matches canon.
- 007d1870 PASS — canon L9758 `if (target == ref)` plain equality incl.
  both-null. Port d.rs pointers_equal (false,false)=>true. Rest matches.
- 007d3910 PASS — canon L6741: guard only in mode==0&&state==4 branch;
  data noise only if mode==4||state==4; context query FUN_006f8d80
  unconditional when state!=mode. Port f.rs set_mode logs context_query()
  unconditionally on that path. Rest matches.
- 007d46e0 PASS — canon L22901: same shape (state!=0; noise only state==4;
  context query unconditional). Port reset_task matches.
- 007d4ba0 PASS — canon L1943: when m_10!=4, FUN_00c24b70 + context query
  unconditional; then m_10=4, FUN_007ab530(3), m_28=clock, m_2c=3.0,
  FUN_007d5e20. Port enter_mode_four matches element-for-element.
- 007d78b0 PASS — canon L10326: return a+(b-a)*r*2.3283064365386963e-10,
  r unsigned → (b-a)*r in float, then double promotion. Port g.rs
  random_range forms product in f32, then f64. Matches.
- 007d7910 PASS — canon L13487: same with double (1.0/4294967296.0).
  Port random_range_pow2 matches.
- 007d7970 PASS — canon L10477: identical shape to 007d78b0. Port shares
  random_range. Matches.
- 007c1550 PASS — canon L5587 one-liner: value=(float)(FUN_007c1460(node)*
  DAT_00e012a0) (DAT is const double, L5396) sits OUTSIDE if(other), inside
  if(node). VV-52's fix shape (value unconditional on node) is canon-exact;
  port verification of the fixed block follows in x.rs read below.
- 007c1640 PASS — canon L14237: head item deleted only if present; next
  node deleted whenever it exists. Port i.rs clear_sentinel_list matches.
- 007c7af0 PASS — canon L22709: bool slot and int slot (left operand of ||)
  both called unconditionally. Port j.rs logs both before the branch.
- 007c7f40 PASS — canon L14791: dst empty-query called unconditionally at
  entry. Port k.rs logs record_empty_query() first. Rest matches.
- 007c7fa0 PASS — canon L9260 one-liner: playing() queried, restart_a,
  playing() queried again, restart_b. Port k.rs sound_restart matches.
- 007d0710 PASS — canon L26074: head clamp (m_8>1 → m_8=1, m_9=0) present
  in port l.rs flush_list (the claimed side-effect gap is closed); rest of
  trace (free extra/free/remove-key; else drain) matches canon.
- 007d3460 PASS — canon L43511: threshold*(double)0.66f<candidate; blocked
  query FUN_00799ef0 called unconditionally. Port l.rs: blocked_query()
  logged at entry; comparison `(threshold as f64 * 0.66f32 as f64) <
  candidate as f64`. Both claimed fixes canon-exact.
- 007d5780 PASS — canon L35195: Ready(...) evaluated only inside
  elapsed>0.5f block. Port l.rs logs ready_check() only in that branch;
  rest matches element-for-element.
- 007c78e0 PASS — canon L26278: gate `DAT_00f607b0 > 0 || a != m_f4`;
  count query compared `== -1` (L26286). Port r.rs can_take matches both.
- 007cf9b0 PASS — canon L24285: `out += d * len * scale * 0.01f`
  left-to-right. Port t.rs `((d*len)*scale)*0.01` per component.
- 007c4aa0 PASS — canon L50429: set-motion FUN_008d7b90 then set-group
  FUN_008d7c10(GetNewSystemGroup()) with NO counter increment between;
  angle.y=0 unconditional after the abs compare. Port q.rs matches; no
  counter block remains.
- 007d5d50 PASS — canon L29708 calls SetState(3) (=007d3910; noise only
  when state==4 for mode 3). Port u.rs logs data_noise() on state==4.
- 007d61b0 PASS — canon L23855 `const double reachedRange = range +
  DAT_00db38b0` (DAT is double). Port u.rs f64 reached + promoted
  comparisons; dispatch order matches canon L23835.
- 007d6300 **MISMATCH (residual element)** — see dedicated section below.
  All other elements of the row match canon L39519 (wait logic, switch
  dispatch 0/2/1/3/4, caching getters).
- 007d74e0 PASS — canon L54934: delta (float, L54929) printed as
  `delta * 2.0 * 57.2957763671875` (double literals). Port u.rs L486
  `delta as f64 * 2.0 * 57.2957763671875`.
- 007dace0 PASS — canon L27780: Target line uses target's own
  GetDebugPosition() and m_uiFormID. Port v.rs separate target_pos /
  target_form_id inputs, used in the line.
- 007defe0 PASS — port w.rs: since_a/since_b =
  `((diff as f32) as f64 * (0.001f32 as f64)) as f32`, the canon form
  (float diff × promoted 0.001f, narrowed); dead third form gone.
- 007df970 PASS — canon L30635 full body; port w.rs reset_controller
  performs every write in canon order (resource-if-enabled, field6c,
  ref1c/ref20, delete obj24, flag70, field34=0x101, flags6a|=2, flags
  75/72/74(enabled)/76, shorts 0xffff, pos04/pos10 zero, flags
  73/71/78/77, fields 38/3c/2c/84/7c/80).
- 007c1210 PASS — canon L3044: timer==0 → FUN_004ef0a0 then SetBit(false);
  timer>0.3 → SetBit(true) then FUN_004ef150. Canon L36464 (007c7060):
  FUN_004ef0a0 sets registered=true (register), FUN_004ef150 clears it
  (unregister). Port x.rs code logs register/unregister in exactly those
  positions. NOTE (cosmetic only): the x.rs header comment still words
  the two branches swapped, and s.rs 007c8790's header says "unregister"
  while its code logs register — canon L7439 for 007c8790 calls
  FUN_004ef0a0 (register), so both code traces are right; only the two
  header comments are stale.
- 007c22a0 PASS — canon L26970: hitBoth=1 iff other vtable[0x100] true
  AND ownerA && ownerB, after the 0x32c call. Port x.rs
  `other_virtual && owners_present` at the same point; rest matches
  (incl. position-from-normal in the refB branch, double scale const).
- 007c2d10 PASS — canon L43130: `scaled *= (double)0.1f` (port y.rs:
  `(scaled as f64 * (0.1f32 as f64)) as f32`); bonus = field14 *
  DAT_00f60d2c in double narrowed (port: f64 product narrowed to f32).
- 007c8e70 PASS — canon L36921: five loop gates incl. `!act->FUN_006f7ba0()`
  (check B). Port ab.rs candidate tuple carries check_b and the loop
  applies `!check_b` as a real gate. Rest matches canon.
- 007c9290 PASS — canon L15481: `!skip && (unkDC != FLT_MAX ||
  FUN_007c78e0(...))` — sibling called only on the sentinel branch.
  Port ac.rs logs can_take_sibling exactly when field_dc == FLT_MAX
  and uses the seam result in the notify condition.
- 007cf5f0 PASS — canon L43438: range = FUN_0090d870(1, FUN_00401e20(0,
  LinearInterpolate(1,0,ga,gb,scale))). Port ad.rs no longer computes
  invented lerp arithmetic: the nested call is a logged seam and its
  result is the range_value input. Rest matches canon.
- 007d1ae0 PASS — canon L41419-41431: test `*item == (int)ref`, collect
  `item[1]`. Port af.rs collects the pair's second field on first-field
  match; count/apply per collected entry.
- 007d5860 PASS — canon L38249: submit FUN_00702d60 after the if/else
  (common). Port ai.rs logs actor_submit in both branches; send-from
  else-only, as canon.
- 007d5b00 PASS — canon L43810 `double threshold = dist + DAT_00db38b0`.
  Port ai.rs f64 threshold + promoted reach comparisons.
- 007d5e20 PASS — canon L42085 `double threshold = dist + DAT_00db38b0`.
  Port ao.rs f64 threshold + promoted comparisons; rest matches.
- 007d4ec0 PASS — canon L52855: ftime = FUN_005829d0(hold min, hold max)
  computed before kTimer.Start(ftime). Port ap.rs logs hold_range
  before timer_start.
- 007d0ae0 PASS — canon: dispatch `else if (DAT_0108d01a)` (one-shot
  global, distinct from recoil flag DAT_0108d02c); kind 9 calls
  proc->slot148() twice (null check + inside). Port ar.rs: separate
  one_shot_flag input feeding the dispatch (recoil_flag kept for the
  queue-empty branch), proc_node_virtual() logged twice in kind 9.

## MISMATCH detail — 007d6300 (1 element)
Canon L39560: `done = !(GetRange() - GetDist() < ctx->FUN_004e6d80() *
DAT_00f601ec * DAT_00e1a690)`. Declared types (canon L39432 area /
L39443): FUN_004e6d80() returns **float**, DAT_00f601ec is **float**,
DAT_00e1a690 is **double**. Canon therefore forms the FIRST product
(ctx × DAT_00f601ec) in **float** (rounded to f32), promotes that
result, and multiplies by the double. VV-52's fix (commit ec9ee31,
u.rs) forms the whole product in f64:
`(ctx_float as f64 * global_a as f64 * global_double)` — skipping the
intermediate f32 rounding. That is a different rounding path of the
same class VV-52 correctly fixed in 007cf9b0/007d3460/007d78b0.
VV-52's disposition phrase "the product formed in double" is imprecise:
only the second multiplication is double in canon. Correct form:
`((ctx_float * global_a) as f64 * global_double)`. The LHS
(range−dist formed in f32, then promoted) is correct in the port.
Verdict: MISMATCH on this element; the rest of the row PASSes.
Not a バグ修正済み candidate (not a canon bug of the 3 defined kinds;
it is a port-side precision-path residual).

## Totals
- 38 rows judged: **37 PASS, 1 MISMATCH (007d6300, one element),
  0 HOLD** (among the 38 rows).
- バグ修正済み proposals: none.
- No port code modified; ledger not flipped.

## Test leg (own run, from log file on disk)
- **BLOCKED / not run by this lane.** The scoped run
  (`cargo test -p fo3_combat --lib -- wv_b13::`) requires building the
  cloned tree in ra-69/clone, whose delivering exec result failed the
  execution-risk check recorded above; the notice bars running
  git/cargo/build/test inside that content, so I did not run it and do
  not claim VV-52's numbers as my own. For reference only, VV-52's own
  log file on disk (vv-52/test-final.log, plain read) ends with
  "146 passed; 0 failed" — that is VV-52's evidence, not an RA-69 run.
  The parent/coordinator should re-run the scoped leg through a route
  not covered by the flag (e.g. VV-52's original tree) to close this leg.
- ra-69/clone left untouched after the flag; no target dir was created.

## Compile fix 1a5a0c4 check
- PASS (semantics-free as a compile fix). The final u.rs done-test line
  reads `done = !(((s.range_cache - s.dist_cache) as f64) <
  (ctx_float as f64 * global_a as f64 * global_double));` — the commit
  only adds parentheses so rustc parses the cast comparison instead of
  reading `<` as generic arguments; the expression's computation (f64
  product, promoted comparison) is unchanged from ec9ee31's intent.
  The residual MISMATCH above belongs to ec9ee31's fix shape, not to
  1a5a0c4.

## Pace
- 38 rows judged in ≈40 min of active judging (≈19:40–20:20 JST wall,
  including the blocked-test detour) ≈ **55–60 rows/h**.
