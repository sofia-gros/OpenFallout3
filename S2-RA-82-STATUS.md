# S2-RA-82 — Independent re-audit of VV-72 "match" rows (wv-b07, f3blk_00540000_o2.cpp)

- Lane: RA-82 (judge only; no port-code edits, no ledger flips, no push, no PC work)
- Primary audit: VV-72. Scope: the 425 rows of `src/f3staging/f3blk_00540000_o2.cpp` that VV-72 classified `stage2_verdict=match` with `primary_draft_source=step2-scratch-wv-b07/drafted.tsv`.
- Draft audited: crate `wv_b07_540000` in `step2-scratch-wv-b07/crate/` (modules m01-m52), verified byte-identical to the FIN placement in `vm-drafts/wv-b07/crates/fo3_gamebryo_core/src/wv_b07/` except lib.rs/mod.rs registration.
- Method: every row re-traced element-by-element against the canon decompiled body (condition evaluation and order, iteration, assignment/calculation/call order, side effects, constants, f32/f64 precision, integer promotion, truncation points). Field modelling credited only where a real-path producer computes the same value (00ae2490 rule); seam folds checked line by line. VV-72 conclusions were not adopted; each verdict is from my own trace.
- Completeness: verdicts.tsv holds exactly the 425 target rows - cross-checked against vv-72/classification.tsv (no missing, no extra, no duplicates).

## Totals

- PASS: 407
- MISMATCH: 18
- HOLD: 0
- Total: 425

The 407 PASS rows are flip-ready for the MG lane. The 18 MISMATCH rows below must NOT be flipped; each carries the elements a fix must supply (full text in ra-82/verdicts.tsv).

## MISMATCH rows (18)

### 00544390 (m01)
canon: flag&1 branch calls object->Part() and only calls part update if(part) non-null; port emits part-update unconditionally with no part-presence seam input - the Part() null gate element is dropped. FIX: add part_present seam; emit part-update only when true

### 00554c90 (m02)
canon returns object->FUN_00824a50(singleton) result pointer; port returns constant Some(1) with no callee-result seam input - return value fabricated, not computed. FIX: take callee result as seam input and return it

### 005422c0 (m08)
canon: a null owner item falls back to the passed object's Get() for the mid resolution (m = item ? item->Get() : obj->Get()); port treats a None slot as skip (continue) and has no passed-object fallback seam at all - the null-item fallback path is dropped. FIX: add per-slot fallback chain input for null items (obj mid/inner/cast) and only skip when that chain also fails

### 00546070 (m08)
canon copies this data pointer and flag0C byte into the clone before CopyFrom; port takes neither value as input and returns constant Some((0,0)) regardless of the source values - the copied data/flag elements are fabricated zeros. FIX: take data and flag0C as inputs and return them as the clone's fields

### 00559c90 (m12)
in-place insert branches are broken: they never grow the Vec. Counterexample (verified by stepping the code): values=[0,1,2,3], at=2, count=3, value=9 with sufficient capacity - canon yields [0,1,9,9,9,2,3] (len 7); port short-tail branch yields [0,1,9,9,3] (len 5, tail element lost). Long-tail branch likewise loses the last count elements (drain/extend is a no-op, fill overwrites live tail data). Only the realloc branch is correct. FIX: rebuild in-place branches to actually insert count copies at `at` shifting the tail (e.g. splice/resize), preserving canon branch selection and growth policy

### 005400f0 (m14)
canon writes the cast form pointer into the *ref out-param (and *ref=0 for non-0x1C kinds); port's TokenRead return carries kind/offset/length/has_ref but no ref value at all, and the entry seam is only (has_ref, ref_set) bools - the *ref output element is dropped (only its null-ness affects the in-body error branch). FIX: carry the entry ref identity (Option<id>) through the seam and return it in TokenRead (None for other kinds)

### 00541a00 (m15)
multi-result selection counting differs: canon decrements `selected` in the for-update for EVERY node (data-bearing or not) and copies only if the node at that full-list position has data (selected is unsigned, wraps past 0, so a data-less node at the target position means no copy at all, still returning true); port decrements only on data-bearing nodes and always copies the (draw%count)-th data node. Counterexample: matches=[None,Some(a),Some(b)], draw%2=0 -> canon copies nothing, port returns Some(a). FIX: iterate all nodes decrementing per node; copy only when the countdown reaches 0 on a data-bearing node

### 0055e560 (m17)
two element-order/state drops: (1) canon restores the saved TLS error BEFORE the error log call (err read, tls_err29c = saved, then if(err) log); port emits the log event before its restore-tls-error event - the assignment/call order is swapped. (2) canon clamps the global counter to 0 after both the increment and the decrement when negative; port traces inc/dec but models no counter state and no clamp stores. FIX: move restore before the log event; model the counter with both clamp stores

### 00552d40 (m20)
successor fix-up is unconditional in port but conditional in canon: canon reads list->data[idx] after erase+compact and only when that successor is non-null does it write successor->prev48 and clear this prev48 (parent44=0 is unconditional, port matches that part). Port has no successor-existence input (next_has_flag conflates absent with flag-clear) and always emits the fix + clear-own-prev. FIX: add next_exists seam; gate both the successor write and prev48=0 on it

### 005535e0 (m20)
parent/previous remap fallback dropped: canon clone->parent = (map hit && mapped) ? mapped : parent - the ORIGINAL parent/previous values on a miss; port takes neither original as input and returns None on any miss. FIX: take original parent/previous ids as inputs and return them when the map misses or maps to null

### 00541e80 (m23)
canon stores the resolved pointer back into each field (unk6C = dynamic_cast(lookup(id)) etc., including null when lookup/cast fails); port takes fields as &mut but never writes them - all six fields keep their stale stored ids after the call. FIX: write the resolved result (or None on failure) back into each field, in the canon order 6C,68,80,7C,A0,A4

### 00547010 (m28)
entry-count equality is not enforced: canon compares node->FUN_0049fa20() against peer->FUN_0049fa20() and returns 1 on any count mismatch before the pairwise walk; port only walks the pairs seam - if the other list is LONGER, the extra entries never appear in pairs and port returns 0 where canon returns 1 (the one-sided (true,false) arm only catches other-shorter). FIX: take both entry counts (or the other count) as an input and return 1 when they differ, before the walk

### 00545380 (m32)
type 1 / type 2 payload-presence test is wrong: canon writes TNAM text only when GetNoteText() is non-null and XNAM only when GetNoteTexture() is non-null; port's type-1 and type-2 arms test payload.first().is_some() (outer slice Option) instead of the flattened inner Option used in its own type-0/3 arms - with payload = [None] (payload absent) port emits write-text:TNAM / write-xnam events canon never emits. FIX: use payload.first().copied().flatten().is_some() (or an explicit present flag) in arms 1 and 2

### 0054d590 (m42)
in the DATA 24-byte legacy branch the endian conversion is applied to the wrong side of the scatter: canon calls data.FUN_54d230() on the temporary 24-byte struct BEFORE assigning its fields into m_data (unk10/14/19/18/00/04/08), but the port emits/executes its endian-fix step AFTER the scatter-data24 step (a single shared post-branch endian-fix for all three size shapes). FIX: in the size == 0x18 / base+0x18 branch, run the endian fix on the 24-byte temp before the scatter; keep post-read conversion only for the two full-size branches (FUN_54d260 on m_data)

### 00543df0 (m44)
two elements: (1) canon reads the captured TLS error into a local and RESTORES the saved error into TLS BEFORE the conditional error log (FUN_00887da0); the port emits log:inititem-errors BEFORE restore-tls-error - same order swap as 0055e560. (2) Canon clamps the global counter DAT_0116d6bc to 0 after BOTH the InterlockedIncrement and the InterlockedDecrement when negative; the port's inc-counter/dec-counter steps model no counter value or clamp at all. FIX: move the restore before the log step and carry the counter state with the negative clamp after each inc/dec

### 00555360 (m45)
fast-path return value is fabricated: canon returns actor->unk1c->v094(actor), a pointer that may be null, but the port returns constant true for the fast path with no input seam carrying the v094 result - a null v094 result would return null in canon, true in the port. FIX: take the fast-path result's null-ness (or the node identity) as an input and return it

### 00545660 (m49)
the current note type is stateful across the chunk loop but the port freezes it: canon's DATA chunk calls ChangeNoteType(type), mutating m_noteType, and the default arm dispatches SNAM/TNAM/texture chunks on the CURRENT type - a DATA chunk mid-file changes where later SNAM/TNAM data goes (type 0: SNAM->6C; type 3: SNAM->70, TNAM->6C). The port takes note_type as an immutable parameter, its TypeByte arm only emits an event, and Sound/Text arms keep dispatching on the pre-loop type. FIX: carry note_type as mutable state updated by the TypeByte chunk (chunk must carry the new type byte) and dispatch the default arm on the current value

### 00556050 (m49)
create-path return value contradicts canon: canon returns the anim object pointer in BOTH paths - the existing one, or the newly created FUN_00470fd0 (non-null) after actor->Set(result). The port returns true for the existing path but false for the create path, so a caller testing the result for null-ness/non-null-ness sees the opposite of canon on every create. FIX: return true (non-null) for the create path as well, or return an explicit enum whose non-null case covers both paths

## Test backing (own run)

- Command: `cargo test` in `step2-scratch-wv-b07/crate/`, under `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` under `ra-82/` (deleted after the run).
- Result read from `ra-82/test.log`: unit tests 23 passed / 0 failed / 0 ignored; doc-tests 0. Exit code 0.
- Note: the crate test suite is a scratch smoke suite; the PASS verdicts above rest on the element-level traces, not on these tests.

## Files

- `ra-82/verdicts.tsv` - per-row verdicts with trace notes / fix specs (425 rows).
- `ra-82/test.log` - own cargo test log.
- `ra-82/compact/m01.txt` ... `m52.txt` - audit extracts (canon body + port segment per VA) generated by `ra-82/extract.py`.

## Notes

- Recurring defect patterns among the 18 MISMATCHes: dropped conditional gates with no seam input (00544390, 00547010, 00552d40), fabricated constant return values with no callee-result seam (00554c90, 00555360, 00556050), dropped out-param / store-back elements (005400f0, 00541e80, 005535e0, 005422c0, 00546070), swapped operation order around TLS error restore + missing counter clamps (0055e560, 00543df0), a vector insert that loses elements in the in-place branches (00559c90), a selection counter that decrements on the wrong subset (00541a00), a payload-presence test on the wrong Option level (00545380), an endian fix applied after instead of before a field scatter (0054d590), and chunk-loop state (note type) frozen instead of carried (00545660).
- UB corners in canon (alloc-fail null stores/derefs, null-advance, OOB tail, null-reference log deref) were recorded in the per-row notes and not required to be reproduced, per the standing UB rule.
