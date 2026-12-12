# S2-LOADSAVE-T4-FIX — Status

Lane: S2-LOADSAVE-T4-FIX (STEP 2, 100% element-match port)
Worktree: A:\Project\openfo3-s2-w13, branch port/s2-w13
Base commit (must verify HEAD ==): d44fcfbb41560a1d6ac6d6c79a5691f3a7896b09
Scratch: ~/workspace/openfallout3/step2-scratch-loadsave-t4-fix/

## Scope
Implementation only — NO ledger edits, NO flips. Fix the ONE shared defect found by independent re-audit S2-RA-LOADSAVE-T4 in the LOADSAVE-T4 slice, in crates/fo3_nif/src/stream_load_save.rs.

## Defect (as RA states it)
Canon's trailing call to stream helper 0x82b620 (LoadObjectSizeTable) reads a u32 count, then calls 0x82b560 that many times, each reading another u32 link. The T4 code models each affected tail as a single in-body read_u32 discard, so stream consumption diverges whenever count > 0.
Family convention (RA-verified Tier-1/2 rows 00ac00d0 / 00945080): a StreamCall callback in the spec.

Affected rows:
- 008332a0 NiDynamicEffect Load (ledger-G067 line 105) — the >=0x0a00010e tail element.
- 00850400 NiSkinInstance Load (ledger-G069 line 276) — the final element.
- 0083b830 NiCamera Load (ledger-G067 line 232) — all three tails (unconditional, >=0x04010004, and [0x0a000107,0x0a00010f) window).

Their test fixtures' position assertions (5 / 4 / 59 per RA) encode the defective model and must be reworked: new expected positions derived from corrected consumption (count + count*link reads), computed from canon helper semantics, never from fixed code output. Add count>0 case if a fixture lacks one.

## Progress — ALL DONE
- [x] Read RA status FAIL section
- [x] Verify HEAD/clean on PC worktree (HEAD == d44fcfb, clean, branch port/s2-w13)
- [x] Disassemble 0x82b620 + 0x82b560 from real exe (VM copy, MD5 cca1519163124089e768cfe336c416a5 verified)
- [x] Find StreamCall shape in rows 00ac00d0/00945080 specs (caller-supplied StreamCall callback, zero in-body bytes)
- [x] Convert 3 rows, rework 3 fixtures
- [x] Scoped cargo test -p fo3_nif on PC (private target A:\tmp\cargo-w13-t4fix, jobs=3): **106 passed, 0 failed**
- [x] Diff confined check vs parent blob (only the 3 spec entries, 3 functions+docs, their fixtures; +158/−37, 1 file)
- [x] Commit (local only, NO push)

## COMMIT (recorded immediately after committing, Improvement #19)
**3707fef975246753a82a29d19b9d3416ab8b61f3** on port/s2-w13, stacked on d44fcfb.
Committed blob 87ed87091799537044652c4b5503f7f060dd5536 == local fixed file hash. Tree clean after commit. No cargo/rustc was running against w13 at commit time (checked immediately before).

## Helper semantics verified from the exe (own disassembly, scratch helpers.txt)
0x82b620 (NiStream LoadObjectSizeTable, this=stream in ecx):
- Reads ONE u32 via the stream's read fn (stream at +0x24c, fn at +8, 4 bytes).
- Appends that count value to the stream's array at +0x264 (grow via 0x8cde60 when size==capacity).
- Loop: counter=0; while counter < count (unsigned, `test eax,eax; jbe done` / `jb` loop — exactly count iterations, NO terminator condition) calls 0x82b560.
- Returns nothing used by callers (void in effect).
0x82b560: reads ONE u32 the same way and appends it to the stream's array at +0x254. Nothing else.
Call sites: the helper's result is NOT stored into the loaded object at any of the three sites and not returned — all effects are stream-internal (+0x264 size table, +0x254 link array). So a caller-supplied StreamCall callback is element-complete, not just consumption-complete; no object field was added.

## Per-row conversion (crates/fo3_nif/src/stream_load_save.rs only)
New callback parameter on all three bodies: `load_object_size_table: &mut dyn FnMut(&mut BinaryStream)`.
- 008332a0 NiDynamicEffect: spec ConditionalField("discarded_value") -> StreamCall; body: gated (>=0x0a00010e) read_u32 discard -> load_object_size_table(stream) under the same gate.
- 00850400 NiSkinInstance: spec Field("discarded_value") -> StreamCall; body: final read_u32 discard -> load_object_size_table(stream) after the three 0x82b560 resets (unchanged).
- 0083b830 NiCamera: spec Field("first_discarded_value")/ConditionalField("second_discarded_value")/ConditionalField("third_discarded_value") -> StreamCall x3; body: three discards -> three load_object_size_table(stream) calls with the same gates (unconditional; >=0x04010004; nested [0x0a000107,0x0a00010f)) after the unchanged 0x82b560 reset.
No other spec entry, function or test touched (verified by diff vs parent blob f6a827b6/sls_t4 5844a367).

## Fixtures reworked (positions derived from canon semantics: each helper call consumes 4 + 4*count bytes; test stubs implement exactly that)
- DynamicEffect modern (0x0a010066): count=0 case pos 5 (1 enabled + 4); ADDED count=2 case pos 13 (1 + 4 + 8). Legacy fixtures: size-table stub panics if called (gate closed), positions unchanged 12 / 4.
- SkinInstance old (0x0a010064): count=0, resets 2, pos 4. Gate version (0x0a010065): count=2, resets 3, pos 12 (was 4).
- Camera modern (0x0a000107): counts 1/0/2 across the three tails, resets 1, table_calls 3, pos 71 (was 59; fields 47 + tails (4+4)+4+(4+8)=24).
- Camera legacy (0x0a000101): two tails run, counts 0/1, table_calls 2, pos 56 (was 52; fields 44 + tails 4+(4+4)=12).
Test-fn count unchanged; count>0 cases added inside existing fixture fns.

## Notes
- No ledger edits, no flips (per brief; scoped re-audit + batch follow).
- rustfmt --check on the file reports many pre-existing diffs in untouched regions (parent blob is not fmt-clean under this rustfmt); new code follows the file's local style. Not reformatted (would violate the confined-diff rule).
- Pre-existing warning in test build: unused dependency fo3_gamebryo_core (untouched by this change).
