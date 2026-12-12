# S2-RA-NEXTWAVE-B004-2 — STATUS (independent re-audit of FIX, FINAL)

Lane: light re-audit of S2-NEXTWAVE-B004-FIX (7 commits 5a81ce9..e1d2cb6 over 3154ea6,
branch nextwave-b004-draft, clone step2-scratch-nextwave-b004/work). VM only, read-only
draft tree (git status clean before and after). Date: 2026-12-06 12:42–13:00 JST.
Method: every item re-compared element-by-element against its ledger trace
(audit/chunks/ledger-*.tsv field 6, read directly by this lane); format_g additionally
probed against C %g semantics with this lane's own values.

## Headline: all 6 fixed items PASS → 6 flip-eligible additions. Suites reproduced 1076/0.

## Per-item verdicts

1. **G067:4 + G067:9 — format_g: PASS (flip-eligible).** Traces pin only the format
   strings / alloc sizes (+0x41 / +0x50, unchanged and already exact); the divergent
   element was the %g conversion itself. Fixed code: f32→f64 promotion, rounded exponent
   X from `{:.5e}`, exponent form iff X < −4 or X ≥ 6, fixed decimals = 5−X, trailing
   zeros/dot stripped in both forms, exponent `e±XX` ≥2 digits, −0 → "-0". This lane
   compiled the landed function standalone and compared it against C `%.6g` (Python,
   f32-promoted values) on 36 values: **36/36 match**, including 12.345678 → "12.3457",
   both switch bounds (0.0001 fixed / 0.00001 → "1e-05"; 999999 fixed / 1000000 →
   "1e+06"), rounding bumps across the bounds (999999.9 → "1e+06", 99999.99 → "100000",
   0.9999999 → "1"), negatives, ±0, f32 extremes (3.40282e+38, 1.17549e-38).
   Test-literal independence: the 2 new tests contain **18** format_g assertions (10 + 8),
   not 20 as the FIX status states — a reporting inaccuracy in the FIX lane's count, not
   a code defect. All 18 literals hand-verified against %g by this lane (they are a
   subset of the 36 probe values, all matching); the divergent ones (12.345678,
   1234.5678, 123456.7, 0.12345678) genuinely separate 6-significant-digit from
   5-decimal-place readings, and the bound literals pin the rounded-exponent switch.
2. **G067:94 — dither-clone: PASS (flip-eligible).** Trace: alloc; IF copy {ctor; vtable;
   unk18=0} ELSE copy=0; process call UNCONDITIONAL; `copy->unk18 = unk18`
   UNCONDITIONAL; RET. Fixed code matches element-for-element: process call runs either
   way; `process_clone_called_with_null` now captures `copy.is_none()` at the actual
   call (was hardcoded false); the field-18 store is performed on the success path and
   recorded on the null path as the new `field_18_store_fault_on_null: true` marker —
   exactly the RA fix direction (canon's null-path fault modelled as a marker, since the
   port cannot fault). `field_18_copied` correctly stays false on the null path.
3. **G068:318 — SCM ctor: PASS (flip-eligible), with the adjudication below.** Trace
   (read directly): base ctor; vtable stamp; AssignFixedString(a); m_countA = aiCountA;
   m_zero18 = 0; m_arrA = alloc(aiCountA*8) iff countA != 0 else 0; m_countB = aiCountB;
   m_zero20 = 0; m_arrB = alloc(aiCountB*8) iff countB != 0 else 0; RET. Fixed code
   performs every one of these stores, in exactly this order, with both array stores
   real (the discarded `_arr_b` is gone) and the name handle stored separately from
   m_arrA (the old +0x10 collision is gone).
   **Adjudication of the FIX lane's flag:** the trace records NO byte offsets at all —
   it pins field identities, distinctness (AssignFixedString's target and m_arrA are
   different members), values, alloc sizes (count*8), the conditional structure, and
   the store order. The code's offsets (+0x10 name, +0x14, +0x1c, +0x24, +0x28) and the
   0x28→0x2c object size are therefore model slots, not trace claims — the same status
   as opaque vtable ids and seam slots throughout this bundle. Nothing in the trace
   contradicts them, and every element the trace DOES pin is now proven. The FIX lane's
   "other offsets aren't trace-recorded" note is accurate and the modelling is
   acceptable; the row is fully proven at the trace's own granularity. Flip-eligible.
4. **G071:34 — compose order: PASS (flip-eligible).** Trace: `translation +
   ComputePositionAtTime(scale, rotation * other.translation)`. Fixed code:
   `translation.add(rotation.mul_vec(other.translation).scale(self.scale))` — rotation
   applied to other.translation first, scale second, exact association. Caller claim
   verified: within the bundle, the only caller of this `Transform::compose` is
   world_rows.rs:55 (the UpdateWorldLoc model); the other `compose` definitions in the
   tree are different types in other modules (lib.rs NiTransform, fo3_render
   Transform), untouched and out of scope. G067:5's Bound::update_from (collision_rows)
   does not use compose, as the FIX lane claimed.
5. **G111:69 — traverse mark: PASS (flip-eligible), one model note.** Trace: flags
   lookup doubled, flags|4 store, name-compare == 0 gate (all already exact), member
   fetched via FUN_009b06b0(2), definition via FUN_009b0650(4), write
   `member[definition->fieldOffset] = 0x19`. Fixed code writes
   `node.member_bytes(2)[offset] = 0x19` — the RA-named divergent element (offset
   ignored) is fixed exactly; the definition fetch is doubled (2 calls, as traced).
   Model note (non-blocking): `member_bytes` is invoked 3× — the 2 trace-doubling
   discards plus the write access itself — where the trace records the member getter
   2× and canon's write reuses the fetched pointer. The seam getter is a
   side-effect-free accessor, so no value, order, or side effect diverges; the write
   target, index, and value are exact. Named here for the record; not a FAIL element.
6. **Test correction — segment_closest_points_parallel_offset: PASS.** Diff of the
   test file against 3154ea6 confirms the ONLY change to that test is the expectation
   `assert_eq!(code, 10)` → `assert_eq!(code, 5)` plus the comment replaced with the
   RA reasoning ("s=1, t=1 via the denom=0 pre-test (code=1 -> overwritten 4 -> |=1
   -> 5); squared_distance 9.0"); the squared_distance assertion and inputs are
   untouched. (The same file also gained the 2 new format_g tests of item 1 — an
   addition, not a change to any existing test.)

## Untouched-PASS confirmation
`git diff 3154ea6..HEAD` touches exactly 5 files (byte_model.rs, clone_rows.rs,
common.rs, mapper_rows.rs in fo3_physics, nextwave_b004_tests.rs), and every hunk is
confined to the 6 fixed items above (format_g + compose in common.rs; the SCM ctor;
clone_culling_property; mark_traversed_node; test additions + the one corrected
expectation). No code of any of the 56 previously-PASS rows was modified; G086:2's
implementation is untouched and its test now passes (see below), so **the RA gate
note on G086:2 is satisfied** — the flip can land with a green scoped suite.

## Suite reproduction (this lane, flock, CARGO_BUILD_JOBS=2, RA lane's warm ra-target)
fo3_gamebryo_core lib **1013/0**, fo3_physics lib **60/0**, integration **1 + 2
passed**, doc-tests 0 → **totals 1076 passed / 0 failed** — exactly the FIX lane's
numbers, independently reproduced.

## Flip-eligible additions (6)
ledger-G067:4, ledger-G067:9, ledger-G067:94, ledger-G068:318, ledger-G071:34,
ledger-G111:69. Plus confirmation: ledger-G086:2's gate note (test-literal correction)
is now satisfied. NOT changed by this audit: ledger-G068:315 stays held (PC constant
extraction), ledger-G098:9 stays attribution-blocked, all 16 holds stand.
Running flip-eligible total for bundle B004 if the coordinator accepts this audit:
56 (RA-1) + 6 = **62**, with G086:2 already inside the 56 and now gate-clear.

## Compliance
Read-only audit: draft tree unmodified (git status clean at e1d2cb6 after the test
run). Probe scratch was created and deleted under step2-scratch-nextwave-b004/;
no new target dir (reused ra-target). No PC work.
