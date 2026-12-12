# S2-RA-NEXTWAVE-B002 — STATUS (independent re-audit, VM-only, read-only)

Re-audit of draft lane B002 (branch nextwave-b002-draft, commits 6aafb38,
b86bd2c, fd6c39c, 8175f72, 3083358, 2d3b2c4) in
~/workspace/openfallout3/step2-scratch-nextwave-b002/work. Draft tree NOT modified.
Standard: element-level computation trace (condition evaluation + order,
iteration count/order, assignment/computation/call order, side effects,
constants) vs ledger traces + f3_decomp canon bodies extracted by the lane
(bodies/ in its scratch), with helpers verified in the canon units themselves.

## Headline

- **PASS 22 / FAIL 3** of the 25 implemented rows.
- **Flip-eligible: 22 rows** (exact list at the bottom).
- The 3 FAILs are the SaveGlobalData-family dispatchers, on ONE named element
  only (see Defect). Everything else in them is proven.
- Binary constants for 00a54650: **lane's reading CONFIRMED independently**.
- 55 holds: spot-checks confirm honest reasons, incl. the moved-to-hold row
  009604c0 (verified in depth below).
- Scoped suites re-run by this lane (flock, CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR step2-scratch-nextwave-b002/ra-target): **1730 passed /
  0 failed** across the seven touched crates (fo3_physics 57,
  fo3_gamebryo_core 1022, and 152+360+75+21+43 = 651 over
  fo3_combat/fo3_save/fo3_esm/fo3_script/fo3_render). This reconciles with
  the lane's report (57 + 1022 + a combined 1673 that evidently excluded
  fo3_physics' 57: 1673 + 57 = 1730).

## Focus-point findings

### (1) Binary constants (00a54650) — VERIFIED
Read directly from the binary (~/workspace/openfallout3/work/p3/Fallout3.exe,
md5 cca1519163124089e768cfe336c416a5, identical to step2-scratch-ra-n1's
Fallout3_ref.exe), .rdata section, by this lane:
- DAT_00dbe1e0 = bytes 0000003f = **0.5** (value40)
- DAT_00dbe620 = bits **0x3e4ccccd** = 0.2f (common: value44/50/54)
- DAT_00db91dc = bits **0x3d4ccccd** = 0.05f (value58)
Exactly as the lane read them. The rest of the row (init list order, count=5,
value48=1.0, value5C=0.0, enabled=true, pointer=0, both contexts = argument)
matches the canon body element-for-element. PASS.

### (2) Havok math transliterations — VERIFIED
- QsTransform apply (008d2b00): setMul4(scale, point) -> setRotatedDir ->
  setAdd4(translation, rotated). The setRotatedDir expansion was checked
  against its canon definition (f3blk_008c0000_o2.cpp): ret =
  (w*w - 0.5)*dir, addMul4(dot3(imag,dir), imag), addMul4Staged(w,
  cross(imag,dir)), result = ret+ret. Port identical (grouped dot has the
  same association; staged addMul is per-component identical arithmetic).
- Quaternion multiply (008d3290): cross(q0,q1), addMul4(q0.w, q1),
  addMul4(q1.w, q0), w = q1.w*q0.w - dot3(q0,q1), copy 4 components then
  overwrite w. Port identical, incl. setCross writing w=0 (canon header).
- Segment closest point (009a24d0): branch order (num<=0 -> b; len2<=num
  -> c; else interpolate), the double-precision first product in dp,
  and the per-component multiply order (num*nx, num*ny, nz*num, nw*num)
  all match canon exactly.
- OBB half-extent product (009e97e0): helper identity CONFIRMED — the
  file-local helper really is FUN_009e93b0 in the same canon unit, and its
  body (min/max init HK_REAL_MAX, numVertices/3 x 3 loop, stride advance,
  per-axis dot3 min/max, mid=(min+max)*0.5, half=(max-min)*0.5,
  center = mid0*axes0 + mid1*axes1 + mid2*axes2) matches the port's
  projected_bounds element-for-element. The caller's orthonormalisation
  also matches, including the two easy-to-miss details: the Gram-Schmidt
  projection uses the ORIGINAL axesIn[0]/axesIn[1], and axes[2] =
  cross(axesIn[0], axesIn[1]) (originals, not the orthonormalised pair).

### (3) SaveGlobalData dispatchers — dispatch proven, ONE divergent element
All three switches match canon case-for-case: same type sets, same handler
per type, same return values, RevertGlobalData type 3 flag gate before the
no-argument handler, types 1/8 returning false, FinishLoad handling only
2/5/6/10. Log string templates are character-exact:
"SAVELOAD: Unknown global data type %i in SaveGlobalData()",
"DEFAULT: Unknown global data type %i in FinishLoadGlobalData()",
"DEFAULT: Unknown global data type %i in RevertGlobalData()".
Divergent element: the canon format is **%i** — the unsigned `type`
argument is printed as a SIGNED int. The port formats a Rust u32
(unsigned). For data_type >= 2^31 the emitted log strings differ
(e.g. 4294967295 -> canon "-1", port "4294967295"). One-line fix:
format `data_type as i32` in the three format! calls. Until then these
3 rows are NOT flip-eligible under the fully-proven gate.

### (4) The lane's two corrected test expectations — VERIFIED hand-derived
- Segment closest point: the implementation matches canon (above); the
  corrected branch expectations follow from the canon formula.
- Box-distance permuted case (00817a50 test edge_case_with_permuted_axes):
  re-derived by hand from the canon dispatcher + helper 00817310 by this
  lane: extents (1,1,1), point (3,0.5,0.5), dir (-1,0,0) -> dispatcher
  picks core(1,2,0); fLSqr=1, fTmp=1.5 <= 2, fT=1.5, fDelta=-4,
  parameter=4, distance += 0.25+0+16-16 = 0.25, point -> (-1, 1, 0.5).
  The test's literals are exactly this. The second box test also
  re-derives cleanly (core(2,0,1), parameter 2, distance 20,
  point (1,-1,1)). Both are canon-derived, not fitted. The core itself
  matches helper 00817310 branch-for-branch (all 8 leaf cases, the two
  early returns, and the final corner case).

## Hold spot-checks (55 holds)
- **009604c0 (moved to hold) — HONEST, verified in depth.** The body calls
  hkQuaternion::set(hkRotation) (= FUN_00924360(const hkRotation&) in the
  units where it is named). Every occurrence of that callee in f3_decomp
  is a declaration or a call site — no definition body exists anywhere in
  canon (grep over all staging units). The ledger's own inlined expansion
  of this function (ledger-G083, row 00960bd0) also stops at
  `CALL frame.FUN_00924360(basis)`. VA 00924360's own ledger row
  (ledger-G042.tsv:144) is a different ICF-folded stand-in (a float*
  matrix fold), not this body. The conversion is therefore unprovable
  from canon, and the hold is correct.
- 00548740: body is exactly one call into the global manager entry with
  n*56 — matches its reason. 0090de30: single shape->getAabb call —
  matches. 009214d0: single call to the core integrate FUN_0091f230 —
  matches. 00403230: variadic forwarder into FUN_00c00fb1 — matches.
  00b9be60: extracted canon body is 24,211 bytes — the "complete zlib
  inflate state machine, needs its own lane" reason is accurate.
  00962850: the SPEC §7.5 expected hold. No spot-check contradicted its
  named reason.

## Per-row verdicts (25 implemented)

| VA | ledger:line | verdict | basis |
|---|---|---|---|
| 00983070 | ledger-G034.tsv:38 | PASS | comparator pa<pb \|\| (pa==pb && second<) exact |
| 008d2b00 | ledger-G023.tsv:214 | PASS | QsTransform apply + setRotatedDir canon-verified |
| 008d3290 | ledger-G023.tsv:213 | PASS | quaternion multiply exact vs canon body |
| 00a6b1f0 | ledger-G032.tsv:105 | PASS | corner order ++, +-, -+, -- exact |
| 009e97e0 | ledger-G030.tsv:249 | PASS | helper 009e93b0 identity + body verified |
| 00a559f0 | ledger-G034.tsv:51 | PASS | weld order, ordered[j]=i, count exact |
| 009a24d0 | ledger-G034.tsv:45 | PASS | segment closest point exact, incl. double product |
| 00979390 | ledger-G034.tsv:35 | PASS | helper 009792a0 = \|a-b\|<=0.001 all 4 components, verified in canon unit; loop short-circuit exact |
| 00a55490 | ledger-G031.tsv:305 | PASS | KDOP min/max per direction exact (thread-memory alloc/free are seam side effects) |
| 00986650 | ledger-G034.tsv:39 | PASS | init order + min priority (pb read before pa) exact |
| 0098b4c0 | ledger-G034.tsv:41 | PASS | every init-list literal matches |
| 00931ad0 | ledger-G034.tsv:25 | PASS | init list + SetOwnerPointer(this) + zeroes exact |
| 00a54650 | ledger-G031.tsv:300 | PASS | constants read from the binary by this lane (above) |
| 007c4480 | ledger-G034.tsv:10 | PASS | base(value), m_140=m_144=0, m_04=0x3d |
| 00880240 | ledger-G023.tsv:144 | PASS | null-source memset path, comps=(usComps-16) clamp 4, remap/sequential copy + zero pad exact |
| 00817a50 | ledger-G022.tsv:327 | PASS | dispatcher permutations + helper 00817310 all branches exact |
| 00833470 | ledger-G034.tsv:12 | PASS | version gate 0x0a00010e, count-- loop, head-prepend link order exact |
| 006f70e0 | ledger-G034.tsv:8 | PASS | flag -> true; else process talking callback; else false |
| 006f73e0 | ledger-G017.tsv:326 | PASS | bit-12 gate, cases {0,1,2,4,5,6,7,8} (no 3), inverted bit test exact |
| 006d1c50 | ledger-G017.tsv:315 | FAIL | dispatch proven; log %i signed-vs-unsigned divergence (Defect) |
| 006d1320 | ledger-G017.tsv:314 | FAIL | same single element |
| 006d2250 | ledger-G017.tsv:316 | FAIL | same single element |
| 004a3cc0 | ledger-G033.tsv:3 | PASS | prologue order, all 13 chunk cases + groups, advance-break, return true exact |
| 0051ed10 | ledger-G034.tsv:4 | PASS | print "Bye.", set quit-requested, return true, in order |
| 00baea20 | ledger-G033.tsv:332 | PASS | do-while token loop, all 8 codes, 13-element arrays, exact error string |

## Flip-eligible list (22) — ledger:line identity

ledger-G034.tsv:38 (00983070), ledger-G023.tsv:214 (008d2b00),
ledger-G023.tsv:213 (008d3290), ledger-G032.tsv:105 (00a6b1f0),
ledger-G030.tsv:249 (009e97e0), ledger-G034.tsv:51 (00a559f0),
ledger-G034.tsv:45 (009a24d0), ledger-G034.tsv:35 (00979390),
ledger-G031.tsv:305 (00a55490), ledger-G034.tsv:39 (00986650),
ledger-G034.tsv:41 (0098b4c0), ledger-G034.tsv:25 (00931ad0),
ledger-G031.tsv:300 (00a54650), ledger-G034.tsv:10 (007c4480),
ledger-G023.tsv:144 (00880240), ledger-G022.tsv:327 (00817a50),
ledger-G034.tsv:12 (00833470), ledger-G034.tsv:8 (006f70e0),
ledger-G017.tsv:326 (006f73e0), ledger-G033.tsv:3 (004a3cc0),
ledger-G034.tsv:4 (0051ed10), ledger-G033.tsv:332 (00baea20).

NOT flip-eligible: ledger-G017.tsv:314, :315, :316 (the three
dispatchers) until the %i formatting fix lands and is re-audited.
The 55 holds stand as named holds.
