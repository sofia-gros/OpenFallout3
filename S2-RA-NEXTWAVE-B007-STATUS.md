# S2-RA-NEXTWAVE-B007 — STATUS: COMPLETE (independent re-audit, VM-only, read-only on draft tree)

- Target: draft commit 0c3b8a4, branch `nextwave-b007-draft`
  (~/workspace/openfallout3/step2-scratch-nextwave-b007/work, tree verified clean after audit).
- Method: every queue row's ledger field-5 element trace (audit/chunks/ledger-*.tsv)
  compared element-by-element against nextwave_b007_a..e.rs (condition evaluation + order,
  iteration count/order, assignment/computation/call order, side effects, constants).
- Suite re-run by this lane (flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR,
  deleted after): **1031 passed / 0 failed** — lane's claim confirmed exactly
  (baseline 1013 + 18 new B007 tests).
- Test independence: CONFIRMED. The 18 new tests assert independent literals taken from
  the traces (128.0 default, 0x13, 0x1238/0x1cc, selector case tables, mode table,
  grow index+amount = 5, descriptor IDs/categories), not values computed from the impl.
  (One weak test noted: `face_test_sentinel` asserts only that the return is in 0..4.)

## Totals (80 queue rows)
- Implemented claimed 65 → **PASS 52 / FAIL 13** (named divergent elements below).
- Partial 2 → both confirmed PARTIAL, not flip-eligible (G060:144 reason corrected, below).
- Holds 13 → all 13 confirmed honestly reasoned, none flip-eligible.

## FAIL rows (13) — exact divergent element
1. **ledger-G029.tsv:319** (heightfield_collide_spheres) — ITERATION ORDER REVERSED.
   Trace: `sphere = input.m_spheres; FOR(i=num-1..0; sphere++, j++, i--)` — spheres are
   consumed FORWARD (sphere++ from element 0), outputArray[j] written in forward order.
   Draft walks `spheres[len-1]` first and writes outputs[0] from the LAST sphere.
2. **ledger-G031.tsv:102** (convex_face_test) — RETURN SCAN OVERREADS. Trace returns the
   first positive of ad[0], ad[1], ad[2] ONLY, else -1. Draft scans all 4 distances and
   can return 3, a value the canon never returns.
3. **ledger-G031.tsv:350** (build_hull_planes) — SUPPORT-CALL ARGUMENT. For the flipped
   direction the trace builds normal = (-dir.x,-dir.y,-dir.z,-dir.w) with dir.w = 0, so
   support() receives w = 0. Draft flips the already-written plane normal, passing
   w = previous plane's d (=-normal.w) into support().
4. **ledger-G033.tsv:121** (build_and_dispatch) — RETURN VALUE HARDCODED. Trace:
   `RET FUN_00b1e2f0(value, &node)` (callee result). Draft returns literal `true`;
   the dispatch result is not even modelled as a seam.
5. **ledger-G042.tsv:30** (resolve_reference_list, head-part list) — MISSING CALL.
   Trace's first statement is `m_kTexSwap.FUN_00458ea0(this)`; draft has no counterpart.
6. **ledger-G042.tsv:32** (resolve_reference_list + singles) — MISSING CALL.
   Trace ends the body with `m_kSounds.FUN_0044e680(this)` before FUN_00454240(1);
   draft has no counterpart. (List loop and the sound/topic/speaker singles otherwise match.)
7. **ledger-G043.tsv:38** (forward_with_local) — RETURN VALUE HARDCODED. Trace:
   `RET FUN_00c80c00(a1, &local, a2, 0)`. Draft returns `a1`.
8. **ledger-G046.tsv:6** (write_state_buffer) — FINAL WRITE ELEMENT TRUNCATED. Trace's
   last buffer write is `FUN_006e1830(text, size=4)` — 4 text BYTES. Draft's output model
   records only `(scratch[0] as i32, size)`, i.e. byte 0 alone; bytes 1..3 are lost.
   (Write order/sizes before that point, value_c = state-0x1c else 4, fixed size 4: match.)
9. **ledger-G046.tsv:8** (forward_input_state) — RETURN VALUE WRONG. Trace is the
   XInputGetState thunk: `RET XInputGetState(dwUserIndex, pState)` (API result).
   Draft returns its `state` argument and discards user_index; the API call is unmodelled.
10. **ledger-G051.tsv:46** (validate_script_name_tables) — RETURN ELEMENT DROPPED.
    Trace ends `RET this`; draft returns (). (Both count checks 0x1238/0x1cc and the
    literal warning strings match exactly.)
11. **ledger-G051.tsv:72** (validate_texture_name) — RETURN VALUE HARDCODED. Trace:
    `RET FUN_00a5ba40(pkTex)`. Draft pushes an event and returns literal `true`.
12. **ledger-S033.tsv:136** (init_descriptor_table_a) — ENTRY[1] CACHED VALUE ERASED.
    Trace: entry at DAT_01064d18 gets `cached = cached` and keeps it. Draft first writes
    entries[1].cached = cached, then overwrites the whole entry with
    `DescriptorEntry{ ..Default::default() }`, resetting cached to 0.
13. **ledger-S033.tsv:187** (init_descriptor_table_b) — same defect as :136
    (entry at DAT_01065cf0 loses its `cached` the same way).

## Adjudication (1) — descriptor name tokens (S033:136 / S033:187)
The trace's name element is itself an address token (`ASN name = DAT_00e44aa4` etc.);
the string CONTENTS are not elements of these rows' traces, so there is nothing further
to prove at row level. The draft's caller-supplied-token representation is therefore
FAITHFUL for flip purposes (token identity + slot position are the trace elements, and
both are reproduced in the correct order for all 4/5 names). The name representation is
NOT the blocker for these rows — they are excluded from the flip-eligible list solely
because of the cached-value defect (FAIL #12/#13 above). Once that is fixed, both rows
are flip-eligible without waiting for string-table extraction.

## Adjudication (2) — held Havok rows near the modernization boundary
CONFIRMED: HOLD (in scope), NOT modernization-layer, for all five:
ledger-G028.tsv:447, ledger-G028.tsv:448, ledger-G031.tsv:150, ledger-G031.tsv:151,
ledger-G032.tsv:202. Per RULES.md the modernization exception is by category/role
(rendering internals, bit width, allocator internals, CPU-thread execution substrate,
speed internals) and explicitly keeps game-visible computation — physics movement and
collision — in scope even inside a base library. These rows ARE the physics step:
:447 drives the step (deltaTime, solver-info scaling, island counts), :448 partitions
active simulation islands (determines solver grouping), :150/:151 are GSK collision
(当たり判定そのもの), :202 is the constraint solver main loop. Only their threading
substrate (job-queue mechanics inside :447) is modernization-flavoured; the rows as
whole functions are game-visible physics computation, and widening the exception to
cover them is exactly the convenience-expansion RULES.md forbids. Their traces are
also long/truncated over unmodelled Havok types, so the holds are doubly justified.

## Partials (2) — verified
- **ledger-G060.tsv:144** — PARTIAL confirmed, NOT flip-eligible. Landed portion proven:
  count_keys_in_range matches the trace's counting loop exactly (stride from
  DAT_011f3758[idx], `!(v < min)` gate, `> max` break, count++), and the a2==4
  3-channel recursion shape is drafted via G060:145's function. REASON CORRECTED:
  the lane said the remainder is "not in the trace (truncated at the callback lookup)" —
  that is wrong; the trace is complete through the alloc/copy-callback section and the
  a2==4 allocation + SetChannelValues block. The remainder is trace-PRESENT but
  unimplemented (allocation, SetChannelValues, copy loop with `*dst = *pfValue - afMin`).
  Partial verdict stands; the stated reason does not.
- **ledger-G060.tsv:93** — PARTIAL confirmed, NOT flip-eligible. Landed portion is the
  BlendItem field model only (weight/normalizedWeight/priority/easeSpinner/
  lastEvaluationTime/interpolator — all present in the trace's CopyMembers field list);
  no CopyMembers function (base copy, new array, per-item MakeClone with refcount
  assignment, interpCount/single* copies) exists in the draft. Honestly declared.

## Holds (13) — all confirmed honestly reasoned, none flip-eligible
ledger-G017.tsv:317 (bound-object creation over unmodelled form/reference subsystem),
ledger-G017.tsv:328 (17.5 KB state machine over unmodelled process/singleton types),
ledger-G019.tsv:143 (LowProcess package update; trace truncated mid-body — verified,
ends mid-statement), ledger-G020.tsv:390 (player cell transition over unmodelled
cell/world singletons), ledger-G020.tsv:394 (disabled-reference list over unmodelled
reference types), ledger-G028.tsv:447 / :448 (see adjudication 2),
ledger-G031.tsv:150 / :151 (GSK over unmodelled cache types; traces end mid-flow),
ledger-G032.tsv:202 (20 KB solver trace, truncated), ledger-G041.tsv:344 and
ledger-G041.tsv:425 (CRT static-init / static-teardown family; traces are short and
complete, but the hold follows the established B003 CRT-family precedent — conservative
and honestly declared; these are CRT runtime registration/teardown, not game
computation, and are candidates for a future modernization-layer classification
decision by the coordinator, NOT for a flip from this draft), ledger-G043.tsv:73
(trace verified garbled: declaration fragments only, no trustworthy body).

## PASS rows (52) — flip-eligible list (ledger:line)
ledger-G017.tsv:313, ledger-G017.tsv:325, ledger-G018.tsv:192, ledger-G018.tsv:193,
ledger-G019.tsv:73, ledger-G019.tsv:99, ledger-G019.tsv:215, ledger-G025.tsv:160,
ledger-G025.tsv:207, ledger-G029.tsv:241, ledger-G031.tsv:63, ledger-G031.tsv:145,
ledger-G032.tsv:90, ledger-G033.tsv:140, ledger-G033.tsv:450, ledger-G033.tsv:451,
ledger-G041.tsv:345, ledger-G041.tsv:359, ledger-G041.tsv:361, ledger-G041.tsv:394,
ledger-G041.tsv:395, ledger-G041.tsv:427, ledger-G042.tsv:51, ledger-G042.tsv:123,
ledger-G042.tsv:131, ledger-G042.tsv:159, ledger-G042.tsv:308, ledger-G042.tsv:309,
ledger-G043.tsv:9, ledger-G043.tsv:16, ledger-G043.tsv:19, ledger-G043.tsv:71,
ledger-G046.tsv:5, ledger-G046.tsv:7, ledger-G046.tsv:9, ledger-G046.tsv:10,
ledger-G046.tsv:12, ledger-G046.tsv:17, ledger-G051.tsv:7, ledger-G051.tsv:140,
ledger-G051.tsv:159, ledger-G051.tsv:165, ledger-G060.tsv:94, ledger-G060.tsv:145,
ledger-G060.tsv:409, ledger-G060.tsv:410, ledger-G061.tsv:107, ledger-G061.tsv:112,
ledger-G061.tsv:407, ledger-G061.tsv:416, ledger-G061.tsv:417, ledger-G061.tsv:438.

Notes on PASS rows with parameter-supplied constants (value not present in the trace
itself, modelled as caller seam, consistent with prior RA precedent):
G031:145/G031:63 exact; G031:102's sentinel flt_00db38b8 is a parameter in the draft
(that row FAILs on the return scan, not the sentinel); G046:17 evaluate_noise assumes
DAT_01012070 = 1.0 for fractionMinusOne and reads gradients via the 258-entry copies —
numerically identical to the trace's work-array indexing for all indices < 256, which
are the only indices the & 255 masking can produce.

## Summary for coordinator
- Flip-eligible: **52 rows** (list above). Do NOT flip the 13 FAIL rows, 2 partials,
  or 13 holds.
- Defect pattern worth a fix wave: 4 rows (G033:121, G043:38, G046:8, G051:72) hardcode
  or misroute the return value where the trace returns a callee's result — a systematic
  seam-modelling shortcut; plus 2 rows (G042:30/:32) silently drop a bookkeeping call
  (m_kTexSwap / m_kSounds). All are small, localised fixes.
- No ledger edits, no flips, no draft-tree modifications made by this lane.
