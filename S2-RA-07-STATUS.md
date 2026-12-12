# S2-RA-07 STATUS — independent re-audit of VV-05 fixes (canon file src/f3staging/f3blk_00780000_o2_2.cpp)

Lane: RA-07 (independent re-audit; did not implement the fixes).
Target clone: ~/workspace/openfallout3/vm-drafts/vv-05 @ commit 79c763a
Port file: crates/fo3_gamebryo_core/src/b031_staging_b.rs
Ledger: ~/workspace/openfallout3/audit/chunks/ledger-G020.tsv (lines 393, 395, 396)
Canon source: f3_decomp/src/f3staging/f3blk_00780000_o2_2.cpp
Rows in scope (exactly 3): 0078c970, 00794c40, 00791300.
Method: element-v1 records built independently from the ledger canon traces AND the
canon source bodies, compared element by element against the port final form.
Read-only audit + scoped test run only; no code edits, no commits.

## Progress
- [x] RULES.md and handover-pack/VERIFICATION.md read.
- [x] VV-05 status record read (judgement formed independently below).
- [x] Ledger traces for the 3 rows extracted; canon bodies read in full.
- [x] Port final form read in full.
- [x] Scoped test run (green, see below).
- [x] Verdicts finalised.
- [x] Commit scope checked: 79c763a touches only b031_staging_b.rs
      (127 insertions, 6 deletions); no decompiler identifiers in the port file
      (grep for the forbidden prefixes: 0 hits). Working tree clean; no code
      edited and nothing committed by RA-07.

## Element-v1 record — 0078c970 (shell sort and trim over the actor list)

Canon side (ledger line 393 + canon body, ActorList method):
1. CALL lock acquire(0) — FIRST element.
2. ASN last = count - 1.
3. FOR h: init h=1; cond h <= last/9; step h = 3*h + 1; empty body.
4. FOR (; h > 0; h /= 3):
   FOR i: init i=h; cond i <= last; step i++:
     ASN j = i; ASN value = items[i].
     WHILE (j >= h):
       ASN prev = items[j-h];
       ASN keyValue = value key(player-global, 0, 0) — recomputed EVERY iteration;
       ASN keyPrev = prev key(player-global, 0, 0) — recomputed EVERY iteration,
         value-then-prev order;
       IF (!(keyValue < keyPrev)) BREAK;
       ASN items[j] = items[j-h]; ASN j -= h.
     ASN items[j] = value.
5. WHILE (this && count > limit-global): ASN items[count-1] = 0; ASN count--.
6. CALL lock Unlock() — LAST element.

Port side (shell_sort_and_trim, b031_staging_b.rs:18-61):
1. acquire(0) called as the first statement. MATCH.
2. last = items.len() as i32 - 1 (len models count at the seam). MATCH.
3. while h <= last/9 { h = 3*h + 1 } with h init 1. MATCH (same integer-division
   semantics; the port's `last < 1` guard only skips ranges where the canon loops
   provably no-op: h-loop leaves h=1, outer loop's inner i-loop range is empty;
   trim and unlock still execute, as in canon).
4. while h > 0 { i from h while i <= last { j=i; value=items[i] clone;
   while j >= h { prev=items[j-h] clone; kv = key(value); kp = key(prev) —
   both recomputed every iteration, value-then-prev order;
   if !(kv < kp) break; items[j] = items[j-h] clone; j -= h } items[j] = value;
   i += 1 } h /= 3 }. MATCH element-for-element (condition, break position,
   assignment order, iteration order).
5. while items.len() > limit { items[len-1] = None; truncate(len-1) } —
   null-assign THEN decrement, in canon order, condition re-evaluated each pass.
   MATCH (the `this &&` null check has no Rust counterpart and no behavioural
   effect, as VV-05 also noted).
6. unlock() called as the last statement, after the trim loop. MATCH.

Fix scrutiny: the two lock CALL elements VV-05 added sit in exactly the canon
positions (acquire before `last` is computed; unlock after the trim loop) and no
other element moved. Verdict below.

## Element-v1 record — 00794c40 (reference swap)

Canon side (ledger line 396 + canon body):
1. ASN oldValue = field.
2. IF (oldValue != (ptr)value):
   a. IF (oldValue != 0) CALL oldValue release().
   b. ASN field = value.
   c. IF (value != 0) CALL InterlockedIncrement(value + 0x18).

Port side (ref_swap, b031_staging_b.rs:76-94):
1. old/new are the seam values of field/value.
2. If old == new: early return with all three record flags false and NO seam
   calls — canon likewise performs no release, no assignment, no increment in
   this case (all are inside the outer IF). MATCH.
3. If old != new: if old != 0 { release(old) }; assign(new) unconditionally;
   if new != 0 { incref(new) } — call order release → assign → incref, exactly
   canon order (a) → (b) → (c). MATCH. The +0x18 offset lives inside the incref
   seam, whose argument is `value` itself, as in canon.
4. Returned record flags: released_old = (old != 0), increfed_new = (new != 0),
   changed = true — the same decision outcomes the canon conditions produce.
   MATCH.

Fix scrutiny: the draft's decision-only computation is now backed by the actual
CALL/ASN elements executed in canon order; conditions unchanged and correct
(including old == new == 0 producing no calls). Verdict below.

## Element-v1 record — 00791300 (search list, activate best)

Canon side (ledger line 395 + canon body):
1. IF (!list.IsEmpty()):
   ASN best = FLT_MAX; ASN found = 0.
   FOR (node = &list; node; node = node->next):
     ASN entry = node->item.
     IF (entry && entry->kind() == 6):
       ASN sub = entry->sub.
       IF (sub && entry->score < best):
         ASN owner = sub->owner.
         IF (owner && owner->id() == target && predicate(value)):
           ASN best = entry->score; ASN found = entry.
   IF (found): CALL found->activate1(); CALL found->activate2(); RET true.
2. RET false.
Condition evaluation order: entry → kind==6 → sub → score<best → owner →
id==target → predicate (predicate last, short-circuited).

Port side (search_and_activate_best, b031_staging_b.rs:117-147):
1. if list_empty { return false } — canon's empty case falls straight to
   RET false. MATCH.
2. best = f32::MAX (= FLT_MAX); found = None. MATCH.
3. for (index, entry) in entries.iter().enumerate() — list order preserved.
   if entry.kind == 6 && entry.has_sub && entry.score < best — Rust && is
   left-to-right short-circuit: kind → has_sub → score<best, canon order. MATCH.
   if let Some(owner) = entry.owner_id { if owner == target && value_ok() {
   best = entry.score; found = Some(index) } } — owner existence, then
   id==target, then the predicate call: the predicate seam is invoked ONLY after
   every earlier condition has passed, exactly the canon short-circuit order.
   best-assign before found-assign, canon order. MATCH.
4. if let Some(index) = found { activate_first(index); activate_second(index);
   return true } — the two activation CALL elements in canon order on the found
   entry (index is the seam handle for the entry). MATCH.
5. Falls through to false when nothing found. MATCH.

Fix scrutiny: the full walk, best/found updates, both activation calls and both
return values are present and in canon order; the pre-existing per-entry
predicate helper (candidate_better) keeps the same condition order. Verdict below.

## Scoped test (run by RA-07, real result)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR=clone/.ra07-target (deleted after the run),
  cargo from the pinned toolchain bin dir,
  `cargo test -p fo3_gamebryo_core --lib b031_staging_b`.
- Result: 5 passed, 0 failed, 0 ignored (1037 filtered out) — range_table,
  placement_math, search_best_activates_smallest, shell_sort_trims,
  swap_and_candidate. This independently reproduces VV-05's reported result.
- Test-evidence notes: shell_sort_trims asserts the seam call order is exactly
  [acquire, unlock] with acquire argument 0; swap_and_candidate asserts the
  seam call sequence [(release,1),(assign,2),(incref,2)] and no calls when
  old == new; search_best_activates_smallest asserts the predicate seam is
  called exactly twice (only for entries passing all earlier conditions) and
  the activation order [(first,3),(second,3)]. These assertions back the
  trace claims above rather than merely the return values.

## Verdicts (RA-07, independent of VV-05)
- 0078c970 — PASS. Full element 1:1 match, including the added lock acquire(0)
  as the first element and unlock as the last element, around an unchanged,
  element-identical sort/trim computation.
- 00794c40 — PASS. Full element 1:1 match: conditions identical, and the
  release → assign → InterlockedIncrement seam calls now execute in canon
  order (previously only decision flags were computed).
- 00791300 — PASS. Full element 1:1 match: complete list walk with
  best=FLT_MAX init, best/found updates in canon order, canon short-circuit
  condition order (predicate evaluated only after kind/sub/score/owner/id all
  pass), the two activation calls in canon order, and true/false returns in
  the canon positions.

## Summary for coordinator
- 3 of 3 rows PASS on independent element-level re-audit; scoped test green
  (5 passed / 0 failed, run by RA-07). Per VERIFICATION.md §4 the flip
  prerequisites for these 3 rows are now met from the RA side: element-level
  re-audit record = this file, scoped test green, judge (RA-07) ≠ fixer
  (VV-05) ≠ original drafters. RA-07 made no ledger changes (read-only lane).
