# S2-RA-67-STATUS — independent re-audit of FAST-01's 45 (a) rows (WAVE-F-01 files 1–29)

- Run: 2026-12-07 19:29– JST / VM only. Owner pre-authorization applied (standing 2026-11-26; reaffirmed 2026-12-07). No execution-risk stop encountered.
- Method: my own full trace comparison per row against canon bodies in f3_decomp/src (read directly for b038 family, 005a1900, 0058a210/280/8e0, 007f6260/009bc980, 00bd1060, 00b59480) and the ledger traces in fast-01/rows47.txt for the rest, against the port bodies in the 9 home clones. I did NOT rely on FAST-01's conclusions; its 10 STRONG-flag resolutions were re-derived (see §STRONG).
- No port code modified. No ledger flip. Scratch: ~/workspace/openfallout3/ra-67/ (port_dump.txt = the 17 port modules read in full).

## Verdicts (45 rows): 45 PASS / 0 MISMATCH / 0 HOLD

### wv-m46 (staging_m46_a.rs / staging_m46_d.rs) — 8 PASS
- 00509780 form_type_class PASS — full table re-derived: default 4; 0/10/19→0, 2/18→1, 4→2, 3/24→3, 16/17/22/23/25/28/29→9, 9/12/30/31→5, 6/7→6, 8→8, 1→7, 5/11/13/14/15/20/21/26/27→4. Exact.
- 0058a8e0 small_category_of PASS — 1/2→0, 3→1, 5→2, 4→3, 6→4, 7→13, else −1; verified against canon body f3blk_00580000_o2_2.cpp directly. (Duplicate draft facegen_keyframe_code in b010 also PASS, identical table.)
- 005a1900 compressed_type_code PASS — re-verified the subtlety independently in canon f3blk_005a0000_o2.cpp:7018: the real canon body is a plain switch {0:0,1:1,2:2,3/4:3,5/6/7:4,8:5,9:6,10:7,11:8, default:16} with NO case 12 and NO `type<=12` guard (the guard in the ledger trace is trace-maker's re-encoding). Port (result preset 16, `<=12` guard, 12 falling to the wildcard) computes the identical function: every input ∉{0..11} → 16, including 12. PASS on computation trace.
- 005a23d0 value_is_listed_code PASS — set {18,19,20,52,58,59,60,61} exact.
- 005a2430 offset_char_code PASS — +5/+12/+32/+0/+25/+46 for codes 0–5, else 0. Exact.
- 005a6400 signed_kind_is_listed PASS — set {18–25,27,28,29,31–36} exact (26 and 30 excluded, as canon).
- 006891d0 kind_order_index PASS — 26→0,27→1,29→2,28→3,30→4,25→5,−1→6, default 0. Exact.
- 0050d090 assign_selected_string PASS — selector→field order 0,1,3,4,5,2: canon offsets 0x0C/0x18/0x30/0x3C/0x48/0x24 are fields in offset order (0x0C,0x18,0x24,0x30,0x3C,0x48) = indices 0,1,3,4,5,2. Port set_field(idx, text) per selector matches exactly; one call per selector, none outside 0–5.

### b038 (b038_small_twins.rs) — 10 PASS, all verified against canon bodies in f3twins/small_11060612_00.cpp directly
- 00864a70 save_with_base4 PASS — base call, then stream write of the 4-byte field with pos += returned count (canon W_ inline: n=4, pos += fn(...)). Order/count exact.
- 008da210 twin_equals PASS — base-eq gate; only if true: field Eq seam called as (self f10, other f10) — canon Call_008da210(p, o->f10) verified at canon l.27; None⇔None equality when self field absent; then r &= scalar (o->s == s). Order and short-circuit exact.
- 008da6f0 save_with_base2_tail PASS — base, 2-byte write with cnt += returned, tail call (canon d->FUN_0082b560). 
- 008da740 save_with_base2_tail PASS — same shape, canon tail is d->v12(g); the shared port fn's tail seam is bound per row at wiring (g captured there). Body trace (base → cnt-write → tail, exactly one each) matches.
- 009bc9c0 / 009bc9e0 / 009bca00 dispatch_on_flag_0x20 PASS — gate b[0xb]&0x20, exactly one handler call (a,b) when set, nothing otherwise; canon bodies read directly (l.3075–3089), three distinct callees bound per row via the handler seam.
- 00ae6910 code_in_special_ranges PASS — ranges 0x1c4–0x1c7 / 0x231–0x234 / 0x284–0x287 exact vs canon body.
- 00b59540 RemovableArray::scan_remove PASS — see §STRONG (>>32). Canon callee FUN_00b59480 body read directly: it is ONLY `g1 = (int)(((__int64)g2 * g1) >> 32)` — it does not remove anything despite the name; port reverse scan (i from n−1 down to 0), per-match coef1 = ((coef2·coef1)>>32), returns original n. Exact.
- 00b85e70 TriplePair::new PASS — vtable set + two 3-element zero arrays. Note: canon first array is char[3] (b58..b5a), second int[3] (i5c..); port models both as [i32;3] — element counts and zeroing match; element width of the first array is a data-layout matter for integration, not this row's computation trace.

### b015 (b015_forwarders.rs) — 4 PASS
- 0089f150 forward_triple_a / 0089f170 forward_triple_b / 008a00e0 forward_triple_c / 00bca320 forward_triple_d PASS — each: exactly one seam invoke with (b, c) in order, void return; canon is exactly one member call (b, c). The four canon targets are distinct members; the letter assignment is positional and the distinct target is bound via the seam at wiring — within the draft, call count/order/args are exact.

### b010 (b010_ui_tiles.rs) — 3 PASS (0058a8e0 duplicate counted under wv-m46 above; FAST's 45 includes it once)
- 0058a210 KeyframeSet::new_typed PASS — canon body read directly: Base(t); values=0; count=0; FUN_0058a0c0(n, true). Port: kind=t via base-equivalent field, empty values/count 0 (Default), allocate(n, true) once. Exact (alloc's own effects belong to the callee's row).
- 0058a280 KeyframeSet::copy_from PASS — canon read directly: SetType(other GetType), SetWeight(other GetWeight), values=0/count=0, FUN_0058a0c0(other->count, 1), then for i<count SetValue(i, other GetValue(i)). Port: kind+weight inherited, allocate(other.count, true) — 1 ≡ true — count set to other.count, values copied in index order. Exact. (STRONG flag on this row re-derived in §STRONG.)

### b007 — 3 PASS
- 007f6260 forward_field_at_8 PASS — canon read directly: b = *(int*)(a+8); return FUN_007f6eb0(b). Port: record[2] on [i32;4] = byte offset 8, returns next(b). Exact.
- 009bc980 dispatch_shape PASS (with reservation R1) — canon read directly: if (m_flags & 0x20) { FUN_009cc0c0(agent,shape,input,output,collector); return; } FUN_00a2b5b0(&shape->m_data, collector, input, output). Port: gate 0x20 → "wide_path" event + early return, else "narrow_path" event — branch set, gate, early-return and one-call-per-path all match. Reservation R1 below.
- 00519ab0 validate_script_name_tables PASS — re-verified character-for-character against the ledger trace: checks in order function_count != 0x1238 → "The script function list doesn't have all the names filled in.\r\n"; command_count != 0x1cc → "The script console-command list doesn't have all the names filled in.\r\n"; returns this-token. Both strings in the port are byte-identical including the trailing \r\n and the apostrophe in "doesn't". Exact.

### wv-res — 3 PASS
- 0090e7b0 shape_buffer_query_result PASS — return −1, args ignored. Canon hkpshape trace identical.
- 009a5e40 shape_buffer_query_result_twin PASS — same.
- 00bd1060 new_audio_manager_sub PASS — canon body read directly in bsaudiomanager.cpp: BaseObj_b5112(0) [literal 0, not aValue], m_30 = aValue, CopyRelativeDataPath(m_30 + 0x36, buf, 0x104), SetupBuffer(buf), SetMode(3). Port: base_ctor(0); value stored; copy_path(value + 0x36, buf[0x104], 0x104); setup_buffer(buf); set_mode(3) — order, constants and call counts (one each) exact. See §STRONG.

### b001 — 11 PASS
- 0044dc10 object_data_offset PASS — null→None; valid gate (models FUN_0044dba0(object)); 0x15/0x17/0x1c→0x70, 0x1b→0x84, all else (incl. canon's empty cases 0x16/0x18/0x19/0x1a) →None. See §STRONG.
- 00450be0 form_filter_bit PASS — 40/41→bit0, 24→bit1, 47→(inner 10→bit5, 11→bit6, 12→bit4, 13→bit2), 25→bit3, 31/50→bit10, else 0. The port's bit-extraction closure is evaluated once per matched case — same value as canon's per-case extraction. See §STRONG.
- 00453bd0 destroy_by_type PASS (with reservation R1) — immediate-return set {0x11,0x3a–0x40,0x42,0x43,0x49} exact; 0x39→member-destroy event; default→via-temporary event (canon's two temporary calls FUN_0044ed20(owner) then FUN_0044ec20() are represented by the single DestroyViaTemporary variant — see R1).
- 004566c0 object_data_offset_b PASS — 0x28→0x94, 0x18→0x68, 0x2a/0x2b→0xb0, null/no-match→None. Exact.
- 004eb6f0 reference_node_category PASS — null node→0, null form→0; 0x15/0x1c/0x20/0x21→1, 0x1b/0x27→2, 0x2a/0x2b→3, 0x18/0x1a/0x28/0x29→4, 0x1d/0x1f/0x2e/0x32→5, default→6. Exact.
- 0054ab80 set_stat_by_selector PASS — 5–11→StatsB8 with the selector itself as the call's first arg and value (canon FUN_004516e0(sel, value, 1); the trailing 1 is constant across all seven and is documented in the event's doc comment); 16→field assign; 0–3→Stats90(sel, value) (canon (value,1) setters), 4→Stats90(4, value) (canon FUN_00450f70(value) — a distinct setter, distinguished in the port by its selector number, which is what wiring dispatches on); 21→Stats30 integer (bool false), 23→Stats30 with float-conversion flag (bool true). Branch set and per-case call count (one) exact.
- 00552e30 set_name_if_changed PASS — copy of the new value is made BEFORE the compare (order preserved); case-insensitive equality → (false, unchanged); else set + true. Canon: _alloca copy via strcpy_s, CompareNoCase == 0 → false, else FUN_004019c0(copy, 0) → true. Exact (ASCII case-insensitivity of eq_ignore_ascii_case matches CompareNoCase for the name domain).
- 00597740 dispatch_by_group PASS — group→(table, limit): 1→(3,14), 2→(2,16), 0→(0,15), 3→(1,0); absent table / index>limit / absent entry → silent return; single CallEntry event carrying (a, b, value). Exact. See §STRONG.
- 005a4080 codex_resolve_selection PASS — 0/12/17/28→selected; 2/3/8/16→inner value, or selected when inner's kind == 7 (canon value->FUN_005acce0()==7); no inner→None (canon returns the re-fetched null); default→None. Note: canon calls FUN_005a4020() a second time for the return on the 2/3/8/16 path; the port models the fetched value as an input, so the returned value is the same object the second (pure getter) call would return — no observable divergence.
- 005a9b40 create_object_by_type PASS — null set {−1,9,17,39}; 15/28→KindA, 18→KindB (ctor args 0,0,0 noted), 21→KindC, 22→KindD (0,0,0), 23→KindE, 24→KindF, default→Default; init seam token (the type) produced only when an object was created (canon: if (p) p->FUN_005a85f0(type)). Exact.
- 005ad470 select_context PASS — kind 2→context immediately (canon goto useContext: if context, result=context); 0→value only when present (canon case 0 is additionally guarded by type==0, trivially true inside the switch); 6→context's resolved result; 4/5→owner-action result if any, else context; 3→context if present; else None; initial result None. Exact.

### cparent — 1 PASS
- 00723d70 factory_723d70 PASS — constructs (Some(kind)) for exactly {2,12,13,14,16}, None otherwise; the kind token preserves which of the five classes is constructed at wiring. Branch set exact vs canon switch.

### b002 — 3 PASS
- 00817a50 line_box_squared_distance PASS — pmE = point − extents per component; products and comparisons in canon order; permutation choice (0,1,2)/(2,0,1)/(1,2,0)/(2,0,1) for the four comparison outcomes matches canon exactly (re-derived from the ledger trace, not FAST's summary).
- 00880240 convert_vertex_components PASS — see §STRONG. No-source path: dest_size zero-fill per vertex, dest += dest_stride, total += dest_size, early return of total. Component count = wrapping (usComps − 16) clamped to 4. Remap path: source = psSrc + remap[idx++]·srcStride per vertex (idx increments once per vertex, in order); sequential path: source advances by srcStride per vertex. Copy: u16→u8 truncation, read advancing 2 bytes per component; pad to 4 with zeros when comps<4; total += dest_size per vertex. All exact vs canon trace.
- 009e97e0 oriented_box_half_extent_product PASS — subtlety re-verified in the port body (havok_geometry_utils.rs:92–98): axes[0] = axesIn[0] normalised; projection = axesIn[1].dot3(axesIn[0]) using the ORIGINAL axesIn; axes[1] = axesIn[1] − projection·axesIn[0], normalised; axes[2] = cross(axesIn[0], axesIn[1]) — again the ORIGINALS, not the orthonormalised pair — normalised; then the bounds call with (vertices, count, stride, axes) and return hx·hy·hz. Matches canon trace element for element.

## §STRONG — FAST-01's 10 STRONG-flag resolutions, independently re-derived
1. 0044dc10 — canon decimal 112 = port 0x70 ✓; canon's empty cases 0x16/0x18/0x19/0x1a (break with result 0) are absorbed by the port wildcard → None ✓. Resolution CONFIRMED.
2. 00450be0 — port bit closure called once on the matched arm only; canon extracts once per case. Same count on every executed path ✓. CONFIRMED.
3. 0054ab80 — range/case-label parsing artefact; my manual trace (above) matches ✓. CONFIRMED.
4. 00552e30 — libc vs std methods: copy-before-compare order and outcomes match ✓. CONFIRMED.
5. 00597740 — virtual call vs event seam: the single event carries all call args (a, b, value) plus (group, index) identifying the entry; gates computed in the port body ✓. CONFIRMED.
6. 005a9b40 — new-expressions vs match: branch set + init-only-when-created ✓. CONFIRMED.
7. 00880240 — memset vs loops: zero-fill extents (dest_size in the no-source path; 4−comps in the copy paths) match canon's memset lengths exactly ✓. CONFIRMED.
8. 00bd1060 — seam-closure counting: each of the 4 closures is invoked exactly once, in canon order, with canon args (0 / value+0x36,0x104 / buf / 3) ✓. CONFIRMED — this is the seam-folding precedent (00ae2490) case: the port body itself computes the full canon trace (order, constants, args, counts); the seams are the callees, which are separate rows. PASS stands.
9. 00b59540 — port-only "32" is the >>32 of the inlined callee; verified in canon source itself (FUN_00b59480 body) ✓. CONFIRMED.
10. 0058a280 — checker could not locate the canon ctor by FUN_ token; I read the canon ctor directly in f3blk_00580000_o2_2.cpp (BSFaceGenKeyframeMultiple::BSFaceGenKeyframeMultiple) and compared against it ✓. CONFIRMED.

## Reservation R1 (applies to 009bc980 and 00453bd0; does not change the verdicts)
These two drafts model calls as event tokens rather than callable seams: dispatch_shape's events carry no operands (the wide call's 5 args and the narrow call's permuted (collector, input, output) arg order are not represented in the port), and destroy_by_type's DestroyViaTemporary variant folds canon's two temporary calls into one token. The branch/gate/order traces computed by the port bodies match canon exactly, so under the draft-phase convention (tokens are bound at wiring, as with factory_723d70 / create_object_by_type) both are PASS — but at integration these two rows need an explicit wiring check that the real calls are produced with canon's exact arguments and call counts, since nothing in the draft bodies guarantees them. Flagging for the coordinator's integration checklist; not a MISMATCH of the drafted trace itself.

## バグ修正済み candidates
None. No row's only divergence is a canon bug of the three defined kinds; no NiSprintf-class rows in this set.

## Tests run by this lane
Scoped re-runs for the rows where my reading warranted a check (flock ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under ra-67/, all deleted after; log ra-67/test_run.log):
- wv-m46 fo3_gamebryo_core `staging_m46`: 10 passed / 0 failed
- b038 fo3_gamebryo_core `b038_small_twins`: 1 passed / 0 failed
- b007 fo3_gamebryo_core `nextwave_b007`: 28 passed / 0 failed
- b002 fo3_physics `havok_geometry`: 7 passed / 0 failed
Total re-run by this lane: 46 passed / 0 failed. (FAST-01's 1,172-test record was not re-run in full, per instructions.)

## Throughput
- 45 rows judged 19:29–19:41 JST (~12 min wall, incl. bulk port/canon extraction and the parallel scoped test runs) ≈ 225 rows/hour measured for this bundle. Caveat for the coordinator: this bundle is dominated by small switch/dispatch/table bodies read in bulk dumps; the rate is not comparable to large-body lanes.

## Lane close-out
RA-67 DONE: 45 PASS / 0 MISMATCH / 0 HOLD. FAST-01's (a) dispositions are confirmed on all 45 rows, with reservation R1 (integration wiring check for 009bc980 and 00453bd0) flagged above. No バグ修正済み candidates. No commits (read-only lane), no ledger flips, no port-code changes.
