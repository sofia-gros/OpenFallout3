# S2-RA-REHOME-BESPOKE-FP — STATUS (independent identity re-audit, read-only)

Lane: S2-RA-REHOME-BESPOKE-FP | VM-side, no code/ledger edits, no PC builds.
Target: A:\Project\openfo3-s2-w47 commit fc4b831e9d18838f01e5c1a90488929834726b3f (parent b88070e, int6 lineage) vs w27 originals BESPOKE-1 @ 1cf82d9 + BESPOKE-2 @ 003a1bc, 35 flag_predicates BESPOKE rows.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-bespoke-fp/
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane (matches brief).

## Scope + method
1. Identity: git blob SHA-1 of flag_predicates.rs @ fc4b831 vs @ 003a1bc (expect 09785e58…); LF-normalized hash cross-proof; diff fc4b831 vs parent b88070e == +1264/−0, one file; parent file ordered subsequence of result.
2. Full-tree diff fc4b831 vs b88070e: file list only flag_predicates.rs.
3. 35 rows == analysis §3 set (16 B1 + 19 B2); both near-miss pairs distinct.
4. Fresh capstone spot-check of 3 rows: (a) L44 0x401f30 truncating float→int; (b) one byte/bit predicate (chosen: L18 0x4017f0 FlagByteAtA::bit_0 + L290 0x40ac70 cross-check); (c) L143/L193 0x4054a0/0x408b20 shared-owner reset pair.
5. §6 re-judgement notes + BESPOKE RA disclosures preserved (properties of identical code, stated per item); R12 precision: L44 re-home does NOT unblock R12 trio.
6. Naming grep on added lines; UNPROVEN-MARKER GATE over evidence set.

## Stage log
- [x] Stage 0: early status written; impl record + analysis (§3/§6) + RA-BESPOKE-1/2 read; exe MD5 verified.
- [x] Stage 1: PC git identity / tree-diff / subsequence proofs — ALL PASS (below).
- [x] Stage 2: row-set + near-miss pair check; naming grep; marker gate — ALL PASS.
- [x] Stage 3: capstone spot-checks (a)(b)(c) — ALL PASS.
- [x] Stage 4: verdict PASS.

## Evidence

### 1. Identity — PASS (three independent proofs)
- PC `git ls-tree` in w47: fc4b831's flag_predicates.rs blob = **09785e5859dfc944f077f276bb9885efc9b7a2f6**; parent b88070e's blob = 5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08 (matches impl record).
- PC `git ls-tree` in the separate w27 worktree: 003a1bc's flag_predicates.rs blob = **09785e5859dfc944f077f276bb9885efc9b7a2f6** — same blob, independently obtained.
- Local cross-proof: both `git show` payloads fetched to scratch (fp_fc4b831.rs / fp_w27_003a1bc.rs) are **byte-identical** (`cmp` clean, 74,412 bytes, 2,110 lines, sha256 d905638696686ea6…); locally recomputed git blob SHA-1 = 09785e58… for both, raw and LF-normalized identical.
- Diff fc4b831 vs parent b88070e (PC): **1 file, +1264/−0**. Parent file (846 lines) verified locally as an **ordered subsequence** of the result (2,110 lines) — pure insertion, SL-8 re-home precedent shape holds.

### 2. Tree scope — PASS
PC `git diff --name-only b88070e fc4b831` = exactly one path: crates/fo3_gamebryo_core/src/flag_predicates.rs. No other file differs from int6 @ b88070e.

### 3. Row set — PASS
Local diff parent→result = exactly 1,264 added lines. All 35 §3 identifiers + all methods present in the added lines (16 B1 owners/fns + 19 B2 owners/fns, incl. free fns value_or_shared_fallback, item_at_index, floor_to_float + private truncating_float_to_int); none missing. In-file #[test] count 21 → 54 = **+33**, exactly the impl record's delta behind the suite figure 213 → 246 (suite run itself is the batch lane's, not re-run here per brief).
Near-miss pairs DISTINCT, both carried verbatim: (i) SwappableTriple = `words: [u32; 3]` only (+0x34/+0x38/+0x3C, no flag byte) vs TimedRecordFields = first/second/third i32 + flag u8 (+0x40 held) — different structs; (ii) SwappableHeaderWords = `words: [u32; 4]` (+0xB8/+0xC0/+0xC4/+0xC8, +0xBC skipped) vs InitialRecordFields = dword_at_b8 + byte_at_bc + dword_at_c0 + float_at_c4 + dword_at_c8 — different structs, +0xBC modelled differently per each row's own binary trace. No merge, no dedupe.

### 4. Canon spot-checks (own capstone, exe MD5 verified) — PASS
- **(a) L44 0x401f30**: bytes: `fld [esp+4]; call 0xC00690; mov [esp+4],eax; fild; fstp f32; diff = value − rounded (fsubp/fxch); fcomp qword [0xDB38B0]` (=0.0, read from exe); `fnstsw/test ah,1; je skip; fsub qword [0xDB38A8]` (=1.0, read from exe). Helper 0xC00690 disassembled fresh: fast path `cvttsd2si` (indefinite 0x80000000 = i32::MIN on NaN/out-of-range), slow path `fistp qword` + sign correction = truncation. Port (identical file, lines 1411–1430): `truncating_float_to_int` maps NaN / ≥2^31 / <−2^31 → i32::MIN explicitly and uses `as` only in-range (truncating) — NOT a bare saturating `as`; `floor_to_float` subtracts 1.0 iff `!(diff >= 0.0)`, reproducing the fcomp-C0 branch incl. unordered/NaN; test pins NaN → −2147483648.0. Trace matches canon.
- **(b) L18 0x4017f0 + L290 0x40ac70**: bytes: `mov al,[ecx+0xA]; and al,1; ret` and `mov al,[ecx+0xD]; shr al,7; ret`. Port: FlagByteAtA::bit_0 = `byte & 1`; FlagByteAtD::bit_7 = `byte >> 7`. Exact.
- **(c) L143/L193 pair 0x4054a0 / 0x408b20**: bytes: 0x4054a0 stores +0x3C=−1, +0x38=−1, byte +0x40=0, +0x34=2; 0x408b20 stores +0x34=0, +0x38=−1, +0x3C=0, byte +0x40=0 — same four slots, one shared layout. Port: single owner TimedRecordFields, reset_with_leading_two = (2,−1,−1,0), reset_with_single_pending = (0,−1,0,0); test pins both tuples. Exact.

### 5. §6 re-judgements + RA disclosures — PRESERVED IDENTICALLY
The copy is byte-identical to the w27 file (§1), so every disclosure that is a property of the code carries unchanged, per item: §6.6 layout-only flag owners (all 35 rows — minimal structs at binary-verified offsets, no class identity claimed; TextHolder/fo3_esm name twin is a different crate with no import, ruled out in the analysis census and unchanged by the copy); §6.7 BESPOKE-2 binary-over-trace rulings (tail-stub 0xC24B70 for L6/L154; entry-dword-2 bit 1 for L43; inline bswaps for L199; _ftol truncation for L44 — the last re-derived from bytes in §4(a) of this audit). §6.1–6.5 concern the extra_data slice, not these 35 rows; the 35 flag rows have no dependence on the 0x40a4c0 lookup seam at all (flag_predicates is self-contained), so nothing about the seam changes for them. **R12 precision (§5 of the analysis) CONFIRMED as stated: this re-home does NOT unblock the R12 trio — 0x4036d0 and 0x402710 remain unimplemented (neither is among the 35 rows nor present in the copied file), and 0x402710's inlined floor sequence is an element of its own body, not discharged by floor_to_float existing.**

### 6. Naming grep — PASS
Added lines (1,264): no FUN_/DAT_/Cls_/GlobalObjectO2; no hex literal of ≥5 digits anywhere (no canon addresses in code/comments).

### 7. UNPROVEN-MARKER GATE — PASS
Grep of the full evidence set (impl status, analysis, RA-B1, RA-B2, added lines) for unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named: zero hits in the added lines and the impl status; all hits are disclosure sentences in the analysis/RA records, each explicitly judged NON-BLOCKING with reasons there (extra_data lookup seam, L304/L393/0x40cc00 seam forms — extra-slice items; for the flag rows: unchecked Vec indexing for L124/L36/L43/L671 = canon-UB exclusion, L257 TLS = addressing only). No unjudged marker remains for any of the 35 rows.

## VERDICT: PASS
The 35 flag_predicates BESPOKE rows' evidence may be re-pointed to the int6 lineage @ fc4b831e9d18838f01e5c1a90488929834726b3f. The copy is byte-identical to the w27 originals, purely additive over int6 @ b88070e, confined to the one file, and all three fresh canon spot-checks (one per ruling class) reproduce their traces exactly. No code or ledger edits made by this lane; no PC builds run (batch lane owns the snapshot build). Flags: none — no tool result was flagged.
