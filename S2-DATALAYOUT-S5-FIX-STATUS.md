# S2-DATALAYOUT-S5-FIX — STATUS

Lane: S2-DATALAYOUT-S5-FIX (VM only, PC untouched — owner gaming, PC banned).
Target: RA-DATALAYOUT-S5 audit findings on DL-S5 draft commit 6891df6.
Result commit: **3a5a5e2** on branch `datalayout-s5-draft` (on top of 6891df6, local only, no push). Worktree clean.
Scratch: ~/workspace/openfallout3/step2-scratch-datalayout-s5-fix/ (before/after extractor outputs, sem_diff.py, private cargo target dir).

## Fix 1 — the 6 wrongly-held structs: LANDED, each hand-verified against its canon file before landing

Extractor grammar (`BLOCK_RE`) extended from `: public <name>`-only to plain / access-specifier inheritance (`: Base`, `: public Base`, also private/protected/virtual specifiers). Regenerated through the pipeline (extractor → extract_out.txt → gen_port.py → havok_file_data.rs); all values come from extractor output. Re-runs of both scripts are byte-identical (md5-verified).

| struct | row | canon evidence (verified by hand) | landed |
|---|---|---|---|
| hkpSimpleContactConstraintAtom | G279:5 | hkpconstraintdata.cpp:63-67, body in the row's OWN file; base hkpConstraintAtom {u16 type} = 2 already in manifest; u16 @2, u16 @4 | size **6** |
| hkpAngConstraintAtom | G279:5 | same file:68-71; u8 @2, u8 @3 | size **4** |
| hkpAngFrictionConstraintAtom | G279:5 | same file:72-75; u8 @2, @3, @4, align 2 | size **6** |
| Node858 | G286:3 | hkpconstraintdatacloningutil.cpp:188-195; base Object858 = 16 in manifest; int @16, int @20, ptr @24, float @28; canon allocation for this type is 0x20 = 32 ✓ | size **32** |
| Breakable858 | G286:3 | same file:196-238; int @16, int @20, ptr @24, int @28, float @32, u8 @36, u8 @37 → end 38, align 4; canon allocation 0x28 = 40 ✓ | size **40** |
| S88b50_Collidable | G285:8 | hkpconstraintsolversetup.cpp:1358-1382; base S88b50_CdBody in-file {ptr,u32,ptr,ptr} = 16 (also landed); 22 fields, all primitive except last field S88b50_PtrArray in-file {ptr,int,int} = 12 @80 | size **92** |

**Deviation from the brief/audit, flagged explicitly:** the brief (following the audit) stated Breakable858 size 44. That does not survive verification: the canon body computes to 40 (base 16 + 7 fields ending at byte 38, alignment 4), and the canon code's own allocation call for a Breakable858 clone is 0x28 = 40 (Node858's is 0x20 = 32, matching). I landed **40** and recorded the discrepancy in the correction section of the draft STATUS. The audit's other five sizes (6/4/6/32, Collidable) all verified as stated.

The draft's claim that the three G279:5 atoms "live in other rows' files" was factually wrong (bodies are at hkpconstraintdata.cpp:63-75) and is corrected in the appended correction section.

## Grammar scope decision (deliberate, documented in the correction section)
Scoped bases (`: ns::Base`, `: public ns::Base`), template bases and multiple bases remain **unparsed** (blocks skipped, trace names stay held). Reason, established experimentally during this fix: a first implementation that resolved scoped bases by last component produced demonstrably wrong sizes — G273:5's hkpConstraintInstance resolved its base `hkDD05::hkRefObj` to a same-named block from another file (48 instead of the correct in-namespace layout), hkpAction came out 12 (scoped-type fields `m_name`, `m_data` are dropped by the field grammar), and G274:7's hkpPoweredChainData came out 24 with its hkArray field silently dropped. Namespace-keyed identity cannot be resolved by plain name in this extractor, so those holds (G273:5 cluster, G274:7) stand with this corrected, specific reason — exactly the audit's "genuine-in-outcome" verdict, now with the mechanism named.

Hardening added with the grammar fix: an array field whose length is an unevaluated expression (`char acPad[0xe0 - 0x11]`) is now recorded as an unknown-size field (arr=0, offset −1, size 0 in extractor output) instead of being silently dropped. Without this, Type2/6/7Object858 would have landed with fabricated sizes 20/20/28. The fallback is restricted to genuine expressions — simple hex/decimal literals keep the prior (audited) behavior, so no previously landed element moved.

## Consequential landings / reclassifications (same grammar fix; every one hand-verified)
- **G263:11 hkpStorageSampledHeightFieldShape size 112** — base block in-file (stand-in-named, size 96: vptr + 23 unsigned fields whose computed offsets 4..92 match the offsets encoded in their canon field names exactly); derived fields FloatArray {float*,int,int} = 12 @96 and HeightBool {char} = 1 @108, both in-file bodies. Fully determinable, landed.
- **G279:13 ConstraintReference** — landed as size **−1** (size still genuinely undeterminable: Matrix4f fields, per audit), with base ConstraintReferencedBase size **8** (virtuals → vptr @0, unk04 @4; canon hkpconstraintinstance.cpp:730-742) and its first six field offsets 8/12/16/20/24/28 recorded (match the trace's name-encoded offsets).
- **G286:3 Type2/6/7Object858** — landed as size **−1** entries: method-only Payload858 field + expression-length pad array; no size claimed. (Audit called these borderline; they remain held in substance.)
- **G270:6 hkpBreakableConstraintData_e1e0** — size −1, field-less entry (method-only body, unsized base; no values claimed).

## Fix 2 — census correction
- Draft census was wrong as the audit said: 2,503 → **2,502** elements; globals 90 → **89** (the 90th was the `GLOBAL_FN_VA_COUNT 61152` header line in extract_out.txt; the file has 89 `GLOBAL ` lines). No element was missing. No committed artifact stated the wrong numbers (grep-verified across the worktree) — the fix is in the STATUS correction section.
- Post-fix census: 2,213 fields + 298 structs + 89 globals + 6 atom cases + 1 chain threshold = **2,607 elements**. Held: 60 field offsets −1 (was 49), 23 struct sizes −1 (was 18), 11 unmatched trace names (was 22).
- A semantic diff of old vs new extractor output (scratch sem_diff.py, keyed by file+struct name, ignoring renumbering) confirms **zero previously landed elements changed value**; per-row deltas are confined to G263:11, G270:6, G279:5, G279:13, G285:8, G286:3.

## Fix 3 — correction section
Appended to ~/workspace/openfallout3/S2-DATALAYOUT-S5-DRAFT-STATUS.md (original claims preserved verbatim above it): grammar root cause, the 6 structs landed, the Breakable858 44→40 note, grammar scope for scoped bases, consequential landings, census fix 2,503→2,502 / 90→89 and post-fix census 2,607.

## Fix 4 — tests
- `cargo test -p fo3_physics` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under the lane scratch): **exit 0; 47 passed, 0 failed** (44 lib + 1 cell_unload + 2 world_object_debug_strings) — same totals as the draft.
- The manifest test `manifest_matches_extractor_output` re-reads the regenerated extract_out.txt via include_str! and element-diffs every struct/field/global — it passes, and the regenerated output verifiably contains the 6 newly landed structs (atoms in FILE 25 section with sizes 6/4/6 and base hkpConstraintAtom; sizes 32/40 in FILE 34; size 92 with base size 16 in FILE 32).
- Warnings in touched files (havok_file_data.rs, lib.rs, extract_filedata.py): **0**. Pre-existing warnings in untouched files (fo3_physics mopp/*, fo3_esm, fo3_gamebryo_core) left as-is.
- Reproducibility: extractor re-run → extract_out.txt md5 unchanged (834cca1952fc2bffddd20c8eff015710); generator re-run → havok_file_data.rs md5 unchanged (c5e2fa04220f86bcaabf6e8a6e2d18c1).

## Files changed (commit 3a5a5e2)
- tools-datalayout-s5/extract_filedata.py (grammar + unknown-length-array recording)
- tools-datalayout-s5/extract_out.txt (regenerated)
- crates/fo3_physics/src/havok_file_data.rs (regenerated, 4,094 lines)
