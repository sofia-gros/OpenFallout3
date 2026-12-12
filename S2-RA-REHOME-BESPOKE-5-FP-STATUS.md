# S2-RA-REHOME-BESPOKE-5-FP — STATUS (independent element re-audit)

Lane: S2-RA-REHOME-BESPOKE-5-FP (VM-side independent element re-audit, read-only)
Target: commit 9229aabdf0cedb6bbc75ec849c55062c2711b46c on port/s2-w55 (worktree A:\Project\openfo3-s2-w55), base int6 @ 0865b66c5718b03d8a08e8b45982f57b573be767 (post-INT-26)
File in scope: crates/fo3_gamebryo_core/src/flag_predicates.rs only
Flip basis: w27 lineage @ f63768e (BATCH-GEN-S001-BESPOKE-5 + FIX), RA records S2-RA-GEN-S001-BESPOKE-5-STATUS.md / S2-RA-GEN-S001-BESPOKE-5-FIX-STATUS.md
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, expected MD5 cca1519163124089e768cfe336c416a5 — to verify

## Rows enumerated BEFORE auditing (7, from impl lane status S2-REHOME-BESPOKE-5-FP-STATUS.md + analysis S2-REHOME-BESPOKE-5-ANALYSIS-STATUS.md §3)
| ledger-S001 line | VA | int6 target |
|---|---|---|
| L149 | 0x00405750 | FlagByteAt28::apply_flag_value (new owner; read-only ByteFlagsAt28 near-miss kept distinct) |
| L59 | 0x00402350 | EffectItemFields::apply_kind (new owners EffectItemFields/EffectHolder, exact w27 form) |
| L64 | 0x004027c0 | EffectItemFields::copy_from_source (same owner; final scale=-1.0 unconditional/last, pin §6.5) |
| L190 | 0x00407b10 | GlobalValueCells::value_for_index (new owner) |
| L110 | 0x00404080 | SerialDataBlock::swap_all_bytes (new owner; UNGATED, pin §6.4) |
| L843 | 0x0041ff20 | FormListFields::differs_from (new owner; absent-other -> true, UB-class §6.7) |
| L132 | 0x00404eb0 | TextRecordAt3C::replace_text_if_different (additive method on landed owner) |

Watch items (brief): key extra-type arms by TYPE BYTE not name (int6 names for 37/48 swapped vs canon RTTI); gated vs ungated remove is per-callee (0x40a3f0 ungated remove-by-type; 0x40ecb0 gated remove-by-entry, found path only) — check if any row touches these.

## RESULT: 7 PASS / 0 FAIL — all 7 rows may be re-pointed by INT-27

## Stage log
- [x] Stage 0: status file written; 7 rows enumerated above before auditing; impl status + analysis + RA-B5 + RA-B5-FIX records read.
- [x] Stage 1: commit/base/tree + exe verified; slice file fetched; diff scope audited.
- [x] Stage 2: per-row element compare vs (a) ledger canon trace, (b) w27 flipped impl, (c) binary (own capstone disassembly of all 7 VAs' bodies / key tails).
- [x] Stage 3: naming grep CLEAN; test expectation derived; verdicts below.

## Identity / scope evidence
- PC git: HEAD of A:\Project\openfo3-s2-w55 = 9229aab, parent = 0865b66 (INT-26 merge), tree clean (empty porcelain). `git diff --stat base..9229aab` = flag_predicates.rs only, 546 insertions / 0 deletions; local unified diff has ZERO deletion lines — 3 pure insertions, no existing body/arm/struct/test modified; only existing-owner change = additive method in TextRecordAt3C's impl.
- Slice file blob: fetched via `git show`, local git-blob SHA-1 = **e59da1f4763209b1a22aeef619da0d4bb0a7daa5**, exactly the `git ls-tree` blob for 9229aab (base blob a43e7ecb75e856e1a21952accab971e131c956ce).
- Exe MD5 **cca1519163124089e768cfe336c416a5 — VERIFIED**.
- Verbatim-carry proof (my own comparison vs w27 @ f63768e fetched file in step2-scratch-ra-bespoke5/): all 7 method bodies, all 6 new structs (FlagByteAt28, EffectHolder, EffectItemFields, GlobalValueCells, SerialDataBlock, FormListFields), the TextRecordAt3C struct, and all 7 carried tests are whitespace-normalised IDENTICAL to the w27 flipped implementations. EffectChain / L88 test NOT carried (correct — L88 out of scope). ByteFlagsAt28 near-miss untouched; FlagByteAt28 is a distinct new owner.
- Brief watch items: this FP slice contains NO extra_data code, NO remove calls, and NO type-byte-keyed match arms — the int6 37/48 name swap and the 0x40a3f0-ungated / 0x40ecb0-gated remove distinction do not arise in any of the 7 rows (grep of the diff for remove/ExtraData: zero hits). FormListFields compares its type BYTE by value (u8), never by name.

## Per-row verdicts (element evidence)
- **L149 0x00405750 FlagByteAt28::apply_flag_value — PASS.** Own disasm: `cmp byte [esp+4],0; jne 0x40575e; or byte [ecx+0x28],1; ret 4` / merged tail past first ret `and byte [ecx+0x28],0xFE; ret 4`, int3 after. Model value==0 → `byte |= 1`, else `byte &= !1`, other bits preserved. Exact.
- **L59 0x00402350 EffectItemFields::apply_kind — PASS.** Own disasm: kind 1 → holder flags shr 5 (test vs kind low byte), kind 2 → shr 6, kind 0 → shr 4; other kinds / clear bit → return false, no stores. Shared pass tail 0x402399: fld [0xdb38b8] (bytes read myself = `00 00 80 BF` = −1.0f), store kind → +0xC, fstp −1.0 → +0x18, al=1. Model exact (bits 5/6/4, stores, no-store false paths).
- **L64 0x004027c0 EffectItemFields::copy_from_source — PASS.** Own disasm 0x4027c0–0x4028a7: holder replacement FIRST (0x4027c6–cb), then call 0x402350 with source presence; field +0x0 source suppressed by source-holder bit 8, self gate = new-holder bit 8 clear AND value ≥ 0, −1.0 (fld, non-popping fst) stored to +0x18 before the value; field +0x4 suppressed by bit 9 OR source presence == 0, self gate reads self presence [esi+0xC] AFTER apply_kind (0x40282f) AND bit 9 clear AND ≥ 0; field +0x8 bit 7 both sides, fstp on pass; field +0x10 = table entry (source holder +0x98, `shl 4 + 0xf462b8`, dword 0) bit 1 → source +0x10 else −1; text via call 0x4021b0 (disclosure (b), String-clone model, NON-BLOCKING per RA-B5); **final store at 0x40289c fld [0xdb38b8]; fstp [esi+0x18] runs unconditionally on every path, last** — pin §6.5 satisfied: model's final `self.scale = -1.0;` is unconditional and last. RecordTypeTable on int6 identical to w27 (analysis §1, census-verified).
- **L190 0x00407b10 GlobalValueCells::value_for_index — PASS.** Own disasm: `cmp eax,5; ja → 0` (unsigned, so u32::MAX → 0), jump-table handlers load the six consecutive dwords 0x106c818/81c/820/824/828/82c in index order. Model `[i32; 6]`, index ≤ 5 → cell else 0. Exact. Disclosure (g) (held array vs global cells) NON-BLOCKING, preserved.
- **L110 0x00404080 SerialDataBlock::swap_all_bytes — PASS (UNGATED pin §6.4 verified).** Own disasm of the whole body: NO branch or gating byte anywhere; bswap dwords in order +0x00,+0x04,+0x44,+0x08,+0x0C,+0x10, then WORD at +0x14 (16-bit load, dh/dl exchange, 16-bit store — neighbours +0x16/+0x17 untouched), then dwords +0x18…+0x40 — 17 dwords + 1 word, 72-byte block. Model offset set identical and contains no gate. One unobservable order difference, explicitly noted: the model performs the +0x14 word reverse AFTER all dword reverses, canon interleaves it between +0x10 and +0x18; the byte ranges are disjoint and no swap reads another's result, so the final state is identical for every input — not a divergence.
- **L843 0x0041ff20 FormListFields::differs_from — PASS.** Own disasm: callee 0x40a130 result 0 (type bytes equal) → return true at once; nonzero → count compare [esi+0x14] vs [ebp+0x14] (unequal → true), then subset walk with inner index reset per own item (0x41ff57), matched items NOT consumed, not-found → true, all found → false, own count 0 (jbe) → false. Model `contains` walk matches, incl. the duplicate case (own [5,5] vs other [5,6] → false, pinned by the carried test). Absent-other → true is the UB-class disposition (disclosure (d), owner's 2026-12-05 ruling): canon's callee returns "differs" for null other and the caller then dereferences it at 0x41ff3d — no defined canon result; model returns true. NON-BLOCKING, carried unchanged (§6.7).
- **L132 0x00404eb0 TextRecordAt3C::replace_text_if_different — PASS.** Additive method only; struct/ctor/text_copy on int6 byte-identical to w27 (verified by my struct comparison). Own disasm: temp copy via 0x402a10; new text null → differs iff stored text non-empty, then clear; non-null → C-string compare (call 0xc009eb), replace only when unequal via Set on the +0x3C sub-object. Model (None → differs iff stored non-empty, clear; Some → differs iff whole-string unequal, replace) matches on all canon-reachable states. Disclosure (c) (whole-String vs C-string compare; interior-NUL unreachable in canon) NON-BLOCKING, preserved (§6.8).

## Disclosures / modelled elements (all explicitly named, none blocking)
(b) L64 text = String-clone model of callee 0x4021b0 (未実装 seam); (c) L132 whole-String compare; (d) L843 absent-other → true (UB class); (e) EffectHolder held by value (canon dereferences holder unconditionally; absent holder = UB class); (f) RecordTypeTable Vec index (canon unchecked; out-of-range = UB in canon); (g) L190 six global cells held as [i32; 6]. All carried from RA-B5 in identical form; no new modelled element was introduced by the re-home.

## Naming grep
Committed diff grepped: no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and no canon VA addresses (0x0040…/0x0041… forms) in code, comments, or tests. CLEAN. (Field-offset hex like +0x28 in doc comments is layout notation, present throughout the landed module.)

## Test expectation for the batch lane
- This slice alone: baseline 288 passed / 0 failed (int6 post-INT-26, impl-verified) + 7 carried tests (one per row, all identical to the w27 tests RA-B5 quality-audited: both branches, absent/not-found, discriminating cases incl. L64's no-gate-passes → scale −1.0 and L843's non-consuming duplicate subset) = **295 passed / 0 failed** — matches the impl lane's PC post-edit log (295/0, A:\tmp\s2t-w55-post.log).
- Combined RHB5 tripwire (both slices on the integrated int6 tree): **296 passed / 0 failed** (288 + 7 FP + 1 XD), exactly as the analysis §7 states. Any other total = the re-point does not proceed.

## Gate-marker summary for the batch lane
- PASS (7): L149 0x00405750, L59 0x00402350, L64 0x004027c0, L190 0x00407b10, L110 0x00404080, L843 0x0041ff20, L132 0x00404eb0 — re-point permitted onto commit 9229aabdf0cedb6bbc75ec849c55062c2711b46c (blob e59da1f4763209b1a22aeef619da0d4bb0a7daa5).
- FAIL (0). No ledger edits by this lane. Scratch: ~/workspace/openfallout3/step2-scratch-ra-rhb5fp/ (fetched slice file, diff.txt, disasm.txt, disasm2.txt).
- Flags: none. No tool result was flagged during this audit.
