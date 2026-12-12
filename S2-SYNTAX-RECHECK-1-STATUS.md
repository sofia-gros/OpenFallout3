# S2-SYNTAX-RECHECK-1 — syntax-form recheck of held MISMATCH / FAIL / pending records (VM, READ-ONLY)

- Lane: S2-SYNTAX-RECHECK-1. Date: 2026-12-05. READ-ONLY: no ledger edits, no code edits, no flips, no builds/tests run.
- Standard applied: OWNER RULING 2026-12-05 09:35 JST (recorded in STEP2-STATUS.md, interim 09:37 JST) — syntactic form does NOT need to match when the computation trace is identical (conditions + order, iteration count + order, assignment/computation order, call order, side effects, constants). Traps that remain mismatches: lazy iterators moving when side effects fire, early-exit placement (break/continue/return), short-circuit evaluation order, overflow semantics.
- Certification bar (per brief): a candidate must be provable **from the record text alone** as held ONLY for a form difference with an identical trace. Anything needing fresh binary work goes to "needs re-audit", not "certifiable".

## Sources scanned

- All `S2-RA-*-STATUS.md` files in `~/workspace/openfallout3/` (plus the other `S2-*-STATUS.md` files for the same phrasings) — 170 lines containing `MISMATCH` across 41 RA files, plus all `UNPROVEN` / `NOT-PASS` / held-pending sections.
- All `audit/chunks/ledger-*.tsv` (435 files): **825 rows** currently verdicted `関数あるが中身が違う` (関数があるが中身が違う). Every such row's `difference` field was keyword-scanned (syntax/構文/form-only, iterator/loop idiom, equivalent/等価, same/identical trace, early-exit/break, lazy/遅延, short-circuit/短絡, overflow) and the hits were read individually; the shortest difference fields were also read individually.
- `STEP2-STATUS.md` recorded held sets (incl. the IMGCONVERT 7-row face-offset hold and the S003-NEXT held rows).

## (a) Certifiable-now candidates — COUNT: 0

**Zero.** No held row's record states that its ONLY difference from canon is syntactic form with an identical computation trace.

Why zero is the honest result: every form-flavoured difference found in the records is bundled in the same record with a trace-changing element — a caller-visible state write-back, a missing/extra conditional branch or shortcut, a sentinel, a different comparison semantics, or a precision/overflow element (details in (b)). The records that *do* state pure form equivalence are already PASS and already flipped / flip-scoped, so they are not held rows, e.g.:

- S2-RA-IMGCONVERT-FIX-STATUS.md item 8 (already PASS, in the 45-row flip scope): *"Port level_byte_size compressed branch: ((w+3)&!3 × (h+3)&!3) >> 4 × (8 for Dxt1 else 16) … ✓ (mathematically identical to the pre-fix ceiling formula, as the fix lane noted — shape change only.)"*
- S2-RA-NIAVOBJECT-R-STATUS.md item 4 (already PASS): *"Brace removal — PASS (syntax only). The node.rs hunk removes exactly the one extra closing `}` after impl NiAVObject … no other token changes in the hunk."* — and item 1's *"within the original audit's disclosed two-phase → one-pass modelling"* placement note, likewise already PASS.

No other record in the scanned set makes a form-only claim about a still-held row.

## (b) Needs-re-audit near-misses — COUNT: 27 rows in 5 classes

Each class below *looks* form-flavoured at first glance but is **excluded from certification** for the stated trap / trace reason. Re-audit (fresh binary work) would be needed to separate any form-only residue from the trace-changing element; none is certifiable from the record text alone.

### B1. Cached-index linear walk vs fresh binary search — 9 rows — EXCLUDED: state write-back + shortcuts + sentinels change the trace

- ledger-G062.tsv **008a2be0**: *"canon searches from the cached ruiLastIndex with a forward linear walk and writes the found index back - port does a fresh binary search"* — bundled in the same record with (1) per-type dispatch differences (Quadratic/Euler keys). The write-back is a caller-visible side effect the port lacks.
- ledger-G062.tsv **008b9ff0**: *"canon maintains per-channel cached last key indices … port binary-searches fresh each call"* — bundled with *"m_bPoseValid shortcut and m_fLastTime==time shortcut return the stored default without re-evaluating"* (early-exit placement trap).
- ledger-G062.tsv **008c2c00**: *"canon evaluates through TimedRotationKey::InterpolatePosition with cached last key index … port uses binary search + slerp/SQUAD only"* — bundled with the `m_fLastTime` cache shortcut and the invalid-quaternion sentinel / bool result the port lacks.
- ledger-G061.tsv **008a1080**: *"search method differs (canon: linear scan from cached *lastIndex, updated in/out; port: stateless binary search) ; canon dispatches per-type interp via function table DAT_011f3c90, port inlines formulas ; canon has time==-FLT_MAX first-key shortcut, port none ; canon caller-visible lastIndex state absent in port"* — the record itself lists three trace differences besides the search form.
- ledger-G061.tsv **008a12b0**: *"canon delegates to cached-index InterpolatePosition, port binary search"* — bundled with *"empty-key case differs (canon returns -FLT_MAX sentinel value; port returns None …)"* and *"endpoint comparison differs (canon strict > for last key, port >=)"* (early-exit / boundary-condition trap).
- ledger-G061.tsv **008a1920**: *"canon uses cached lastIndex linear scan + per-type function table DAT_011f3ca8; port stateless binary search + inlined per-component formulas ; canon time==-FLT_MAX shortcut absent in port"*.
- ledger-G061.tsv **008c37c0**: cached `m_uiLastKeyIndex` + binary-search port — bundled with `m_fLastTime` caching and the `-FLT_MAX` invalid-point sentinel returning false, which the port does not reproduce.
- ledger-G061.tsv **008a1b40**: *"endpoint strictness and search method differ as in InterpolatePosition row"* — bundled with the empty-case difference (canon returns default point DAT_011f365c; port None → caller pose fallback).
- ledger-G060.tsv **008a36f0**: *"port ignores the key group key type, keeps no last-index c[ache]"* — bundled with *"canon early-returns key[0] when uiNumKeys == 1 OR fTime == -3.4028234663852886e+38 (sentinel) — port has no sentinel element"* (early-exit trap).

### B2. Conversion whose final results coincide — 1 row — EXCLUDED: overflow semantics + precision element differ

- ledger-S003.tsv **0044a250** (`round_up_float`), per S2-RA-S003-NEXT13-STATUS.md (verdict NOT-PASS): *"I traced that the final results coincide for all inputs (ceil composition: trunc-then-conditional-+1 ≡ round-then-conditional-+1; overflow/NaN both yield the indefinite −2^31, then +1.0 because the comparison is unordered/false), so the observable outputs appear equal, but the conversion ELEMENT is not the binary's, and per the unproven-marker gate that is not a PASS. Additionally … the binary compares and adds 1.0 in x87 double precision … the port computes in f32 — a disclosed double-rounding corner."* The record itself names an overflow/NaN element and a precision difference; the port also hard-codes only the fallback (`fistpll`) path of a dispatching CRT helper. Needs the record's own fix direction (model truncation / prove the dispatch flag) plus re-audit — not a form-only flip.

### B3. Version-gate branch absent, fields agree on FO3 streams — 2 rows — EXCLUDED: a missing conditional branch is a trace difference, not a form difference

- ledger-G062.tsv **008bb690**: *"the pre-0x0A010068 ResetStreamState branch is absent; FO3 streams (20.2.0.7) never take it, so parsed fields agree, but the operation sequence differs"* — the record itself says the operation sequence differs; the condition evaluation / branch is a trace element.
- ledger-G062.tsv **008b01b0**: *"canon reads the interpolator only under the base LoadBinary version gate (>=0x0a010068) and calls ResetStreamState for older streams - port reads it unconditionally and has no stream-state reset (equivalent only for FO3-version streams)"* — equivalence is explicitly conditional, and *"canon's base load is the refcounted NiStream object load - port reads a plain i32 block index"*.

### B4. IsEqual: raw index compare vs recursive sub-object compare — 8 rows — EXCLUDED: comparison semantics (result values) can differ; target inclusion also differs

- ledger-G072.tsv **00aca760**: *"canon base IsEqual excludes target; port includes target (field sets otherwise identical)"*.
- ledger-G072.tsv **00ac9ce0**: *"canon compares the linked collider object by sub-object IsEqual; port compares its raw index"*.
- ledger-G072.tsv **00acd990**, **00acef50**, **00ac3060**, **00abfc60**, **00acf3e0**, **00ad1f10**: same pattern (recursive sub-object IsEqual vs raw block-index compare, in several rows plus target inclusion / manager presence-only differences). Index equality and sub-object equality return different results for distinct-but-equal objects — a computation difference, not a vehicle difference.

### B5. IMGCONVERT per-face offset stride hold — 7 rows — EXCLUDED: the offset *values* differ (computation, not form), and the element is unproven

- ledger-G067.tsv **00857670, 00857b00, 00857f90, 00842720, 00842c30, 00844970, 00844be0**, held pending per S2-RA-IMGCONVERT-FIX-STATUS.md item 8: *"the canon pixel region is laid out with a per-face stride of align4(total_level_bytes), but the port's `pixels_offset` uses `face * offsets[mipmap_levels]` = face × total (unaligned) … When total_level_bytes % 4 == 0 the two coincide; they differ for multi-face data whose total is not a multiple of 4."* Different computed offsets on real inputs = different trace. (The same file's genuinely form-only item — the ceiling-formula shape change quoted in (a) — was already PASS and is not part of this hold.)

## Other trap hits checked and excluded (not near-misses)

- ledger-G012.tsv **004cf050**: the word "lazy" appears as *"canon is lazy and gated - if HasData() return true; … Port has no lazy [load]"* — a missing gated early-return load path (early-exit + side-effect timing), i.e. the lazy-evaluation trap itself, not a form difference.
- ledger-S017.tsv **006e18e0**: overflow handling differs substantively — *"on overflow CALL FUN_006cd570 … the SAVELOAD error reporter, after which execution continues; port … ABORTS the whole write with Err on overflow"* (overflow-semantics trap).
- All remaining `MISMATCH` / `NOT-PASS` reasons in the RA files name substantive differing elements (missing calls, wrong constants, different algorithms, missing branches, unproven modelled seams) with no form-only claim; the `UNPROVEN` / `MODELLED-UNPROVEN` holds are missing-evidence holds, not form holds.

## (c) Counts

| Class | Count |
|---|---|
| (a) Certifiable-now (form-only, identical trace, provable from record text) | **0** |
| (b) Needs-re-audit near-misses | **27** (B1: 9, B2: 1, B3: 2, B4: 8, B5: 7) |
| Ledger rows scanned (`関数あるが中身が違う`) | 825 |
| RA-file MISMATCH lines scanned | 170 |

Bottom line for the Window 22 rollup: **the 09:35 syntax ruling flips nothing on the existing records alone.** The held records were written under the element-exact standard and, wherever a form-flavoured difference appears, the same record also documents a trace-changing element. Any future gains from the ruling would come from fresh re-audits written against the trace standard (B1–B5 are the candidate pools, in that priority order), not from re-reading these records.

S2-SYNTAX-RECHECK-1 done. No flips, no edits outside this status file.
