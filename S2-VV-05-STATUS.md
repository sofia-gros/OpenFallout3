# S2-VV-05 STATUS — verification of src/f3staging/f3blk_00780000_o2_2.cpp

Lane: VV-05 (fresh verification lane).
Clone: ~/workspace/openfallout3/vm-drafts/vv-05 — local clone of vm-drafts/b031 @ af539e6
(the sibling tree that actually carries the drafts for this file; origin re-pointed
to the b031 clone's GitHub origin; git identity set; never push).

## Queue (ledger-G020.tsv lines 391–399, 8 rows, all 関数がない未実装）
00785750, 0078b930, 0078c970, 00791300, 00794c40, 00796180, 00796730, 00796c00

## Evidence chain (traced)
- Census landscape (step2-verify-coord/file_landscape.json): drafted=8 for this file;
  evidences = step2-scratch-nextwave-b031/rows.json (working set),
  step2-scratch-wv-m46/drafted.tsv (staging_m46_d.rs), step2-scratch-wv-m46/landed.tsv.
- Actual draft code found in TWO sibling trees:
  - vm-drafts/b031 @ af539e6, crates/fo3_gamebryo_core/src/b031_staging_b.rs —
    carries drafts for ALL 8 rows (range_table_lookup, shell_sort_and_trim, ref_swap,
    candidate_better, combat_action_descriptor, task_flag_calls_first/second,
    placement_* helpers + advance_spin_angle).
  - vm-drafts/wv-m46 @ b8e073f, crates/fo3_gamebryo_core/src/staging_m46_d.rs —
    duplicate drafts for 0078b930 (range_table_lookup), 00796730
    (register_state_entries_type1), 00796c00 (register_state_entries_type2);
    cross-checked, identical traces to the b031 versions.
- landed.tsv's pointer for 00794c40 (S2-GEN-ACC-4-*.md) is a dead end: those files
  mention the VA only as a vtable neighbour of another row. The real draft is
  b031's ref_swap.
- Canon source read in full: f3_decomp/src/f3staging/f3blk_00780000_o2_2.cpp.
  Ledger traces agree with the canon bodies element-for-element for all 8 rows.

## Element-v1 records and verdicts

### 0078b930 — range_table_lookup (b031_staging_b.rs:4; dup m46_d:309) — (a) MATCHED AS DRAFTED
Canon: FOR i=0..4; IF index>=starts[i] && index<ends[i]; SWITCH(i) RET i (0..3),
default RET -1 (unreachable, i<4); after loop RET -1.
Draft: for i in 0..4 { if index>=starts[i] && index<ends[i] { return i } } -1.
Switch returns exactly i for every reachable i → trace identical (order, conditions,
constants). Class (a) flip-ready.

### 00796730 — task_flag_calls_first (b031:92; dup m46_d register_state_entries_type1) — (a) MATCHED
Canon call sequence (map, key, value): first(3,0), first(8,0), second(5,1),
second(6,0), second(11,0), second(10,0), third(0,1).
Draft (map index 0=first,1=second,2=third): (0,3,0),(0,8,0),(1,5,1),(1,6,0),
(1,11,0),(1,10,0),(2,0,1) — identical order/args in both draft copies.
(Base-ctor chaining is not an element of the ledger trace.) Class (a) flip-ready.

### 00796c00 — task_flag_calls_second (b031:105; dup m46_d register_state_entries_type2) — (a) MATCHED
Canon: preconditions(3,0),(8,0); effects(5,1),(11,3),(10,3); values(0,1).
Draft (0=preconditions,1=effects,2=values): (0,3,0),(0,8,0),(1,5,1),(1,11,3),
(1,10,3),(2,0,1) — identical in both draft copies. Class (a) flip-ready.

### 00796180 — combat_action_descriptor (b031:82) — (a) MATCHED
Canon: ASN actionType=type; ASN descriptor=TABLE[type].value (in this order).
Draft: returns (action_type, table[action_type].clone()) — both assignments, same
order, index by type; the .value projection is the table element type at the seam.
Class (a) flip-ready.

### 0078c970 — shell_sort_and_trim (b031:15) — DIFFERS → fixed by me (class b)
Canon trace: CALL lock.acquire(0) FIRST; last=count-1; h: FOR(h=1;h<=last/9;h=3h+1);
FOR(;h>0;h/=3) FOR(i=h;i<=last;i++){ j=i; value=items[i]; WHILE(j>=h){ prev=items[j-h];
keyValue=value.key(player,0,0); keyPrev=prev.key(player,0,0) (recomputed EVERY
iteration, value-then-prev order); IF(!(keyValue<keyPrev)) BREAK; items[j]=items[j-h];
j-=h } items[j]=value }; WHILE(this && count>limit){ items[count-1]=0; count-- };
CALL lock.Unlock() LAST.
Draft matches every sort/trim element (h sequence, inner while, break condition,
key recomputation order, null-assign-then-decrement trim; its `last<1` guard is
trace-equivalent — canon's loops no-op in that range; the `this&&` null check has
no Rust counterpart and no behavioural effect).
DIFF: the two lock CALL elements (acquire first, unlock last) are absent from the
draft. FIX: added acquire/unlock seam closures in canon positions (see commit).

### 00794c40 — ref_swap (b031:70) — DIFFERS → fixed by me (class b)
Canon trace: oldValue=field; IF(oldValue != value){ IF(oldValue!=0) CALL
oldValue.release(); ASN field=value; IF(value!=0) CALL InterlockedIncrement(value+0x18) }.
Draft computed only the three decision flags (changed / released_old / increfed_new)
— the conditions match exactly (incl. all-false when old==new), but the CALL
elements and the assignment, and their order (release → assign → incref), were not
represented at all. FIX: ref_swap now takes release/assign/incref seam closures and
performs them in canon order, returning the same RefSwap record (see commit).

### 00791300 — candidate_better (b031:77) — PARTIAL → fixed by me (class b)
Canon trace: IF(!list.IsEmpty()){ best=FLT_MAX; found=0; FOR(node=&list;node;node=node->next){
entry=node->item; IF(entry && entry->kind()==6){ sub=entry->sub; IF(sub && entry->score<best){
owner=sub->owner; IF(owner && owner->id()==target && predicate(value)){ best=entry->score;
found=entry } } } } IF(found){ CALL found->activate1(); CALL found->activate2(); RET true } }
RET false. Condition evaluation order: kind → sub → score<best → owner → id==target → predicate.
Draft candidate_better captures ONLY the per-entry predicate, in the correct order
(kind==6 && has_sub && score<best && owner_matches && value_ok). The list walk,
best/found updates, the two activation calls and the return values had NO draft
anywhere in the evidence chain. FIX: added search_and_activate_best implementing
the full walk from the canon trace with lazily-evaluated seams (predicate called
only after all earlier conditions pass, as in canon) (see commit).

### 00785750 — placement_* helpers (b031:111–137) — (c) NAMED HOLD
The six drafted helpers each match their canon sub-traces exactly:
- advance_spin_angle: advance branch — IF(angle!=0) angle+=asin(min(1, span*0.5/placeDist));
  used=angle (MakeZ/unk7ac seam); angle+=asin(min(1, span*0.5/placeDist));
  IF(angle>full_turn) angle-=full_turn. Draft identical.
- placement_tries: tryAround ? 10 : 0 ✓. placement_step_angle: (i-1)*(6.2831855/tries) ✓.
- placement_pullback: hitLen - span/2.0 ✓. placement_lift: min(64, span/2.0) ✓
  (canon Min2(64,x) selects the smaller, same as draft).
- placement_clear: (flatLen - span/2.0) - minGap > 0.0 ✓.
HOLD REASON: the main body has no draft anywhere in the evidence chain — span/
minGap/placeDist computation, eye/aim acquisition, the tries loop with the ray
cast, the clear/ghost-overlap test and the not-placed fallback exist only as the
helpers above. Completing it means authoring the whole seam structure for the
ray-cast/phantom lifecycle, i.e. new drafting work, not a trace fix. Named hold:
"00785750 main placement body undrafted (helpers verified); needs a drafting lane".

## Fixes / tests / commit
- Fixes (all in vv-05 clone, crates/fo3_gamebryo_core/src/b031_staging_b.rs):
  0078c970 lock seams; 00794c40 ref_swap seam execution in canon order;
  00791300 search_and_activate_best full walk. No decompiler identifiers
  introduced (diff grepped for FUN_/DAT_/Cls_: none).
- Scoped test (real result): flock -w 1800 ~/workspace/.cargo-build.lock,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=clone/.vv05-target (deleted after):
  `cargo test -p fo3_gamebryo_core --lib b031_staging_b` → 5 passed, 0 failed
  (range_table, shell_sort_trims, swap_and_candidate, search_best_activates_smallest,
  placement_math). First attempt failed to compile on a test-helper closure move;
  fixed the test helper (Rc-shared call log) and re-ran green.
- Commit: 79c763a (local only, never pushed). Working tree clean.

## Summary for coordinator
- (a) matched as drafted, flip-ready: 0078b930, 00796180, 00796730, 00796c00 (4 rows)
- (b) fixed by me — needs independent RA, NOT flip-ready on my word:
  0078c970, 00794c40, 00791300 (3 rows)
- (c) named hold: 00785750 — main placement body undrafted; six helpers verified
  matching. Needs a drafting lane for the body.
- Flip prerequisites per VERIFICATION.md §4: for the (a) rows this file's scoped
  test is green (above) and judge (VV-05) ≠ implementers (B031 / WV-M46 lanes).
