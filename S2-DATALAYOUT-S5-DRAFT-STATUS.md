# S2-DATALAYOUT-S5-DRAFT — STATUS (finisher-ready)

Lane: S2-DATALAYOUT-S5-DRAFT (VM only, PC untouched). DL-S5 HAVOK-FILEDATA slice: 45 rows.
Exe MD5 asserted: `cca1519163124089e768cfe336c416a5` ✓ (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).
Worktree: ~/workspace/openfallout3/step2-scratch-datalayout-s5-draft/work, branch `datalayout-s5-draft`, base da77641, **commit 6891df6** (local only, no push).
Canon tree: ~/workspace/openfallout3/f3_decomp @ f5bac1b (same as S2/S3).

## Scope reconciliation (45 rows)
- final_groups.json DL-HAVOK-FILEDATA = 45 rows (G259:6 … G290:29), all `src/havok/physics/dynamics/{constraint,entity,motion}/…` files.
- SPEC §5 DL-S5 count = 45 ✓ — exact agreement; no SPEC-named rows for this slice sit in other groups, no double-counting. (The DL-RESIDUAL field-set rows G295:7 / G297:14 are named by SPEC §1 under DL-LAYOUT-NAMED = DL-S4 scope; G062:208/S023:609/G299:12/G301:6/G348:360 were already claimed by S2/S3.)

## Deliverables (all in commit 6891df6)
- Extractor: `tools-datalayout-s5/extract_filedata.py` — MD5-asserts the exe, parses the PE section table itself, parses the struct/class blocks of each row's canon decomp file (SPEC §2.1 source (a)), computes field offsets/sizes under 32-bit MSVC layout rules (vptr first when polymorphic, base subobject at 0, natural alignment, global type-size fixpoint across all 45 files), selects per row the blocks the ledger trace names (identification only) + the file's titular class blocks + their bases recursively, emits extern-global VAs, and parses the G259 modifier-atom switch from the canon source. Re-running extractor + generator reproduces `extract_out.txt` and the port module **byte-identically** (verified with md5sum -c and cmp).
- Generator: `tools-datalayout-s5/gen_port.py` — every port literal parsed out of extract_out.txt (no hand-typed values). Decompiler-generated stand-in struct names are recorded with display name "" and decompiler-named field types are blanked to "" (S3 precedent; naming rule). No decompiler identifiers anywhere in the port code (grep-verified, 0 hits).
- Port module: `crates/fo3_physics/src/havok_file_data.rs` — `HAVOK_FILE_DATA` manifest (45 files → 283 structs → 2,123 fields + 90 extern globals), `MODIFIER_ATOM_TYPE_CASES` (6 cases), `ATOM_CHAIN_TYPE_THRESHOLD = 23`. Registered in `crates/fo3_physics/src/lib.rs`.
- Note (repo AGENTS.md 400-line guideline): the generated manifest is 3,929 lines as a single generated data table; S1/S3 set the precedent of not splitting generated tables in a draft slice.

## Scan bounding statement
- The only disassembly scan is the G259 switch cross-check: start VA 0x00d22090 (the canon function's annotated VA), bounded by the next VA (0x00d220a0) of the GLOBAL function set (61,152 VAs harvested from every @f3/@fnv annotation in the whole canon tree) — never by the target file's own VAs alone.
- Result: the bounded region is 16 bytes and contains **0** of the 6 case immediates — the annotated VA does not map onto this build (the bytes there are unrelated code; same failure class as S2's G061/G062 and S3's G111 holds). The switch values therefore rest on canon source (a), which SPEC §2.1 ranks first; the cross-check is recorded as inconclusive, not as a pass.

## Extracted canon highlights (from extractor output)
- G259 atom switch, parsed from the canon function body: 0x17 → flag 8; 0x18 → schema += 0x50, flag 1; 0x19 → flag 0x10; 0x1a → schema += 0x50, flag 4; 0x1b → recurse (flag 0, schema 0); 0x1c → schema += 0xd0, flag 2; chain walker threshold `type >= 23` parsed from the canon walker body. All match the ledger trace exactly (trace used as check, not source).
- ConstraintNode computed size 24 ✓ (trace states 24 bytes); offsets 0,2,4,8,12,16,20.
- Velocity motor chain (G283:3): referenced-object 8 → constraint motor 12 → limited-force motor 16 → velocity motor 28, bases recorded per struct.

## Per-row outcome (45/45 accounted; all landed as manifest, holds are sub-elements)
Columns: structs / fields / fields with computed offset / extern globals / unmatched trace names.

| row | structs | fields | known-offset | globals | unmatched |
|---|---:|---:|---:|---:|---:|
| G259:6 | 11 | 66 | 66 | 4 | 0 |
| G260:4 | 4 | 19 | 19 | 1 | 0 |
| G261:7 | 8 | 102 | 102 | 0 | 1 |
| G262:8 | 8 | 64 | 64 | 2 | 0 |
| G263:11 | 10 | 35 | 28 | 5 | 1 |
| G263:17 | 18 | 50 | 49 | 2 | 0 |
| G264:7 | 5 | 23 | 23 | 0 | 0 |
| G265:7 | 6 | 34 | 34 | 4 | 0 |
| G266:6 | 13 | 272 | 269 | 5 | 0 |
| G266:8 | 5 | 101 | 95 | 1 | 0 |
| G267:7 | 1 | 1 | 1 | 0 | 0 |
| G268:6 | 1 | 1 | 1 | 0 | 0 |
| G269:5 | 5 | 77 | 68 | 2 | 0 |
| G270:6 | 10 | 57 | 57 | 3 | 0 |
| G271:5 | 11 | 31 | 30 | 0 | 0 |
| G272:6 | 4 | 12 | 10 | 0 | 1 |
| G273:5 | 4 | 16 | 16 | 1 | 3 |
| G273:9 | 2 | 23 | 23 | 1 | 0 |
| G274:7 | 11 | 57 | 57 | 1 | 1 |
| G274:9 | 9 | 95 | 95 | 2 | 0 |
| G275:7 | 4 | 15 | 12 | 3 | 0 |
| G276:4 | 6 | 34 | 34 | 1 | 0 |
| G277:5 | 7 | 31 | 27 | 2 | 2 |
| G277:20 | 9 | 69 | 64 | 5 | 0 |
| G278:11 | 4 | 40 | 40 | 10 | 0 |
| G279:5 | 2 | 7 | 7 | 0 | 3 |
| G279:13 | 7 | 74 | 67 | 4 | 1 |
| G280:9 | 6 | 27 | 27 | 2 | 0 |
| G281:3 | 2 | 17 | 17 | 4 | 0 |
| G282:3 | 5 | 6 | 6 | 1 | 0 |
| G283:3 | 4 | 9 | 9 | 1 | 0 |
| G284:6 | 3 | 31 | 31 | 0 | 0 |
| G285:8 | 10 | 83 | 83 | 1 | 2 |
| G285:10 | 5 | 58 | 58 | 0 | 0 |
| G286:3 | 2 | 9 | 9 | 1 | 5 |
| G287:17 | 13 | 147 | 146 | 7 | 0 |
| G287:30 | 6 | 30 | 30 | 4 | 0 |
| G288:3 | 2 | 2 | 2 | 0 | 0 |
| G288:8 | 12 | 37 | 37 | 2 | 0 |
| G289:12 | 6 | 22 | 22 | 0 | 1 |
| G290:4 | 7 | 103 | 103 | 3 | 0 |
| G290:8 | 4 | 36 | 36 | 0 | 0 |
| G290:13 | 2 | 4 | 4 | 1 | 0 |
| G290:25 | 1 | 16 | 16 | 1 | 0 |
| G290:29 | 8 | 80 | 80 | 2 | 1 |

(Per-row numbers above are generated from the committed `tools-datalayout-s5/extract_out.txt`; totals below are exact.)

## Held sub-elements (named, not counted as diffs)
- **49 fields with offset −1** (of 2,123): their canon type is a stand-in/local type whose size cannot be determined from the canon files (e.g. fields typed by per-function stand-in structs defined without bodies in the file). Field name/type/array-length are transcribed; offset and the sizes of **18 structs** that contain such fields are recorded as −1.
- **22 trace-named names with no block in the row's canon file** (recorded as per-row counts in the manifest; names kept only in the extractor output): hkVector4q (G261:7 file), hkpStorageSampledHeightFieldShape (G263:11), hkRotationD52F (G272:6), hkpConstraintChainInstance + hkpAction + DD05 (G273:5), hkpPoweredChainData (G274:7), m_vec + m_auiHeaderValues (G277:5 — trace field names, not structs), hkpSimpleContactConstraintAtom + hkpAngConstraintAtom + hkpAngFrictionConstraintAtom (G279:5 — these live in other rows' files), ConstraintReference (G279:13), S88b50_Collidable + union (G285:8), Type7Object858 + Type6Object858 + Type2Object858 + Node858 + Breakable858 (G286:3), C865 (G289:12), D1E5A (G290:29).
- **G267:7**: only the boolean stand-in block exists in the canon file; the rotational constraint data layout itself lives in the Havok header and is NOT reconstructed in this file (per the trace) — held-named as a sub-element; the row's manifest records what the file actually contains.
- **G259 .text cross-check**: inconclusive (see scan bounding) — values rest on canon source.
- Per SPEC §2.1 modernisation handling: Havok layouts superseded by the modern physics path are still recorded as manifests — recording is the deliverable for all 45 rows.

## Element census
- Elements: 2,123 fields + 283 struct sizes + 90 globals + 6 atom cases + 1 chain threshold = **2,503**.
- Before: 2,503 differing (all absent in the BASE port).
- After: **0 differing** among transcribed elements, proven by the test suite below (manifest test re-reads the committed extractor output and element-diffs every field/struct/global; literal tests pin ConstraintNode, the atom switch and the velocity-motor chain independently).
- Held elements (named above, not counted as diffs): 49 field offsets, 18 struct sizes, 22 unmatched trace names.

## Tests actually run (VM, flock + CARGO_BUILD_JOBS=2, private target dir)
- `cargo test -p fo3_physics` → **exit 0; 47 passed, 0 failed** (44 lib + 1 + 2 across the crate's test binaries).
- New DL-S5 tests (4, all ok): manifest-vs-extractor element diff, ConstraintNode literals, modifier-atom case literals, velocity-motor chain literals.
- Warnings: **0 in all touched files** (havok_file_data.rs, lib.rs). Pre-existing warnings in untouched files (fo3_physics stdcall_noops.rs / mopp/*, fo3_esm, fo3_gamebryo_core) were left as-is.

---

## Correction (appended by S2-DATALAYOUT-S5-FIX, 2026-12-06; original text above preserved unchanged)

The RA-DATALAYOUT-S5 audit (42/45 PASS) found three hold-classification errors and one counting error in the draft above. All are corrected in commit 3a5a5e2 on branch `datalayout-s5-draft` (on top of 6891df6, local only).

### Root cause
The extractor's block grammar (`BLOCK_RE` in `tools-datalayout-s5/extract_filedata.py`) accepted only `: public <name>` inheritance. Canon blocks written with plain inheritance (`: Base`) were never parsed, so their trace names were reported as "no block in the row's canon file" — that reason, stated in the Held sub-elements section above, is inaccurate for 11 of the 22 unmatched names: the blocks exist in-file but were missed by the grammar.

### The 6 wrongly-held structs — now landed (values from extractor output only)
- **G279:5** (hkpconstraintdata.cpp, the row's OWN file — the draft's claim above that the three atoms "live in other rows' files" is factually wrong): hkpSimpleContactConstraintAtom size **6** (fields @2, @4), hkpAngConstraintAtom size **4** (@2, @3), hkpAngFrictionConstraintAtom size **6** (@2, @3, @4); base hkpConstraintAtom size 2 was already in the manifest.
- **G286:3**: Node858 size **32**, Breakable858 size **40** (base Object858 = 16 already in the manifest; field offsets 16/20/24/28[/32/36/37]). Note: the audit text said 44 for Breakable858; hand recomputation from the canon body (last field ends at 38, alignment 4) and the canon allocation call for this type (0x28 = 40) both give **40**, which is what is landed.
- **G285:8**: S88b50_Collidable size **92**, with its in-file base S88b50_CdBody size **16** also landed; last field S88b50_PtrArray (in-file, size 12) at offset 80.

### Grammar scope (deliberate)
The grammar now accepts plain and access-specifier inheritance (`: Base`, `: public Base`). Scoped bases (`: ns::Base`, `: public ns::Base`), template bases and multiple bases remain unparsed (blocks skipped, names stay held): a scoped base identifies one namespace's block, while the extractor keys layouts by plain name — resolving it by last component collides with same-named blocks in other namespaces/files and produced wrong sizes when tried (e.g. G273:5's chain-instance cluster). Those holds stand, with this corrected, specific reason. Related hardening: an array field whose length is an unevaluated expression (e.g. `char acPad[0xe0 - 0x11]`) is now recorded as an unknown-size field (offset −1) instead of being silently dropped, which would have fabricated sizes.

### Consequential landings / reclassifications from the same grammar fix (each hand-verified against its canon file)
- G263:11: hkpStorageSampledHeightFieldShape size **112** landed with its in-file base block (size 96; all 23 base field offsets match the offsets encoded in their canon field names; derived fields FloatArray = 12 and HeightBool = 1, both in-file bodies).
- G279:13: ConstraintReference landed as a size **−1** entry (its size remains genuinely undeterminable — Matrix4f fields), with its first six field offsets (8/12/16/20/24/28) and its base ConstraintReferencedBase size **8** now recorded.
- G286:3: Type2Object858 / Type6Object858 / Type7Object858 landed as size **−1** entries (method-only Payload858 field + expression-length pad array — sizes genuinely undeterminable; no size is claimed).
- G270:6: hkpBreakableConstraintData_e1e0 recorded as a size −1, field-less entry (method-only body, unsized base; no values claimed).
- Remaining unmatched trace names: **11** (was 22). Held sub-elements now: 60 field offsets −1 (was 49), 23 struct sizes −1 (was 18).
- A semantic diff of old vs new extractor output confirms **zero previously landed elements changed value**.

### Census correction
- The draft's census above (**2,503 elements, 90 globals**) is a counting artifact: the 90th "global" was the header line `GLOBAL_FN_VA_COUNT 61152` in extract_out.txt. True draft census = **2,502 elements** (2,123 fields + 283 structs + **89** globals + 6 atom cases + 1 threshold). No element was missing.
- Post-fix census: 2,213 fields + 298 structs + 89 globals + 6 atom cases + 1 threshold = **2,607 elements**, 0 differing among transcribed (manifest test re-reads the regenerated extractor output and element-diffs every field/struct/global, including the 6 newly landed structs).

### Tests
`cargo test -p fo3_physics` (flock, CARGO_BUILD_JOBS=2, private target dir): **47 passed, 0 failed** (44 lib + 1 + 2). Extractor and generator re-runs reproduce extract_out.txt and havok_file_data.rs byte-identically. Warnings in touched files: 0.
