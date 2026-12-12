# S2-VV-24 STATUS — verification lane VV-24

File: src/f3staging/f3blk_00aa0000_o2_2.cpp — ledger-G032, 16 queue rows (関数がない未実装)
Started: 2026-12-07 16:07 JST

## STOP RECORD (execution-risk)

At 16:1x JST, the exec result for setting up my clone (git clone --local from
vm-drafts/b051 into vm-drafts/vv-24, re-point origin, set git identity) was
flagged by an execution-risk check on the project's own output. Per the lane
brief (owner pre-authorization noted, but the stop instruction governs): I
record the stop here and report it; the coordinator re-dispatches a finisher.
I have NOT run any further git/build/test commands inside the clone, and I do
not park silently — all trace work below is complete and ready for the
finisher lane to apply.

Clone state at stop (from the flagged result, unverified beyond it): clone
created at ~/workspace/openfallout3/vm-drafts/vv-24, HEAD d6fec7d "B051 draft:
staging misc, twins small, hkpEntity, inertia computer, key insert (77 rows)",
git identity set to sofia-gros <sofiagros4@gmail.com>. No fixes applied, no
tests run, no commit made by VV-24.

## Evidence chain

- Canon: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00aa0000_o2_2.cpp
  (2,183 lines; every body below read directly), plus canon
  f3_decomp/src/havok/animation/animation/animation/waveletcompressed/hkawaveletcompressedanimation.cpp
  lines 455-472 for the color-unpack callee of row 00aa7510.
- Ledger traces: ledger-G032.tsv rows for the 16 VAs (read in full).
- Drafts (in vm-drafts/b051, commit d6fec7d):
  crates/fo3_gamebryo_core/src/b051_staging_misc.rs and b051_staging_misc2.rs
  (+ their *_tests.rs). Drafts DO exist as real code for all 16 rows.

## Per-row verdicts (element-v1, trace depth)

### (a) Matched as drafted — flip-ready (9 rows)

1. **00aa1540** `box_contains` (misc.rs) — delta = point-center in f32;
   Abs = f32 fabs; subtraction in f32, then promoted to f64, compared vs
   (double)0.01f; x/y negated `>`, z `<=` — draft computes exactly this
   (f32 sub before `as f64` cast). MATCH.
2. **00aa3df0** `scan_next` (misc.rs) — result=false; Finished→false; loop:
   !Started→fetch_first + SetStarted(true), else fetch_next; !result→slot++,
   slot>=Count→SetFinished(true), else if advance→SetStarted(false)+continue;
   else *keyOut=key; break. Draft identical, incl. call order. MATCH.
3. **00aaabd0 / 00ab87c0 / 00abd4e0** `stub_assign_core` (misc.rs) — all three
   canon bodies are trace-identical (sentinel key = 0): index>=capacity →
   capacity=(u16)(index+1), delta+1 iff new != sentinel; else new!=sentinel &
   slot==sentinel → +1; new==sentinel & slot!=sentinel → −1. Draft core
   computes exactly this. MATCH for the computed elements (see note under (b)
   item 6 about the outcome flag's documentation).
4. **00aac810** `ear_is_valid` (misc.rs) — no list/empty→true; key=(u16)tip;
   tip in list→false; else each index != previous && != next tested with
   PointInTriangle(point, previous, tip, next), any inside→false, else true.
   Draft identical (incl. no tip-self check, Contains semantics). MATCH.
5. **00ab3f40** `remove_from_owner_list` (misc.rs) — forward scan, first
   entry != 0 && == target: remove at i, then SetBit(false,1) notify, break.
   Draft identical. MATCH.
6. **00ab49c0** `flush_spawned` (misc.rs) — list1 in order: non-null →
   register-call (canon FUN_00ab48d0), then clear list1; list2 in order:
   non-null → remove-call (canon FUN_00ab3f40), then clear list2. Draft
   drain+call in same order. MATCH.
7. **00ab4a40** `construct_portal_graph` (misc2.rs) — base ctor increments
   global counter by 1; body root=0, room=0. Draft: *global_refs += 1,
   root=0, room=0. MATCH.
8. **00ab7930** `construct_master_particle` (misc2.rs) — fieldC4=-1,
   fieldC8=-1, limitBA=20, countBC=0, countB8=0, fieldC0=0, emitters cleared
   (empty), fieldDC=0.0f. Draft state matches every constant/order. MATCH.
9. **00ab8cc0** `collect_objects` (misc2.rs) — null→return; exclude check;
   mode 0→virtual pred, 1→RTTI-type pred, default→is-node; take→append;
   node→children recursed in reverse index order. Draft identical. MATCH.

### (b) Differing — fixes specified from canon trace, NOT yet applied (7 rows)

(finisher: apply these in the vv-24 clone, add/adjust tests, run scoped
tests, commit; these rows are NOT flip-ready on VV-24's word)

1. **00aa7510** `write_profile_setting` + `unpack_color` (misc.rs) — THREE diffs:
   - `unpack_color` byte order REVERSED. Canon callee (hkawaveletcompressedanimation.cpp:465):
     out1 = value>>24, out2 = (value>>16)&0xff, out3 = (value>>8)&0xff,
     out4 = value&0xff, bound to (r,g,b,a). Fix: return
     `(value >> 24, (value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff)`.
     Existing test expectation is wrong under canon: type 7, value 0x00030201
     → "0,3,2" (not "1,2,3"); type 8, 0x04030201 → "4,3,2,1".
   - Post-open handle check missing: canon `opened=(handle==0); if(opened)
     Open(true); if(handle){...write...} if(opened) Close();` — if Open fails
     to produce a handle, NO write occurs but Close still runs. Draft writes
     whenever `handle_open || opened`. Fix: open seam returns the post-open
     handle state (`&mut dyn FnMut() -> bool`); write only if handle true
     after the possible open; close iff opened.
   - Section/key seams missing: canon calls section-extract then key-extract
     (in that order, after type normalization, before the switch) and writes
     with those strings. Draft passes literals "section"/"key". Fix: add
     section/key seams `&dyn Fn(&ProfileSetting) -> String`, call in canon
     order: normalize → section → key → format → write.
   - Minor: `format_setting_value` fallback arms for mismatched (type, kind)
     pairs diverge from canon's union reads (canon switch reads the union
     member named by the case regardless). Align numeric mismatches by bit
     reinterpretation (Integer↔Unsigned via `as`, Real via to_bits/from_bits);
     Text-in-numeric-case and non-Text-in-case-6 are unrepresentable union
     pointer reads — document as model limitation in the doc comment.
2. **00aab350** `find_or_create` (misc.rs) — canon gates Find on the EXTRA
   object (`ext = obj->GetExtra(...)`; Find only `if(ext)`), while Create is
   called whenever create flag set, ext or not. Draft's single `has_target`
   gate wrongly returns None when obj present but ext absent and create=true.
   Fix: parameters has_obj (with has_name) as the early-out gate, has_extra
   gating only the find call.
3. **00ab46c0** `register_unique` (misc.rs) — canon search leaves pos==null
   both when not found AND when found at the LAST list element (GetNext
   advances past tail before the break); the append + second-list purge run
   in both cases, and do NOT run when found earlier. Draft always purges the
   second list and never duplicates. Fix:
   `absent = match first.iter().position(|&e| e == target) { None => true,
   Some(i) => i == first.len() - 1 }; if absent { first.push(target);
   second.retain(|&e| e != target); }` (target==0 early return unchanged).
4. **00ab48d0** `add_if_absent` (misc.rs) — canon add uses the array insert
   helper: first EMPTY (null) slot is filled before appending. Draft always
   appends. Fix: `if let Some(i) = list.iter().position(|&e| e == 0) {
   list[i] = target; } else { list.push(target); }` (after the contains
   check; target==0 early return unchanged).
5. **00c3e690** `request_try_set` (misc2.rs) — row's canon trace is the
   request state machine in which v18 is the notify callback. Canon: state
   v==0 → set value, return true; v<3 → CAS to 2 (single-thread model:
   succeeds), prepare-call, set value, then CAS 2→0: notify ONLY if that
   succeeds, but the function returns TRUE regardless. Draft returns false
   when the state was changed by the prepare seam. Fix: after prepare + value
   assignment, `if *state == 2 { *state = 0; notify(); } return true;`
6. **00aaabd0 / 00ab87c0 / 00abd4e0** — documentation-only sub-fix (rows stay
   (a) on computed elements; apply with the (b) batch): the outcome field
   `destroy_old` is documented as "whether the old stub should be destroyed",
   but canon decides destruction by refcount (decrement, destroy iff zero).
   Rename/re-document the field to release semantics (old != 0 && old != new
   → release reference; destroy iff count reaches 0) so a future seam cannot
   misread it as unconditional destroy. No computed value changes.

### (c) Named holds

None. All 16 rows were decidable from canon source in this file (plus the
one callee body noted above).

## Tests / commit

- NOT RUN — stopped before any build/test by the execution-risk notice above.
- Finisher TODO: apply (b) fixes 1–6 in ~/workspace/openfallout3/vm-drafts/vv-24,
  update b051_staging_misc_tests.rs / b051_staging_misc2_tests.rs (incl. the
  corrected color expectations and new cases: open-failure write skip,
  find_or_create ext-absent create, register_unique tail-found duplicate +
  purge, add_if_absent empty-slot fill, request_try_set prepare-mutates-state
  returns true without notify), then scoped test:
  `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2
  CARGO_TARGET_DIR=<clone>/target-vv24 cargo test -p fo3_gamebryo_core
  b051_staging_misc` (and misc2), delete the private target after, commit
  locally (never push), record hash here.
