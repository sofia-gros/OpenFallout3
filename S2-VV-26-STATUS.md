# S2-VV-26 — hkp3axissweep.cpp (ledger-G200) file-unit verification

Lane: VV-26 (fresh-eyes verification, step 2 phase ②). Date: 2026-12-07.
File: src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep.cpp
Queue: 20 rows (関数がない未実装). Out of scope: 009917f0 (合格), 009a7dd0 (現代化層).

## Evidence chain (draft locations, verified real code in trees)

- Census (step2-census/CENSUS-MASTER.tsv) marks all 20 rows "drafted",
  pointing at step2-scratch-wv-res/drafted.tsv (ledger file+line key),
  except 00993a20 / 009949b0 which point at step2-scratch-nextwave-b005/rows.json.
- The wv-res bundle drafts are real code in the git clone
  `vm-drafts/wv-res` at crates/fo3_physics/src/{nb5_e,wb1_e,wb2_d,wb2_e,
  wb3_e,wb4_d,wb4_f,wb4_n,wb4_p,physics_agents5,physics_small}.rs
  (byte-identical to step2-scratch-wv-res/crate/src/).
- A second, later re-draft of 16 rows exists in vm-drafts/b053
  (b053_axis_sweep.rs / b053_axis_sweep2.rs). It is NOT used as the
  primary draft where it diverges: its insert_pair regressed (see
  00991c00 note). For 009982c0 the b053 build_aabb_cache is the only
  real implementation (wb2_e cache_overlap_build is a different body).
- Clone for this lane: vm-drafts/vv-26 (git clone --local of wv-res,
  HEAD 00f5e5d, origin re-pointed to the GitHub URL, never pushed).

## Row verdicts (element-v1, canon = f3_decomp bodies + ledger traces)

### (a) matched as drafted — flip-ready (18)

- 009908d0 ToggleBit — nb5_e::toggle_bit. Canon: idx=i>>5; mask=1<<(i&0x1f);
  p[idx]^=mask (int*). Port: identical elements, i32 words.
- 009908f0 clear bit — physics_agents5::axis_sweep_clear_bit. Canon:
  mask=1u<<(index&0x1f); w=index>>5; bits[w]&=~mask. Port identical.
- 00990910 test bit — physics_agents5::axis_sweep_test_bit. Canon:
  mask=1u<<(index&31); ret (int)(mask & bits[index>>5]). Port identical
  (self pointer unread, as canon).
- 00990ea0 LowerBoundEntry — nb5_e::lower_bound_entry. Canon: while
  (((char*)last-(char*)first)&~3)>0x40 { middle=first+(byteDiff>>3);
  key compare moves first/last }; then linear while(first->key<key)++first.
  Port: byteDiff=(last-first)*4 (4-byte Entry), middle=first+(byteDiff>>3),
  same conditions/order.
- 009910a0 MergeEndpoints — nb5_e::merge_endpoints. Canon: copy count
  endpoints to scratch; last=scratch+1, b=endpoints+count, w=endpoints+1,
  a=scratch+count-1, rightEnd=endpoints+count+extra; unbounded pre-skip
  while(last->value<b->value); guarded merge loop writing
  slot=(handle<<4)+table[(value&1)+2*axis], *(u16*)(cells+slot)=w-base,
  break checks last>=a / b>=rightEnd; drain b-loop; drain last<=a loop.
  Port: element-for-element identical (index arithmetic for pointers).
- 00991230 remove-two — wb2_d::entry_data_shift_remove. Canon: p=first,
  pEnd=second-1, copy p[0]=p[1]; then length read, pLast=data+(len-2),
  length-=2 stored BEFORE second loop, copy p[0]=p[2]. Port identical
  (its own unit test shift_remove passes in scoped run).
- 00991800 cache size — physics_small::ThreeAxisSweepState::axis_storage_size.
  Canon: ret 8*(3*(word@0xa4 - word@0xd0))+0x24. Port: same with explicit
  wrapping (machine int arithmetic).
- 009919a0 AppendPairToBuffer — nb5_e::append_pair_to_buffer. Canon:
  if count==(cap&0x3fffffff) grow(8); e[0]=first@0xc; e[1]=second@0xc;
  count++. Port: grow seam (elem size 8), reads at 0xc in order, push.
- 00991a40 pair/value add — wb3_e::sweep_pair_add. Canon: if
  (other->m_0c&1)==0 { grow-check(8); pair=(node.m_0c, other.m_0c) } else
  { arr=base+(other.m_0c&0xfffffffe)+4; grow-check(2); u16[idx]=value }.
  Port identical, grow sizes 8/2 preserved.
- 00991c00 InsertPair — nb5_e::insert_pair. Canon: n=count+2; cap=
  capFlags&0x3fffffff; if cap<n { newCap=cap*2; if n>=newCap newCap=n;
  grow(newCap,4) }; p=data+(n-3); count=n; while(key1<=p->key){p[2]=p[0];p--};
  p[2]={key1,(u16)value}; idx1=(p-data)+2; q=p; while(key2<q->key)
  {q[1]=q[0];q--}; q[1]={(u16)value,key2}; idx2=(q-data)+1. Port
  identical, incl. q starting at p. NOTE: the b053 re-draft of this row
  starts q at the insertion slot (p+2-1) and loses the key1 entry when
  key2 sorts below elements above the slot — do not integrate the b053
  version of this function; nb5_e is the matched draft.
- 00991ca0 AxisSweep events — wb4_f::axis_sweep_events. Canon: bytes=
  (((count>>5)*4+0x30)&~15); scratch alloc; helper fills bit words
  (row 00991290, verified separately); target=records[*index];
  end=words+(count>>5)+1; per word: bits loop with 0xff skip (+8,>>8),
  bit0 test, overlap !(((target.f04-other.f00)|(other.f04-target.f00))
  &0x80008000), flags&1 clear → grow-check(8) + event(index ptr, flags),
  count++; free scratch at end. Port identical (fill_bits seam = the
  00991290 helper; event stores the index value).
- 00991e30 pair export — wb2_e::sweep_pair_export. Canon: if
  (out.cap&0x3fffffff) < length-base grow(length-base, 0x20); out.count=
  length-base; iterate all nodes, if !(flags&1) convert-emit with
  running pair index. Port identical (grow/set_count/emit seams).
- 00991ec0 entry thunk — physics_agents5::axis_sweep_entry_thunk.
  Canon: tail-call worker(this, handle, this->unkA0 + handle->unk00)
  with 16-byte entry stride. Port: entry_base + index*16, same args.
- 009982c0 calcAabbCache — b053_axis_sweep2::build_aabb_cache (in
  vm-drafts/b053). Canon: n=(count+1)*2; three arrays over one storage;
  sentry(0,0) pushed to all; nodes traversed FORWARD (loop counter
  counts down but node pointer increments) pushing min/max per axis in
  x,y,z order; per axis count=elemCount-1, if count>1 sort data+1 over
  [0,count-1] with the endpoint Less; sentry.filter=0xfffc pushed last.
  Port identical element sequence (Vec storage seam, less seam).
  (wb2_e::cache_overlap_build, named for this row in drafted.tsv, is a
  different body and is not the draft of this row.)
- 009983b0 min-of-three — wb1_e::min_index_of_three. Canon branch
  structure if(v0<v1){if(v0<v2)ret 0} else if(v1<v2)ret 1; ret 2, with
  *pfMin set on each exit. Port identical, returns (index, min).
- 00998410 QuickSortByLowWord — nb5_e::quicksort_by_low_word. Canon:
  outer loop { j=hi,i=lo; pivot=a[(i+j)>>1]; inner partition on
  (u16) compares; swap only if j!=i; --j,++i; if lo<j recurse(lo,j);
  if i>=hi return; lo=i }. Port identical.
- 00991290 bit-field build — wb4_d::sweep_bits_update. Canon (variant
  file body, @f3-verified): zero (numNodes>>7)+1 blocks of 4 words;
  ep=endpoints+1; if markerCount { key>>=(16-markerShift); if key>0 {
  flip(marker.index); list flips skipping *l==skip; clear unflagged
  (filter&1) endpoints in node range [min0+1, max0); ep reset to
  min0+1 } }; flip all endpoints in [ep, minX); ep++; flip unflagged
  in [ep, maxX). Port identical (marker_of/flip/clear seams;
  endpoints as (filterValue, index) pairs in canon field order).
- 00993a20 sweep target update — wb3_e::sweep_target_update. Canon
  (rtm variant body): per handle, three separate passes: low[k]=
  lo[k]>>15; high: v=hi[k]>>15, if v!=0xffff ++v, high=v|1; low[k]&=
  0xfffe; then axis updates 0,1,2 in order with the node for the
  handle. Port identical passes and order (update_axis seam; u16
  truncation makes signed/unsigned shift difference unobservable).

### (b) fixed/implemented by this lane — NOT flip-ready (1)

- 00991ee0 query pairs — wb4_n::axis_sweep_query_pairs. Everything
  matched canon (bit-field zeroing, AABB-int seam, marker flip/clear
  sequence and ep resets, min/max endpoint flip scans, refNode bounds
  via LowerBoundEntry seam, 32-node word walk with 0xf nibble gate and
  bits 1/2/4/8 in order, pair A=0 / B=handle) EXCEPT the yzDisjoint
  test: the draft used clean per-axis comparisons
  (minY>refMaxY || maxY<refMinY || minZ>refMaxZ || maxZ<refMinZ),
  while canon packs the two 16-bit halves into one word and tests
  ((maxSelf-minRef)|(maxRef-minSelf)) & 0x80008000 with wrapping
  subtraction (borrow across the halves included). A 2,000,000-case
  randomised comparison showed the two formulations disagree in
  743,149 cases, so this was a real trace mismatch. Fixed in vv-26
  commit 52e8abf to the canon packed form, with a regression test
  (query_pairs_packed_disjoint) covering a packed-only-disjoint case
  and a normal overlap case. NOT flip-ready: needs independent
  re-audit by a separate lane.

### (c) named holds (1)

- 009949b0 sweep raycast — HOLD: the drafted wb4_p::sweep_raycast is
  seam-partial. Its first phase (byte-field scan in groups of 4,
  0x77-marked non-marker nodes, per-ray minimum via intersect seam)
  matches the canon scan, but the canon body's second phase — the
  per-ray endpoint walk (direction/inverse/bias computation with the
  near-zero-axis inverse=0 / bias=-2 rule, closest-axis stepping,
  flag toggling, the a[0]=0x88 marker and the per-ray flag remap) —
  is delegated to a `walk` closure with NO implementation anywhere in
  the tree, and the ray-key conversion + three searchEndpoints calls
  are likewise outside the drafted code. The full canon body
  (2,770-byte function in hkp3axissweep_gs_nogs_variant.cpp) is
  therefore not reproduced by the draft; implementing it is beyond a
  verification fix. Row stays unimplemented-in-part until a drafting
  lane writes the walk from canon.

## Tests

Scoped, VM cargo discipline (flock -w 1800 ~/workspace/.cargo-build.lock,
CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=vm-drafts/vv-26-target,
deleted after the run; cargo 1.99.1 from ~/.rustup toolchains — cargo
is not on the default PATH in this VM shell):

- cargo test -p fo3_physics wb4_n:: → 4 passed, 0 failed (incl. the
  new query_pairs_packed_disjoint regression test).
- cargo test -p fo3_physics --lib <module> for each module carrying a
  queue row: wb3_e 3, wb4_d 3, wb4_f 3, wb2_d 2, wb2_e 2, wb1_e 2,
  nb5_e 3, physics_agents5 4, physics_small 10 — all passed, 0 failed.
- Total scoped: 36 passed / 0 failed.
- A full `cargo test -p fo3_physics` attempt was SIGTERM-killed by the
  runtime with no output (no test failures were reported before the
  kill); the per-module filtered runs above cover every module that
  carries a queue row for this file. FULLTEST was not run (owner stop
  order).

## Commit

- Clone: ~/workspace/openfallout3/vm-drafts/vv-26 (local clone of
  vm-drafts/wv-res @ 00f5e5d; origin re-pointed to
  https://github.com/sofia-gros/OpenFallout3.git; never pushed).
- Commit: 52e8abf "VV-26: restore packed yzDisjoint arithmetic in
  axis_sweep_query_pairs (ledger-G200 00991ee0)" — the only code
  change; all other rows were verified against the drafts as-is.

## Summary

20 queue rows = 18 (a) matched as drafted + 1 (b) fixed (00991ee0)
+ 1 (c) hold (009949b0). No ledger rows were flipped by this lane.
