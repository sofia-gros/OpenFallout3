# S2-RA-LOADSAVE-T4-FIX — Independent scoped re-audit (READ-ONLY) — COMPLETE

## Verdict: PASS 3 / FAIL 0
- PASS 008332a0 NiDynamicEffect Load (G067:105)
- PASS 0083b830 NiCamera Load (G067:232)
- PASS 00850400 NiSkinInstance Load (G069:276)

Subject: commit 3707fef975246753a82a29d19b9d3416ab8b61f3 on port/s2-w13, stacked on d44fcfb. Single file crates/fo3_nif/src/stream_load_save.rs, +158/−37 (git show --stat, verified via PC SSH). Committed blob 87ed8709… and parent blob f6a827b6…/5844a367… cross-checked: lane's local fixed copy hash-objects to 87ed87091799537044652c4b5503f7f060dd5536 == committed blob.

## 1. Helper semantics — re-derived from the bytes (own capstone disassembly, scratch dis_82b620.txt / dis_82b560.txt; exe MD5 cca1519163124089e768cfe336c416a5 verified)
- 0x82b620: stream = [this+0x24c], read fn at [stream+8], called with size 4 / count 1 → reads exactly one u32. Appends the count to the array at this+0x264 (grow via 0x8cde60 when size==capacity). Loop: counter=0; `test eax,eax; jbe done` then `add esi,1; cmp esi,eax; jb loop` — unsigned, exactly count iterations, NO terminator. Each iteration calls 0x82b560 with ecx=this.
- 0x82b560: identical 4-byte read; appends the value to the array at this+0x254. Nothing else.
- No caller stores the result: at all three sites the instruction after `call 0x82b620` is a compare/pop/ret (DynamicEffect 0x833374 pops; Camera 0x83ba64 cmp / 0x83ba92 pops; SkinInstance 0x850433 pops). Helper is void in effect; all effects stream-internal (+0x264/+0x254). Caller-supplied StreamCall callback is element-complete. Matches the fix lane's claims exactly.

## 2. Per-row sites & gates (own disassembly dis_8332a0/dis_83b830/dis_850400.txt vs fix diff)
- NiDynamicEffect: canon `cmp [stream+0xd8],0xa00010e; jb skip; call 0x82b620` as the final element. Fix: spec ConditionalField("discarded_value")→StreamCall; body calls load_object_size_table(stream) under the same `>= 0x0a00_010e` gate, same position. Zero in-body bytes. ✓
- NiCamera: canon sequence after fields — 0x82b560 reset (unconditional), 0x82b620 unconditional (0x83ba5f), `cmp 0x4010004; jb` → second 0x82b620 (0x83ba72), then `cmp 0xa000107 jb / cmp 0xa00010f jae` → third 0x82b620 (0x83ba8d) in window [0x0a000107,0x0a00010f). Fix: three spec discards→StreamCall×3; body three callback calls with identical gates/positions (third nested inside second's gate — equivalent, window ⊂ ≥0x04010004, as predecessor noted). Reset call unchanged. ✓
- NiSkinInstance: canon = base call 0x825ad0, 0x82b560, gated (≥0x0a010065) 0x82b560, 0x82b560, final 0x82b620. Fix changes ONLY the final element (spec Field→StreamCall; body final read_u32→callback after the three resets, resets byte-identical in the diff). ✓
- Spec note (NON-BLOCKING): StreamOp has no conditional-StreamCall variant; StreamCall is the family's epilogue op (same as RA-verified 00ac00d0/00945080 rows) and gating lives in the bodies, which are exact. Not a defect.

## 3. Fixtures — arithmetic verified against canon consumption (each helper call = 4 + 4·count)
- DynamicEffect modern (0x0a010066): count 0 → 1 enabled + 4 = 5 ✓; ADDED count 2 → 1 + 4 + 8 = 13 ✓. Legacy fixtures: size-table stub panics if called (gate closed), positions 12 / 4 unchanged ✓.
- SkinInstance old (0x0a010064): count 0, resets 2, pos 4 ✓. Gate version (0x0a010065): count 2, resets 3, pos 4+8 = 12 ✓.
- Camera modern (0x0a000107): fields 2+24+1+20 = 47; counts 1/0/2 → (4+4)+4+(4+8) = 24; total 71 ✓ (fixture byte layout matches: count,link / count / count,link,link). table_calls 3 asserted.
- Camera legacy (0x0a000101): fields 44 (no flags/ortho reads); two tails run (≥0x04010004, below window), counts 0/1 → 4+(4+4) = 12; total 56 ✓. table_calls 2 asserted.
- count>0 cases exist for all three rows ✓. Every test stub implements the real helper semantics (read u32 count, then loop count u32 link reads) — no fixed byte counts ✓.

## 4. Diff confinement
git show hunks touch only: the 3 spec entries (lines ~722, ~753, ~794), the 3 bodies + their doc comments (~2769–3037), and their fixtures (~5314–5660). No other spec entry, function, or test altered. +158/−37 as claimed. ✓ (Lane's local parent copy is the pre-T4 blob, so the authoritative check is the git diff itself, used here.)

## 5. Naming grep
Added lines of the diff: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon VAs. ✓

## Tests
Not re-run (VM-side read-only audit; fix lane reports scoped cargo test -p fo3_nif on PC: 106 passed, 0 failed — taken as reported, fixtures independently re-derived above).

Scratch: ~/workspace/openfallout3/step2-scratch-ra-loadsave-t4-fix/ (disas.py, dis_*.txt, fix.diff, local.diff)
