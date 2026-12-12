# S2-RA-SYNTAX-B1B — B1 class SECOND HALF fresh re-audit (VM, READ-ONLY)

- Lane: S2-RA-SYNTAX-B1B. Date: 2026-12-05. VM only. READ-ONLY audit: no commits, no ledger edits, no builds/tests.
- Standard: OWNER RULING 2026-12-05 09:35 — computation TRACE must match (conditions+order, iteration count+order, assignment/computation order, call order, side effects, constants, early-exit placement, short-circuit order, overflow semantics); syntactic vehicle may differ. PASS only if every element proven; no unproven/modelled item may attach to a PASS.
- Source record: S2-SYNTAX-RECHECK-1-STATUS.md class B1 lists 9 rows in order. Sibling B1A takes rows 1–4 by the ordering rule. THIS lane took rows 5–9 of 9 (per brief). No overlap.

## Exact row set audited (rows 5–9 of the B1 list, in listed order)

| # | Ledger | Line | VA | Canon function | Port function |
|---|---|---|---|---|---|
| 5 | ledger-G061.tsv | 62 | 008a12b0 | NiFloatKeyA26::GetValueAtTime | sample_float_channel (animation.rs:89) |
| 6 | ledger-G061.tsv | 67 | 008a1920 | PositionKeyInterpolator::InterpolatePosition | sample_vector3 (animation.rs:258) |
| 7 | ledger-G061.tsv | 302 | 008c37c0 | NiPoint3Interpolator::Update | sample_point3_interpolator/_depth (animation.rs:1707/1711) |
| 8 | ledger-G061.tsv | 68 | 008a1b40 | GetKeyPosAtTime | sample_vector3 (animation.rs:258) |
| 9 | ledger-G060.tsv | 69 | 008a36f0 | InterpolateBooleanKey | sample_bool_keys (animation.rs:1405) |

## Method / evidence

- Binary arbiter: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified cca1519163124089e768cfe336c416a5. Capstone disassembly of all 5 VAs (+ tails) in scratch: disasm.py / disasm.txt / disasm2.txt under ~/workspace/openfallout3/step2-scratch-ra-syntax-b1b/.
- Constants read from the binary with a section-aware VA→offset map: double @0xdb7268 = −3.4028234663852886e+38 (−FLT_MAX); invalid point @0xf7933c = (−FLT_MAX, −FLT_MAX, −FLT_MAX). The .data globals (g_fDefaultValueA26 @0x1091ea0, default point @0x1091eac, interp tables @0x10924f0 / @0x1092550) are runtime-initialised (file bytes are not the values); their trace role (read/return/dispatch/write-back) is what is audited.
- Port read as WHOLE file (animation.rs, 2,286 lines, branch-p12-anim tree), incl. the shared helper key_segment (lines 21–38).
- f3_decomp cross-check: nifloatkey.cpp (GetValueAtTime @fnv 0x00a26d70; InterpolateKey @0x00a26b40), niposkey.cpp (InterpolatePosition @0x00a27490; GetKeyPosAtTime @0x00a276a0), niboolkey.cpp (InterpolateBooleanKey @0x00a29250), nipoint3interpolator.cpp (Update @0x00a49870). Decomp bodies agree with the binary disassembly on every element cited below.
- Note on the search-form itself: the binary's walk is unrolled ×4 (008a1920 / 008a36f0) but checks candidate upper keys in strictly ascending order and lands on the same segment as the scalar walk (fix-ups at 008a1aa0/aa8/ab0, 008a38d3/e1/ef) — the unrolling is form, not trace. The walk-vs-binary-search difference is therefore NOT by itself the failing element in any row below; each row fails on separately named, proven trace elements. (One search-related trace element does remain: with duplicate key times, canon's forward walk from the cached index selects the FIRST segment whose upper time ≥ time, while the port's `binary_search_by` returns an arbitrary match among equals — different k0/k1 pair, different interpolation inputs.)

## Shared port facts (whole-file)

- key_segment (animation.rs:21–38): binary search; returns None if len<2, time≤first, or time≥last; alpha = (time−t0)/span only if span > 1e-6, else alpha = 0.0. Canon's normalised-time division is UNGUARDED in every row below — for duplicate-time segments canon divides by zero and feeds inf/NaN into the interp function; the port substitutes 0.0. Different computed values.
- No port function in scope takes or returns a cached last index, holds m_fLastTime/m_kValue state, or dispatches through a per-type function table; per-type behaviour is inlined match arms whose equality to the canon table targets was not (and in this audit could not be) proven — the table pointers are runtime-initialised.

## Per-row verdicts — 0 PASS / 5 FAIL

### Row 5 — 008a12b0 GetValueAtTime — **FAIL**
Canon trace (binary 008a12b0): (1) uiNumKeys==0 → `fld [0x1091ea0]; ret` — returns the g_fDefaultValueA26 global. (2) fTime < keys[0].time (strict, x87 fcomp/test ah,0x41) → return keys[0].value. (3) fTime > last key time (strict, test ah,5 + jp) → return last value. (4) otherwise delegate: local uiLastIdx := 0 pushed by ref, call 008a1080 (InterpolatePosition/InterpolateKey), whose trace includes the count==1 ‖ time==−FLT_MAX shortcut, cached-index forward walk, unguarded normalised t, DAT_011f3c90[type] dispatch, and *lastIndex write-back (to the local here).
Port (sample_float_channel): empty → None; len==1 ‖ time ≤ first → first; time ≥ last → last; else binary search + inlined formulas.
Named differing/unproven elements:
- **Empty-case result differs (proven):** canon returns the default-value global; port returns None and callers substitute a pose value — a different value flowing through the trace.
- **Normalised-time guard differs (proven):** delegate's division is unguarded; port key_segment substitutes alpha=0.0 for span ≤ 1e-6 (duplicate-time segments produce different values).
- **Table-dispatch equivalence unproven:** canon calls DAT_011f3c90[type]; port inlines formulas. Not proven equal per type.
- Endpoint equality (time == first/last) takes different paths (canon delegates, port early-returns); results coincide there via the delegate's t=0 / run-off-end semantics, so this is noted but is not a failing element on its own.

### Row 6 — 008a1920 PositionKeyInterpolator::InterpolatePosition — **FAIL**
Canon trace (binary 008a1920 + tail at 008a1aba): (1) count==1 ‖ time == −FLT_MAX (fcom vs double @0xdb7268) → return keys[0] pos. (2) lower := lastIndex (CALLER-SUPPLIED cached index, read in); lowerTime := keys[lower].time; if time < lowerTime → lower:=0, lowerTime := keys[0].time. (3) forward walk upper=lower+1..last, break at first upperTime with time ≤ upperTime. (4) normalizedTime := (time−lowerTime)/(upperTime−lowerTime), unguarded. (5) CALL table[type] @0x10924f0 (ledger DAT_011f3ca8) with (normalizedTime, key[lower], key[upper], &result). (6) **lastIndex := lower written back through the reference argument** (008a1b01 `mov [eax], edi`).
Port (sample_vector3): stateless; empty → None; len==1 ‖ time ≤ first → first; time ≥ last → last; else key_segment + inlined per-component formulas.
Named differing elements (all proven from binary/decomp vs port text):
- **Caller-visible write-back absent:** canon writes lastIndex=lower to the caller's variable; port has no last-index parameter at all.
- **Cached-index input absent:** canon's segment search starts at the caller's cached index; port always binary-searches the whole array (with duplicate times this also changes segment selection, see Method note).
- **Result divergence for time < keys[0].time (proven):** with lastIndex=0 and ≥2 keys, canon's walk breaks at upper=1 with a NEGATIVE normalizedTime and extrapolates through the table function; port clamps and returns keys[0].value. Different returned values.
- **Guarded vs unguarded division** (span ≤ 1e-6 → alpha 0.0 in port; canon inf/NaN into the table function), incl. canon's run-off-end case (time > last key time: denominator 0, upper = last+1) vs port's early return of the last value.
- **Table-dispatch equivalence unproven** (canon calls table[type]; port inlines).

### Row 7 — 008c37c0 NiPoint3Interpolator::Update — **FAIL**
Canon trace (binary 008c37c0, this=esi): (1) m_fLastTime (this+8) == time (fucomp; unordered → not-equal path) → value := m_kValue (this+0xc..0x14); return true iff m_kValue != invalid point @0xf7933c (−FLT_MAX×3), else return false. No re-evaluation. (2) else pData := m_spPosData (this+0x18); if pData && numKeys>0 → m_kValue := InterpolatePosition(time, keys, type, numKeys, &m_uiLastKeyIndex (this+0x1c), keySize) — call 008a1920 at 008c386d, result stored to this+0xc..0x14, cached index written back by the callee. (3) if m_kValue == invalid point → return false WITHOUT writing the out value and WITHOUT updating m_fLastTime (008c38c1). (4) else value := m_kValue; **m_fLastTime := time** (008c38e1 `fstp [esi+8]`); return true.
Port (sample_point3_interpolator_depth): a pure function of (kf, interp_idx, time) returning Option<Vec3>.
Named differing elements (proven):
- **m_fLastTime cache early-exit absent:** port re-evaluates on every call; canon returns the stored m_kValue with no evaluation when time repeats.
- **Invalid-sentinel bool result absent:** canon returns false and leaves the out value and m_fLastTime untouched when the result is the invalid point; port has no bool channel at all and, on a NiPosData whose sampling yields None, substitutes the stored pose value via `.or(Some(v3(&pi.value)))` — the exact substitution canon refuses to make.
- **State side effects absent:** canon writes m_kValue and m_fLastTime; port writes no state.
- **Cached m_uiLastKeyIndex write-back absent** (inherited from Row 6's callee).
- Port additionally branches on block types canon Update never touches (blend / BSpline-comp / path interpolators, depth>4 recursion guard) — different operation sequence for the same entry point.

### Row 8 — 008a1b40 GetKeyPosAtTime — **FAIL**
Canon trace (binary 008a1b40): (1) count==0 → return the default-point global DAT_011f365c (008a1bda copies 12 bytes from 0x1091eac). (2) time < keys[0].time (strict) → keys[0] pos. (3) time > last key time (strict, test ah,5 + jp) → last pos. (4) otherwise delegate to FUN_00a27490 = 008a1920 with a local lastIndex := 0 passed by ref (008a1bc5 `mov [esp+0x38],0`; call at 008a1bcd) — inheriting Row 6's walk, unguarded normalised time, and table dispatch (the write-back lands in the local and is discarded, so it is not caller-visible in this row).
Port: the same sample_vector3 as Row 6.
Named differing elements:
- **Empty-case result differs (proven):** canon returns the default point; port returns None → caller pose fallback.
- **Inherited delegate elements differ/unproven:** unguarded division vs port's span guard; table[type] dispatch vs inlined formulas (unproven equivalence).
- Endpoint equality paths differ (canon delegates at time == first/last; port early-returns) — results coincide there, noted, not a failing element on its own.

### Row 9 — 008a36f0 InterpolateBooleanKey — **FAIL**
Canon trace (binary 008a36f0 + tail at 008a3879): (1) uiNumKeys==1 ‖ fTime == −FLT_MAX (fcom vs double @0xdb7268; taken path lands at 008a3902) → return key[0].m_bValue (byte at keys+4). (2) uiLastIdx := *puiLastIdx (caller cached index read in); fLastTime := keys[uiLastIdx].time; if fTime < fLastTime → uiLastIdx:=0, fLastTime := keys[0].time. (3) walk i=uiLastIdx+1..uiNumKeys−1 ascending, break at first fNextTime with fTime ≤ fNextTime, advancing fLastTime/uiLastIdx per step. (4) fNormTime := (fTime−fLastTime)/(fNextTime−fLastTime), unguarded. (5) CALL table[uiType] @0x1092550 (ledger DAT_011f3d08) with (fNormTime, key[uiLastIdx], key[i], &bResult). (6) ***puiLastIdx := uiLastIdx written back** (008a38bc `mov [eax], edi`); return bResult.
Port (sample_bool_keys): takes only the key group + time; scans from the start and returns the last key with k.time ≤ time (pure step semantics).
Named differing elements (proven):
- **Caller-visible write-back absent:** canon writes *puiLastIdx; port keeps no last-index state in or out.
- **Key type ignored:** canon dispatches on uiType through the table; port never consults group.interpolation. Outcomes agree only for the step interp function (per the ledger record); for any other type the canon result is produced by the table function from fNormTime and both bracketing keys — a computation the port does not perform. Equivalence for non-step types is unproven and, as specified, not implemented.
- **fNormTime computation absent** in port (see above).
- **Sentinel early-return not reproduced as an element:** canon returns key[0] immediately when fTime == −FLT_MAX; port reaches key[0] only by its generic branches — with duplicate −FLT_MAX key times the port's scan advances past key[0] and returns a later key's value where canon returns key[0]'s.

## Summary

| Row | VA | Verdict |
|---|---|---|
| 5 | 008a12b0 | FAIL |
| 6 | 008a1920 | FAIL |
| 7 | 008c37c0 | FAIL |
| 8 | 008a1b40 | FAIL |
| 9 | 008a36f0 | FAIL |

**PASS 0 / FAIL 5.** No row in the B1 second half is certifiable under the trace-not-syntax standard: in every row the search-form difference is bundled with at least one proven trace difference (caller-visible last-index write-back in rows 6 & 9 and via the callee in row 7; empty-case sentinel/default results in rows 5 & 8; m_fLastTime cache + invalid-point bool result in row 7; negative-normalised-time extrapolation in row 6; type-dispatch ignored in row 9; guarded-vs-unguarded normalised-time division in rows 5, 6, 8, 9), plus the per-type table-dispatch equivalence remaining unproven in rows 5, 6, 8. No flips recommended. Scratch: ~/workspace/openfallout3/step2-scratch-ra-syntax-b1b/ (disasm.py, disasm.txt, disasm2.txt).

S2-RA-SYNTAX-B1B done.
