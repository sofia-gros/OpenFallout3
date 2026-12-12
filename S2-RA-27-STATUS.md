# S2-RA-27 STATUS — independent re-audit of the 13 VV-09F-fixed rows in src/f3staging/f3blk_00a60000_o2_2.cpp (ledger-G032)

## Authority / independence
- Re-audit lane RA-27; did NOT implement any of the judged code (judge≠implementer holds for all 13 rows).
- Owner pre-authorization 2026-12-07 14:57 JST noted; no execution-risk stop occurred in this lane.
- Final form judged: commit **fd844713d1591f368f2ee969726645e0e65cc455** in ~/workspace/openfallout3/vm-drafts/vv-09.
- Method per row: canon body in f3_decomp/src/f3staging/f3blk_00a60000_o2_2.cpp + ledger-G032.tsv trace (audit/chunks/ledger-G032.tsv) read in full; element-v1 trace built independently (condition evaluation + order, iteration count/order, assignment/computation/call order, side effects, constants, precision points); compared element-by-element against the final port form in crates/fo3_physics/src/b080_{render_cmd,drawers,constraints,curves,display,solver}.rs @ fd84471.
- Ledger NOT edited, nothing flipped, nothing pushed.

## Scoped test (run by RA-27, fresh local clone)
- Clone: `git clone --local` from vm-drafts/vv-09 → ~/workspace/openfallout3/ra27-clone, checkout fd84471 (HEAD verified fd844713…).
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=ra27-clone/.ra27-target, PATH/RUSTUP_HOME/CARGO_HOME per brief, `cargo test -p fo3_physics`.
- Result: **EXIT=0 — 65 passed + 1 passed + 2 passed + 0 passed = 68 passed, 0 failed** across the fo3_physics test targets. Log: ~/workspace/openfallout3/ra27-scratch/test-run.log. Private target dir deleted after the run. (Independently reproduces VV-09F's 68/68.)

## Per-row verdicts — 13/13 PASS

### 00a61e50 emit_triangle_strip (render_cmd) — PASS
- Canon trace: pl[4] local; `unk08->Prep()` FIRST; if(unk04){ Set(pl[0],a),Set(pl[1],b),Set(pl[2],c),Set(pl[3],a); q=&pl[1]; for(i=0;i<3;i++,q++){ A(0x21); B(8); P(q-1); P(q); A(d); C(e) } }; ok = (unk04 && *Q(&t)) with short-circuit; o=unk08; o->unk18=-1; o->unk1c=-1; LeaveCriticalSection(o); return !ok.
- Port: `lock.prep()` is the first statement (LockSeam.prepared counter = Prep seam); pl=[*a,*b,*c,*a]; loop i in 0..3 emits a(0x21), b(8), p(&pl[i]) (= q−1), p(&pl[i+1]) (= q), a(d), c(e) in canon order; ok = handler.is_some() && q()!=0 (Q only called when handler present — short-circuit preserved); leave() writes −1/−1; returns !ok. All elements match. (pl built unconditionally in port vs inside if in canon — pure local copies, no observable trace difference.)

### 00a72710 update_entries (render_cmd) — PASS
- Canon: mode=(unsigned char)modeValue; for(i=0;i<count;){ enabled = modeValue!=5 (recomputed per iteration); entry=&entries[i]; entry->value = compute(i, value, enabled); ++i }; dirty=1.
- Port: separate `value` param restored; mode = mode_value as u8 (stored, unused beyond assignment as in canon's write-only field at this trace level); per iteration enabled = mode_value != 5; values[i] = compute(i, value, enabled); returns 1 (dirty). The draft's modeValue-as-value conflation is gone. Match.

### 00a6cc50 draw_chain (drawers) — PASS (defined trace)
- Canon: data=chain->m_data; register listener; iPairCount=entryCount−1; per pair: transformB loaded before transformA; m_rotB/m_posB before m_rotA/m_posA; switch(type) 100/101/102 sets pivotB then pivotA; m50.FUN_00c7f640(&transformB,&pivotB) BEFORE m40.FUN_00c7f640(&transformA,&pivotA); monitor pair (profiling seam); Fire(&m40,&m50,0xffff0000,aiArg).
- Port final: pair_count=len−1; per pair `wb = bodies[i+1].transform_pos(pb)` computed BEFORE `wa = bodies[i].transform_pos(pa)`; fire(&wa,&wb,0xffff0000,tag) (A-arg first, as canon). B-then-A order restored exactly.
- UB note judged as instructed: for types ∉ {100,101,102} canon fires with uninitialized pivotA/pivotB = undefined behaviour, out of scope per RULES/VERIFICATION §2; the port's skip of those types differs only in that UB case. Defined trace (types 100/101/102) matches element-by-element.

### 00a70cc0 solve_chain_core (constraints) — PASS
- Canon: FUN_009fcb10(input,output,eventBuffer,8) FIRST; in=input with chain/eventBuffer zeroed; offsets inline array (cap 0x80000020); numConstraints=bodyCount−1; base=accumulatorA − originalA.velocityOffset; first push = (base+vo[0])−base = vo[0] itself; schema=FUN_00a523d0(output.schema); per i: accumulator/transform A←B; entity=bodies[i+1]; offsetB=(base+vo[i+1])−base = vo[i+1] itself; growth check then push offsetB; pivots via forward transform (FUN_008d28e0) A then B; axis=a−b (4 comp); springLength=NormalizeWithLength3; if >0 direction=axis else direction=DAT_010f3370, springLength=0; FUN_00a4e400(&in) BEFORE FUN_00a4f510(pivots,in,schema,restLength−springLength); ++schema. Finish: FUN_00a520c0(numConstraints, tau, damping, maxError, offsets.data, base, schema, input, output); conditional free (allocator seam).
- Port final: sink.event(8) first; offsets push velocity_offsets[0], then per link velocity_offsets[i+1] at loop head (offsets ARE the velocity offsets — the (accumulator−base) round trip cancels, confirmed against canon arithmetic); axis/length/direction fallback (1,0,0,0)=first column of the identity-transform constant DAT_010f3370; sink.begin_link() (=FUN_00a4e400) before sink.add_link(direction, rest_length − spring_length) (=FUN_00a4f510); sink.finish(count, tau, damping, max_error, &offsets) — tau/damping/max_error restored. Canon's NormalizeWithLength3 scales the local axis before the >0 branch discards it in the fallback case; port branches before normalizing — discarded-local mutation only, outputs identical. Match.

### 00a72450 build_plane_basis (constraints) — PASS
- Canon: pivotA.FUN_008d2970(a,pivot); pivotB.FUN_008d2970(b,pivot) — FUN_008d2970 is the inverse-transform helper (confirmed by the same-named helper's role/comment in the 00a74b00 canon block); basis identity inits (seam: Rotation::identity); rot.Column(n).FUN_00477880(b,normal) (rotate dir by b); i1=(n+1)%3; PerpA724(col n → col i1); col i1 Normalize; i2=(n+2)%3; col(i2).Cross(col(i1), col(n)) where Cross(b,a) computes a×b (verified from the canon Cross body: nx=a.y·b.z−a.z·b.y etc. with (b,a)=(arg1,arg2)), so the result is col(n)×col(i1).
- Port final: pivot_a/pivot_b via inverse_transform_pos (= rotate_inverse_dir(p − translation), the FUN_008d2970 form); rot.cols[axis]=b.rotation.rotate_dir(normal); perp via calculate_perpendicular_vector (min-component algorithm, same as PerpA724) + normalize3; rot.cols[i2] = rot.cols[axis].cross(&rot.cols[i1]) with core cross = standard a×b → cols[n]×cols[i1]. Cross order and operand flow match canon exactly.

### 00a74b00 build_point_to_path_query (constraints) — PASS
- Canon: AppendEventRecord(in, out, in.m_constraintRuntime, 8) is the FIRST call, before pathToWorld/bodyToWorld composition and all row emissions.
- Port final: `sink.event(8);` is the literal first statement of build_point_to_path_query (ConstraintEmitSink::event added by the fix), preceding path_to_world = transform_b.mul_tf(…), body_to_world, and the rest of the previously-audited trace. Match (this row's judged element is the restored leading append; remainder was class-(a) in VV-09F).

### 00a75380 nearest_point_on_polyline (curves) — PASS
- Canon: t<0→t=0; ia=index(t) (truncation); ib=ia+1; ib>=size→ib=size−1, ia=ib−1; fraction=0; while(1){ dir=p[ib]−p[ia]; a=near−p[ia]; fraction=(a·dir)/(dir·dir); if fraction<0 { ia==0→break; ia−−,ib−−,continue }; b=near−p[ib]; ic=ib+1; if !(b·dir<=0) && ic<size { dir1=p[ic]−p[ib]; if dir1·b>0 { ia++,ib++,continue }; normalize dir,dir1; fDot0=dir·b; fDot1=dir1·b; if −fDot1>fDot0 fraction=0.99 else { fraction=0.01; ia++,ib++ } }; break }; result=ia+fraction; pointOnCurve=interpolate(p[ia],p[ib],fraction); if closedLoop { end=size−1; if DAT_00dbea4c > result → recurse(end−(1−result)); else if result > end−0.25 → recurse(1−(end−result)) } — recursion is DIRECT, no depth guard (non-termination is canon UB, out of scope). Canon body comment identifies the first comparison's named data constant value as 0.25.
- Port final: depth parameter and `depth == 0` guard REMOVED; nearest_inner recurses directly under `if curve.closed_loop`; first comparison `0.25 > result`, second `result > end − 0.25`; recursive arguments identical to canon; the while-loop trace (fraction<0 step-back, dot conditions, 0.99/0.01 assignments and increment placement) matches element-by-element. Match.

### 00a6bb60 display_cone_points (display) — PASS
- Canon: numSegments/coneHeight locals; conePoints.setSize(m_numSegments); perp=calculatePerpendicularVector(m_direction); perp.normalize3(); q1=(perp, m_coneAngle); q2=(m_direction, DAT_00dc0760 / m_numSegments); offsetDir=q1-rotated m_direction; per i: conePoints[i]=m_startPos; conePoints[i].addMul4(m_coneHeight, offsetDir); offsetDir=q2-rotated offsetDir.
- Constant verified independently: f3blk_004a0000_o2.cpp:43660 `extern const double DAT_00dc0760 = 6.2831854820251465;` — a DOUBLE constant, so canon divides in double precision and narrows into the float quaternion angle.
- Port final: q2 angle = `(6.2831854820251465f64 / num_segments as f64) as f32` — double division, narrowed on use. All other elements (set_size first, perp/normalize, q1, add_mul4(cone_height) per point, step rotation after each point) match. The draft's f32 division is gone.

### 00a798b0 build_matrix6 (solver) — PASS
- Canon: a=obj->m240; b=obj->m300; FUN_00a79690(p3,p1,&a,&b) (updates a,b); FUN_00a797b0(p3,p4) (extract); FUN_00a97fa0(obj,p4) (apply); c via FUN_00a98480(&c, &obj->m000, *p5) (compose of obj base m000 with *p5, in that operand order); obj->m0c0 = a; FUN_00a98230(&obj->m0c0, &c) (combine into a); eps=1.1920928955078125e-07f clamps on m0c0 in order (0,0)@(0,0), (1,1)@(0,0), (0,0)@(1,1), (1,1)@(1,1), (0,0)@(2,2), (1,1)@(2,2) via max2; e=m0c0; FUN_00a98f40(&obj->m0c0,&e) (symmetrize); FUN_00a98480(&obj->m180, &obj->m0c0, &b) (compose result with the UPDATED local b); *p4 = obj->m300; *p5 = &obj->m180.
- Port final: (a,b)=compose_a(a_in,b_in) (updated pair returned); extract(); apply_object(&m); c=compose(obj_base, p5_in) — obj_base/p5_in params restored, replacing the draft's default-base + extracted-matrix operands; result=combine(&a,&c) (m0c0=a then combine with c); clamps in canon order d00[0],d11[0],d00[1],d11[1],d00[2],d11[2] with the same eps; e=result; symmetrize(&e); composed=compose(&result,&b) (updated b); *out_matrix=*stored_b (= obj->m300, canon's *p4 source — the stored field, not local b); *out_ptr=composed. Operand flow matches canon at every step.

### 00a7c820 sweep_matrices (solver) — PASS
- Canon: first=maxOf(start−1,0); i=first; if(first){ state=elems[i−1].s4; prev=&elems[i−1].s2 } else { state.setZero(); prev=&state }; for(;i<end;++i) FUN_00a798b0(Flag(end−i−1 != 0), &elems[i], &mats[i], &state, &prev).
- Port final: first=(start−1).max(0); first>0 branch takes init param (s4-value, s2-value) supplied by caller — the dropped initialization is restored; first==0: state zero and `prev = state` (canon's prev=&state represented by value at the seam boundary, consistent with the draft's seam design); loop i in first..end with has_next=(end−i−1)!=0. Match.

### 00a7e0c0 support_pair (solver) — PASS
- Canon: first->Support(direction, result.first); negDir=(−x,−y,−z) (w untouched; rotation-only use); dirB=SetRotatedInverseDir(transform.rotation, negDir); second->Support(dirB, result.second) — result.second receives the LOCAL support point; secondInA=SetTransformedPos(transform, result.second) (separate local); result.difference=SetSub4(result.first, secondInA).
- Port final: second.support(&dir_b, &mut result.second) writes the local point directly into result.second; second_in_a = transform.transform_pos(&result.second); difference = first.sub4(&second_in_a). The draft's A-space store into result.second is fixed. Match.

### 00a7e290 test_triangle (solver) — PASS
- Canon: edges e0/e1/e2 = pos − tri.m_p0/m_p1/m_p2; bary via helper (seam); if bary.compareLessThan4(m_40) & 0xe { *result=0; return 1 }; a=0; if shape->FUN_00a7fed0(tri,pos,&a,&b) { *result=3; return 1 }; if shape->m_0C − shape->m_10 + 100 < a { *result=2; return 1 } — INTEGER arithmetic (m_0C/m_10/a are int); if shape->FUN_00a991d0(a, b, pos) { *result=3; return 1 }; return 0.
- Port final: a_limit_base/a_limit_sub are i32 params; comparison `a_limit_base - a_limit_sub + 100 < a` in integer arithmetic (draft's f32 compare fixed); pred_b now invoked as pred_b(a, b, pos) — pos passed as canon does; bary mask & 0xe predicate equivalent (any of y/z/w components below tolerance); result codes 0/3/2/3 and returns 1/1/1/0 in canon order. Match.

### 00a7fe10 ClipPlane::clip (solver) — PASS
- Canon: diff[i]=point[i]−origin[i]; t=(float)(n1·diff[1] + n0·diff[0] + n2·diff[2]) (that summation order); result=1; if t>*lo { if t<*hi *hi=t } else { double t2 = t + DAT_00e01a58; if *lo < t2 *lo=(float)t2; result=2 }; if *lo>=*hi return 4; return result. DAT_00e01a58 is declared `extern double` in the canon file (line 970) — the add and the comparison are DOUBLE precision, narrowing only on store.
- Constant: port uses 1.0000000116860974e-07f64, the double expansion of the canon data value (same literal appears in f3blk_005c0000_o2.cpp:13942).
- Port final: t computed in canon's n1,n0,n2 order; t2 = t as f64 + 1.0000000116860974e-07f64; comparison (*lo as f64) < t2; store *lo = t2 as f32; result=2 in the else branch; lo>=hi → 4. Match.

## Conclusion
- **13/13 rows PASS** on element-level re-audit of the final form (fd84471), and RA-27's own scoped run is green (68 passed / 0 failed).
- Combined with VV-09F's class-(a) audit of the other 40 rows, the 53-row file f3blk_00a60000_o2_2.cpp (ledger-G032) satisfies the UNPROVEN-MARKER GATE conditions (a) element-level re-audit record exists for all rows, (b) scoped test measured green, (c) judge≠implementer for all 53 rows — and is **merge-ready** from this lane's judgement. Ledger flip itself was NOT performed by this lane (per brief).
- Scratch: ~/workspace/openfallout3/ra27-scratch/ (ledger extracts, fix diff, test log); test clone retained at ~/workspace/openfallout3/ra27-clone with its private target dir deleted.
