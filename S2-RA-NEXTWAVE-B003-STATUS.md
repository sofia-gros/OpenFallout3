# S2-RA-NEXTWAVE-B003 — STATUS (final)

Independent re-audit of draft lane B003, commit 89a604d on branch nextwave-b003-draft
(VM clone step2-scratch-nextwave-b003/work). Read-only: draft tree not modified.
Method: element-by-element comparison of every drafted function against its ledger
trace (audit/chunks/ledger-*.tsv via the lane's rows.txt extraction, spot-verified
against the raw ledger lines), computation-trace standard (condition order,
iteration count/order, assignment/call order, side effects, constants).
Scoped suite re-run by this lane under flock + CARGO_BUILD_JOBS=2 + private
CARGO_TARGET_DIR (step2-scratch-ra-b003/target):
cargo test -p fo3_gamebryo_core nextwave_b003 → 20 passed / 0 failed
(matches the lane's report). Tests use independent literals in general, BUT three
tests encode the draft's own semantics rather than canon (see defects D1-D3):
they pass while the corresponding rows diverge from canon.

## Totals
- Queue: 80 files / 80 queue rows.
- Fully drafted files audited: 42 → PASS 40 / FAIL 2.
- Caveat file: 1 → adjudicated FAITHFUL, flip-eligible (see below).
- Partial files: 4 → landed portions: 3 faithful, 1 defective (D3). None flip-eligible.
- Held files: 33 → all holds honestly reasoned (spot-verified 10, incl. all
  divergent LoadBinary rows); none flip-eligible.
- Flip-eligible total: 41 rows (40 full PASS + 1 caveat).

## Defects (exact divergent elements)

### D1 — FAIL — ledger-G042.tsv:312 — src/f3twins/small_11060602_14.cpp (dispatch_mode_switch)
Canon: case group 228/231/246/249 performs TWO calls in order,
FUN_00afeaf0(5) then FUN_00afeb10(6); group 269/275/291/297 performs
FUN_00afeaf0(6) then FUN_00afeb10(7). The draft collapses each pair into a
single parameterless trait callback (apply_first_pair / apply_second_pair);
the callee identities and the constants 5, 6, 7 appear nowhere in the code.
Case-value sets and the default path (original value forwarded) are exact,
but the two-call sequences with their argument constants are not reproduced.
Test mode_switch_branches only records "first"/"second" labels, so it cannot
catch this.

### D2 — FAIL — ledger-G051.tsv:138 — src/fallout_shared/tesscriptrunmanager.cpp (run_with_swapped_position)
Canon: saved = *pos where pos is the const Vec4* ARGUMENT; then
m->pos = *pos; at the end m->pos = saved — i.e. the restored value is the
argument value, not the entity's previous position. The draft instead saves
entity.motion_position before overwriting and restores that old value.
Save source and restore value both diverge. (Lock-count decrement check,
call order, and release condition match.) Test world_swap_restores_position
asserts the draft's restore-old semantics, contradicting the trace.

### D3 — PARTIAL landed portion defective — ledger-G041.tsv:393 — src/f3twins/small_11060552_46.cpp (zero_eleven_entry_table)
Canon: p = &DAT_01175248.v[0]; loop counter runs 10→0 while ++p advances
FORWARD, so entries are zeroed in order index 0,1,…,10 (a,b,c,d per entry).
The draft iterates index 10 down to 0, zeroing entry 10 first. Final state is
identical, but the side-effect/iteration order — part of the computation
trace — is reversed. (The file's other 3 rows are CRT-registration holds,
confirmed honest.) Test zero_tables checks only the final all-zero state.

## Caveat adjudication — ledger-G052.tsv:3 — bgsdistanttreeblock_o2_nood_variant.cpp
Verdict: draft is FAITHFUL; the file is flip-eligible.
Canon evidence: the ledger trace is complete and trivial — SIG with two
declared-but-never-read args; body is the single element RET this->unk80
(disasm, SHORT-3 lane's own record: mov eax, dword ptr [ecx + 0x80] ; ret 8).
The draft distant_tree_block_field_at_0x80(field_at_0x80, _arg0, _arg1)
returns exactly that field and ignores both args — every element reproduced.
The SPEC §7 hold traces to the SHORT-3 reject reason EXCL-CLASS ("owner is a
decomp stand-in; a modelled home would require an invented class",
S2-MECH-SHORT-3-IMPL-STATUS.md #676). That is a home/class-modelling
classification, not a body-evidence defect: the queue itself (SPEC §7 item 6)
makes stand-in-owner files draftable under the GEN-ACC stand-in precedent,
and this bundle's accepted drafts use the same free-function stand-in model
throughout. The draft invents no class. §7 hold is therefore not substantive
for this row.

## Per-row verdicts — fully drafted (42)

PASS (40): ledger-G041:18 small_11060551_26 (n*8 thunk, exact);
G041:20 small_11060551_27 (n*4 thunk, exact);
G042:94 small_11060602_03 ensure_child_created_a — lazy A/B pair verified
against both traces: A does NOT store back, kind=4 then flags=0x1400000 then
init call, alloc size 0x54 — exact (null-alloc branch is canon UB, excluded);
G042:95 small_11060602_04 ensure_child_created_b — store-back inserted
between kind=4 and flags=0x1400000, exactly as its trace — exact;
G044:7 missileprojectile set_collision_enabled (result=true before context
init order, flags 0xe, handler-gated dispatch — exact);
G043:46 combatcontroller shell (base(0)!=0 stored then returned — exact);
G043:7 creature (first field=0, lookup(first,second), member setup — exact);
G043:17 middlehighprocess set_selection_state (packet order
status/mode/opcode 0xd/selection — exact);
G043:12 spectatorpackage (self-check, copy-in, compare<0 → 0x8007000e — exact);
G046:3 fovatseffectmanager mask propagation (do-while byteOffset<0x158,
43 words, selected-bit set/clear — exact);
G046:4 hotkeyswheel — probe order 2,1,4,3 with short-circuit, primary
short-circuit — exact;
G047:4 chargenmenu (0xfac float gate resets counter, trait gate, set, ++ — exact);
G047:3 computersmenu (offset-0x90 presence, transform-then-call, default 0 — exact);
G049:2 calendar (deallocate ptr@+8, byte@+5=0, ptr=0, return SUNDAY=0 — exact;
the trace's leading vtable-pointer store is the C++ object-identity seam,
represented by the Rust type, as in the accepted ctor drafts of this bundle);
G050:2 bgssaveloadfile (two-call forward, arg order owner/name/extra — exact);
G051:5 bgsdecalmanager (reset on +0x168 subobject, return values[float bits] — exact);
G051:78 bgsragdoll (full comparison order: count, per-element data with
in-loop differ check, flag, f04..f30, i38, i3c, f34 last — exact);
G052:2 bgsdistanttreeblock_o2_variant (cached 40 + (level<2 ? 0 : 74) — exact);
G051:41 extradataobjects first_non_null_entry (exact);
G055:5 effectitem IsHostile (byte@0xe5 read, resolve, result taken, byte
cleared after — exact);
G051:75 modelloader assign_string_handle (inc new before dec old, both
sentinel-gated, store last — exact);
G057:2 sky store_sky_entry (index call, value deref store, metadata, ret index — exact);
G051:146 tesland set_specular_exponents (count==9 gate, first 9 of 10 args — exact);
G051:71 tesobjectweap rotation_matrix_to_euler (y=-asin(m21); interior
x=-atan2(-m01,m11), z=-atan2(-m20,m22); boundaries z=0 written first, lower
x=f-z, upper x=z-f — exact);
G051:73 tesscriptfunctions construct_string_map_holder (9 slots zeroed,
flags &= 0xf00f, scan from index 1 over the zeroed slots, (flags & ~0xa)|4 — exact);
G060:77 bsanimnotelistener (direct-value branch on mode==1 && slot==active;
else slot writes in order value3,value1,value2, flags|=4, three sentinel
bounds — exact);
G060:198 bstreadtransfinterpolator_decl copy (base copy, entries replaced
in name/first/second order, reference + two values — exact);
G060:89 niblendinterpolator ctor (four sentinel floats, priorities -128,
single_index 0xff, counts 0, flags bit0 from bool, array alloc iff size>0 — exact);
G060:176 niblendtransforminterpolator update_single (manager time swap,
sentinel-time invalidate+false, success normalize-gate, failure invalidate — exact);
G060:336 niboolinterpolator create_copy_with_interpolator (exact);
G061:243 nipathinterpolator create_copy_with_interpolator — trace verified
element-identical to G060:336, shared generic implementation is faithful;
G060:71 nicolorkey interpolate_color (count==1/sentinel early return of
element at table+4; forward interval search with idx/i lockstep; t formula;
*pIdx store-back — exact);
G061:39 nicontrollersequence_h assign_id_tag (map hit returns mapped value,
miss returns clone — exact);
G061:228 nieulerrotkey set_euler_channel_values (assignment order
present0,value0,type0,present1,value1,type1,present2,value2,type2; three
zero fields; encode loop gated on present, table indexed by type — exact);
G061:192 nigeommorphercontroller_h clear array (clear, realloc iff target
data present and count>0 — exact);
G061:411 nigeommorpherupdatetask allocate (count default tasks — exact);
G062:73 niquattransform is_invalid (all three == -FLT_MAX sentinel; the
draft literal -3.4028235e38 rounds to exactly -FLT_MAX in f32 — exact);
G062:34 nitransformdata quaternion_conjugate (w kept, x/y/z negated — exact);
G063:128 nicollisionutils intersect_ray_triangle — Möller–Trumbore branch
order verified: det>=1e-5 positive path (u range, v range, t>=0), then
det<=-1e-5 && !cull negative path (mirrored inequalities), else miss;
scaling u,v,t by 1/det in that order; hit = origin + t*direction — exact;
G063:152 nisegment segment_point_at (per-component fS*dir then +start — exact).

FAIL (2): G042:312 dispatch_mode_switch (D1); G051:138 tesscriptrunmanager (D2).

CAVEAT PASS (1): G052:3 bgsdistanttreeblock_o2_nood_variant (above).

## Partials (4) — landed portions verified, none flip-eligible
- G041:393 small_11060552_46 zero_eleven_entry_table — DEFECTIVE (D3);
  other rows G041:387/388/392 are CRT-registration holds, honest.
- G041:400 small_11060552_47 zero_thirty_seven_floats — faithful (37
  ascending zero stores); second row G041:401 CRT-registration hold, honest.
- G042:253 small_11060602_07 forward_adjusted_call — faithful
  (base at this-0x10 called with (a1, args.field@0x20, producer(a5)),
  returns a1); second row G042:268 node alloc/registration hold, honest.
- G061:427 nifloatinterpcontroller create_fade_node_from_value — faithful
  (vtable slot 59 value fetch, node constructed from it); row G061:273
  string-array grow held for the unmodelled global string-interning table —
  reasoned hold, honest.

## Holds (33) — all honestly reasoned, none flip-eligible
small_11060551_28 (self-recursive call passes dereferenced int as pointer —
termination semantics undecidable from trace); small_11060552_40/41/43
(CRT static-init: global ctor + vtable rewrite + atexit registration, owner
unmodelled — traces confirm); small_11060602_02 (vtable dispatch through
three unidentified global singletons, trace truncated); small_11060603_00
(Havok monitor-stream TLS internals); small_11060712_04/05 (form-resolution
loops, truncated traces, dynamic_cast targets + list type unmodelled);
explosion_o2_nood (liquid-action Havok step, truncated);
detailedactorpathhandler (returns pointers to 8 string globals known only
by address — contents would have to be invented); forenderedmenu
(spawned-subobject ctor + refcounted types); containermenu / levelupmenu
(tile text/trait systems, trait ids 0xfa3/0xfb0/0xfc4, unmodelled);
bhktelekinesislistener (markerless VA, ledger trace garbled/incomplete —
confirmed in ledger-G048:6); scenegraph (camera field chain unmodelled);
bsanimgroupsequence / navmesh_util (vtable write + table-function forward,
owner unmodelled); extradatalist (NiPointer list iteration + AddBound);
bsfacegenninode (pool alloc + vtable copy slot 0x44); navmeshobstaclemanager
(function-local static, 148-byte alloc via unmodelled helpers);
bstreemodel (capsule descriptor, one scale constant known only by address);
tesimagespacemodifier (TESForm lookup/warning system); tesscript_ctx
(trace truncated mid-SCRO case); tesworldspace (two gating predicate
callees identified only by address — finite/NaN class undecidable);
bsmultitargettreadtransfcontroller (per-entry interlocked refcount + node
construction over unmodelled types); bstreadtransfinterpolator_noehsc,
nigeommorphercontroller_noehsc, nimorphdata_noehsc (divergent LoadBinary
rows over unmodelled stream types / morph-key helper table — traces
confirm); niblendaccumtransforminterpolator (accum-data layout + base
remove unmodelled); nicontrollermanager (blend sequence pool, truncated);
nicontrollersequence_rtm (LinkObject, truncated mid-body);
nigeommorphercontroller_od (viewer string formatting, truncated
mid-sprintf); nitextkey (FNV stream type unmodelled).

## Flip-eligible list (41 rows, ledger:line identity)
ledger-G041.tsv:18, ledger-G041.tsv:20, ledger-G042.tsv:94,
ledger-G042.tsv:95, ledger-G043.tsv:7, ledger-G043.tsv:12,
ledger-G043.tsv:17, ledger-G043.tsv:46, ledger-G044.tsv:7,
ledger-G046.tsv:3, ledger-G046.tsv:4, ledger-G047.tsv:3,
ledger-G047.tsv:4, ledger-G049.tsv:2, ledger-G050.tsv:2,
ledger-G051.tsv:5, ledger-G051.tsv:41, ledger-G051.tsv:71,
ledger-G051.tsv:73, ledger-G051.tsv:75, ledger-G051.tsv:78,
ledger-G051.tsv:146, ledger-G052.tsv:2, ledger-G052.tsv:3 (caveat,
adjudicated faithful), ledger-G055.tsv:5, ledger-G057.tsv:2,
ledger-G060.tsv:71, ledger-G060.tsv:77, ledger-G060.tsv:89,
ledger-G060.tsv:176, ledger-G060.tsv:198, ledger-G060.tsv:336,
ledger-G061.tsv:39, ledger-G061.tsv:192, ledger-G061.tsv:228,
ledger-G061.tsv:243, ledger-G061.tsv:411, ledger-G062.tsv:34,
ledger-G062.tsv:73, ledger-G063.tsv:128, ledger-G063.tsv:152.

NOT flip-eligible: G042:312 (D1), G051:138 (D2), all partial-file rows
(incl. defective G041:393, D3), all 33 held files' rows, and all
data-difference rows (DATALAYOUT exclusion).
