# S2-RA-REHOME-BESPOKE-3-FP — STATUS (independent element re-audit)

Lane: S2-RA-REHOME-BESPOKE-3-FP (VM-side independent re-audit of the REHOME-BESPOKE-3-FP copy)
Commit under audit: d7317c5f300bd54b7c0dfc743b925858635c5408 on port/s2-w49, parent int6 @ 2a273f9ae072ba94471b7d3d4e79415b330a966d (INT-24 head)
File: crates/fo3_gamebryo_core/src/flag_predicates.rs, claimed +690/−0, 19 rows, +16 tests (259 → 275)
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-bespoke3-fp/ (fp_d7317c5.norm, fp_parent.norm, fp_w27.norm, diff_parent_commit.txt, diff_w27_commit.txt, added_lines.txt, disasm.py, disasm.txt, tails.txt)
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane.
Contract: S2-REHOME-BESPOKE-3-ANALYSIS-STATUS.md §6 (FP items: §6.5 sweep carry, §6.6 binary-over-trace rulings, §6.7 layout-only owners).

## VERDICT: PASS — 19 / 19 rows. The FP slice may be re-pointed to d7317c5.

## Identity proof (my own PC git show fetches, CRLF-normalized)
- sha256: commit file `b2f2f85b…` (matches the impl lane's on-PC hash), parent file `d9056386…`, w27 @ da5c94a file `2de19db1…` (matches the analysis lane's fetched-file hash).
- PC `git diff --stat 2a273f9 d7317c5`: exactly 1 file, +690/−0. My local normalized diff parent→commit: **690 added lines, 0 removed, 0 modified** — the diff is confined to the 19 rows' code + tests; no existing body/struct/test touched.
- Commit file vs w27 @ da5c94a file: differ ONLY by 3 blank lines (extra blank lines at commit lines 1967 — before `#[cfg(test)]` — and 2646 — between two tests — and one trailing blank line at w27 EOF). **Every carried body and test is byte-identical to the w27 original, modulo placement.** The 17 verbatim carries, both additive method bodies, and all 16 tests are therefore exactly the elements RA-B3 (S2-RA-GEN-S001-BESPOKE-3) proved against the binary.
- All 19 rows' identifiers present in the added lines; `TripleFieldSet::differs_from` sits in a SECOND, separate impl block (commit line 1707; parent has only the one at 1293) — additive only, as specified.

## The two additive methods — verified against the binary myself
- **L22 0x401830 `DwordFlagSet::flag_bit_9`**: my disassembly: `mov eax,[ecx+8]; shr eax,9; and al,1; ret` — bit 9 of the dword at +8. Carried body `((self.flags >> 9) & 1) as u8` inserted into the existing int6 `DwordFlagSet` impl (between bit_6 and bit_17). PASS.
- **L209 0x408fc0 `TripleFieldSet::differs_from`**: my disassembly: head — other null → `mov al,1; ret 4`; tail @0x408fcd — `cmp [ecx],[eax]` (+0), `cmp [ecx+4],[eax+4]`, mismatch → 1; then `fld [ecx+8]; fld [eax+8]; fucompp; fnstsw ax; test ah,0x44; jp → differs (al=1)`, else `xor al,al`. I.e. differs unless exactly equal; unordered (NaN) differs; +0.0/−0.0 equal. Carried body: None→true, first!=, second!=, `!(self.third == other.third)` — observably identical (NaN: `==` false → differs; ±0.0: `==` true → not differs). **Owner shape**: int6 parent `TripleFieldSet` (from BESPOKE-2 L210 via INT-24) = { first: u32 @+0, second: u32 @+4, third: f32 @+8 } — text-identical to the w27 struct the original body operated on. PASS.

## Spot-checks from my own disassembly (3 carried rows + sweep body)
- **L611 0x4138c0 (sete boolean)**: `lea eax,[ecx+0xC]` walk, `edx` counts nodes with dword != 0, then `xor eax,eax; test edx,edx; sete al; ret` — returns (nonzero-count == 0). Carried `has_no_nonzero_values` = `values.iter().filter(|&&v| v != 0).count() == 0`. PASS.
- **L213 0x4090f0 (f64 clamp constants)**: `fld [esp+4]; fcom qword [0xDB38A8]; … jne → keep; fstp/fld1` then `fcom qword [0xDB38B0]; test ah,5; jp → keep (NaN)`; final store `[ecx+8]`. Data bytes read by me: 0xDB38A8 = `000000000000f03f` = **1.0**, 0xDB38B0 = **0.0**. Carried `store_clamped`: `> 1.0 → 1.0`, `< 0.0 → 0.0`, NaN kept by both compares, stored at +8. PASS.
- **L680 0x41cda0 (thresholds)**: head `cmp eax,[0xF47D18]; jg → tail`; tail @0x41cdaf `cmp eax,[0xF47D24]; jg …; mov eax,1`. Threshold dwords read by me at 0xF47D18/24/30/3C/48 (stride 12): **0, 25, 50, 75, 100**. Carried `threshold_bucket` chain (≤0→0, ≤25→1, ≤50→2, ≤75→3, >100→5, else 4) matches. PASS.
- **L240 0x409af0 sweep carry (§6.5)**: carried body is `let exact = angle as f64; (exact.sin() as f32, exact.cos() as f32)` — f64 sin/cos of the exact f32 input, single rounding to f32 — byte-identical approach to the w27 body RA-B3's 598,268-input sweep proved (0 sine / 0 cosine mismatches). The sweep evidence carries. PASS.

## Naming gate
Grep of all 690 added lines: **zero** decompiler identifiers (no FUN_/DAT_/Cls_/GlobalObject), **zero** canon addresses. Hex literals present are only field offsets in doc comments (+0x1C…+0xA0, the module's standing int6 convention) and test data values (0xBEEF, 0xFFFF_FDFF). PASS.

## Test audit
- File-level `#[test]` count: parent 54 → commit 70 = **+16 exactly**, names identical to the impl record's list and to the w27 tests (whole-file identity above). Crate-level 259 → 275 is the impl lane's PC run; my +16 file delta is consistent with it.
- Carried tests are the w27 tests **unweakened** (byte-identical). Spot-read branch pinning: `triple_field_set_difference_treats_nan_as_different` pins None→true, equal→false, first/second mismatch, NaN→differs, +0.0/−0.0→equal; `timed_value_fields_copy_only_runs_with_a_source` pins None no-op + Some copy; `byte_or_shared_fallback_…` pins None write-0-on-call + owner preference with shared untouched; `index_of_value_in_chain_…` pins None→0, index-0 ambiguity, found-at-2, not-found→0, empty→0. Remaining tests rest on byte-identity + RA-B3's discrimination judgement. PASS.

## Per-row verdicts (19)
| line | VA | row | verdict |
|---|---|---|---|
| 22 | 0x401830 | DwordFlagSet::flag_bit_9 (additive) | **PASS** (own disasm) |
| 244 | 0x409c90 | RotationFieldSet::copy_rotation_and_mark_dirty | **PASS** (verbatim identity + RA-B3) |
| 789 | 0x41e8a0 | TimedValueFields::copy_from_if_present | **PASS** (verbatim + test branches read) |
| 100 | 0x403810 | index_of_value_in_chain | **PASS** (verbatim + test branches read) |
| 611 | 0x4138c0 | EmbeddedNodeChain::has_no_nonzero_values | **PASS** (own disasm, sete) |
| 32 | 0x401b00 | ZeroedRecordFields::new_zeroed | **PASS** (verbatim identity + RA-B3) |
| 69 | 0x402a10 | TextRecordAt3C::text_copy | **PASS** (verbatim; §6.6 String-clone modelling carries) |
| 240 | 0x409af0 | sine_and_cosine | **PASS** (body identity; §6.5 sweep carries) |
| 213 | 0x4090f0 | ClampedValueAt8::store_clamped | **PASS** (own disasm + data bytes 1.0/0.0) |
| 255 | 0x40a060 | LinkedDwordHolder::differs_from | **PASS** (verbatim identity + RA-B3) |
| 680 | 0x41cda0 | threshold_bucket | **PASS** (own disasm + thresholds 0/25/50/75/100) |
| 209 | 0x408fc0 | TripleFieldSet::differs_from (additive) | **PASS** (own disasm, fucompp; owner shape identical) |
| 134 | 0x405070 | byte_or_shared_fallback | **PASS** (verbatim + test branches read) |
| 832 | 0x41f9a0 | KeyedEntryChain::has_key_with_flag_above_minus_one | **PASS** (verbatim identity + RA-B3) |
| 833 | 0x41f9e0 | KeyedEntryChain::has_key_with_flag_minus_one | **PASS** (verbatim identity + RA-B3) |
| 145 | 0x405510 | CastTargetFieldsA::copy_from_cast_source | **PASS** (verbatim identity + RA-B3) |
| 144 | 0x4054c0 | CastTargetFieldsA::differs_from_cast_source | **PASS** (verbatim identity + RA-B3) |
| 159 | 0x405ca0 | CastTargetFieldsB::copy_from_cast_source | **PASS** (verbatim identity + RA-B3) |
| 158 | 0x405c50 | CastTargetFieldsB::differs_from_cast_source | **PASS** (verbatim identity + RA-B3) |

## Gate-marker summary for the re-point batch lane
- **FP slice: 19/19 PASS on d7317c5** (port/s2-w49, parent int6 2a273f9). These 19 ledger-S001 lines (22, 32, 69, 100, 134, 144, 145, 158, 159, 209, 213, 240, 244, 255, 611, 680, 789, 832, 833) may move their evidence basis from w27 @ da5c94a to d7317c5.
- Diff confined: flag_predicates.rs only, +690/−0, no existing body/arm/struct/test modified (verified by my own normalized diff).
- Test tripwire for this slice on the post-INT-24 tree: fo3_gamebryo_core **275 passed / 0 failed** (259 + 16). The full-batch tripwire of **278/0** additionally requires the XD slice (+3) — not audited here.
- No STAY/FAIL rows in this slice. L345's cd75122 FIX-basis pin and the L578/L580/L570 STAYs belong to the XD slice / analysis §4 and are untouched by this audit.
- Evidence chain for these rows: S2-REHOME-BESPOKE-3-ANALYSIS-STATUS.md + S2-REHOME-BESPOKE-3-FP-STATUS.md (impl) + this status (independent re-audit) + S2-RA-GEN-S001-BESPOKE-3-STATUS.md (original binary proof, carried by byte-identity).

## Stage log
- [x] Stage 0: early status written; analysis (§6), impl status, original RA-B3 read in full.
- [x] Stage 1: identity proof — PC git show fetches at d7317c5 / 2a273f9 / da5c94a (w27 worktree), CRLF-normalized hashes, +690/−0 confined, whole-file identity vs w27 modulo 3 blank lines.
- [x] Stage 2: L22 + L209 disassembled by me; TripleFieldSet owner shape identical int6 vs w27; differs_from in a separate additive impl block.
- [x] Stage 3: spot disassembly L611/L213/L680 (+ data-section constants/thresholds read by me); sine_and_cosine body identity confirmed for the §6.5 sweep carry.
- [x] Stage 4: naming grep clean; +16 tests verified byte-identical to w27, branch-pinning spot-read.
- [x] Stage 5: per-row verdicts + gate-marker summary (above).

## Flags
None. No tool result was flagged. PC access read-only throughout (git show / diff --stat / log via ssh-pc.sh, windowless); no code or ledger edits; no pushes.
