# RA-DATALAYOUT-S5-2 — confirmation re-audit of the DL-S5 FIX (READ-ONLY, VM only, PC untouched)

Target: FIX commit **3a5a5e2** on branch `datalayout-s5-draft` (on top of draft 6891df6), worktree `step2-scratch-datalayout-s5-draft/work` (clean, HEAD verified by git log).
Canon: f3_decomp @ f5bac1b54fc8fde16294c1d6779f27407d0a117b ✓. Exe MD5 `cca1519163124089e768cfe336c416a5` ✓ (also asserted in the extractor output header).
Method: every layout below recomputed by hand from the canon bodies (32-bit MSVC rules: base subobject at 0, natural alignment, tail padding), independently of the extractor; extractor output used only as the thing being checked. My own semantic-diff script: `~/workspace/openfallout3/ra-s5-2-scratch/mydiff.py`.
No code, ledger, or draft was modified.

## Item 1 — The 6 landed structs: PASS (all fields/offsets/sizes reproduced from canon)

- **G279:5 atoms** (canon `hkpconstraintdata.cpp`, bodies in the row's own file; base `hkpConstraintAtom {unsigned short type}` = 2, align 2):
  - `hkpSimpleContactConstraintAtom`: u16 @2, u16 @4 → **6** ✓ (extractor idx=180: size 6, align 2, offsets 2/4)
  - `hkpAngConstraintAtom`: u8 @2, u8 @3 → **4** ✓ (idx=181)
  - `hkpAngFrictionConstraintAtom`: u8 @2, @3, @4 → end 5, align 2 → **6** ✓ (idx=182)
- **G285:8** (canon `hkpconstraintsolversetup.cpp`):
  - `S88b50_CdBody` {ptr @0, u32 @4, ptr @8, ptr @12} → **16** ✓ (idx=220)
  - `S88b50_Collidable`: base 16, then s8@16, u8@17, u16@18, u32@20, s8@24/25/26, pad, u32@28, u32 @32/36/40/44, u32 @48/52/56/60, u16@64, u16@66, ptr@68, ptr@72, float@76, `S88b50_PtrArray` {ptr,int,int}=12 @80 → **92**, 22 fields ✓ (idx=221; every one of the 22 extractor offsets matches my hand trace)
- **G286:3** (canon `hkpconstraintdatacloningutil.cpp`; base `Object858` = vptr@0 + u16@4 + u16@6 + int@8 + int@12 = 16):
  - `Node858`: int@16, int@20, ptr@24, float@28 → **32** ✓ (idx=235)

## Item 2 — Breakable858 adjudication: **40 is correct; the original audit's 44 is wrong**

Derivation from the canon body (`hkpconstraintdatacloningutil.cpp`, `struct Breakable858 : Object858`):
base Object858 = 16 (above); derived fields: int @16, int @20, `Object858* m_pConstraintData` @24, int @28, float @32, u8 @36, u8 @37 → last field ends at byte **38**; struct alignment = 4 (base/int/float) → tail padding to **40**.
Allocation evidence (canon code's own clone path, same file): `AllocA<Raw858b>(0x28)->FUN_00d4df30(pkChild)` creates a Breakable858 — 0x28 = **40**; the Node858 clone uses `AllocA<Raw858b>(0x20)` = 32, matching Node858's computed 32. Two independent canon evidences agree on 40.
44 would require 6 extra bytes that no field, base, or allocation in canon accounts for (it appears to have been an over-count in my predecessor audit). The FIX lane landed **40** (idx=236, offsets 16/20/24/28/32/36/37) — correct, and flagging the deviation from its brief was the right call.

## Item 3 — No previously landed element changed: PASS

My own semantic diff (keyed by file+struct name and file+struct+field name, renumbering ignored) of extractor output at 6891df6 (extracted from git) vs at 3a5a5e2:
- **0 changed** struct (base/size/align) values, **0 changed** field (arr/offset/size/type) values, **0 removed** structs or fields, globals identical (89 = 89, empty symmetric difference).
- All additions are confined to exactly the 6 rows the FIX claims: new structs only in files 4 (G263:11: hkpStorageSampledHeightFieldShape + stand-in base), 13 (G270:6), 25 (G279:5: the 3 atoms), 26 (G279:13: ConstraintReference + ConstraintReferencedBase), 32 (G285:8: CdBody + Collidable), 34 (G286:3: Node858, Breakable858, Type2/6/7Object858). New fields likewise only in files 4/25/26/32/34.
(The large line count of the extract_out.txt diff in 3a5a5e2 is renumbering churn only, as the semantic diff proves.)

## Item 4 — Remaining holds genuinely indeterminable: PASS

Recount from the post-fix extractor output: **60** field offsets −1, **23** struct sizes −1, **11** UNMATCHED names. Spot checks confirm the −1 fields are template-instantiation / unknown types (e.g. `hkArrayE474<hkVector4E474>`) and primitives legitimately downstream of them.
The 11 unmatched names (hkVector4q, hkRotationD52F, hkpConstraintChainInstance, hkpAction, DD05, hkpPoweredChainData, m_vec, m_auiHeaderValues, union, C865, D1E5A) are exactly the set the first audit already adjudged genuine; nothing determinable remains held.

Scoped-base claim **verified in canon, not taken on trust**:
- G273:5 (`hkpconstraintchaininstance.cpp`): `hkpConstraintInstance : public hkDD05::hkRefObj` and `hkpAction : public hkDD05::hkRefObj` live inside namespaces (`hkDD05`, `FUN_00cf3f40`, `FUN_00cb0a60`); the in-namespace `hkDD05::hkRefObj` body is {virtual, u16, s16}. Multiple *distinct* plain-named `hkRefObj` bodies exist across canon (e.g. the unrelated one in `hkpconstraintutils.cpp` with an explicit `void* m_vtbl` field, plus address-tagged variants hkRefObj858/C904/DC88/…), so last-component resolution cannot identify the right one; and `hkpAction`'s field `m_name` has the scoped type `FUN_00cb0a60::hkStringPtr` while `hkpConstraintInstance::m_data` is `hkDD05::hkpConstraintChainData*` — scoped-typed fields the plain grammar cannot size, so any landed size would be fabricated. Holding is correct.
- G274:7 (`hkppoweredchaindata.cpp`): `hkpPoweredChainData : public hkE3B9::hkReferencedObject` (scoped base) with field `hkArrayE3B9<hkE3B9::EntryE3B9> m_kEntries` (template-of-scoped type). Resolving the base by last component and dropping the unsizable array field yields base+16 (the four ints) — the FIX lane's reported wrong 24 — versus the true layout which must also carry the array. Leaving it unparsed is correct rather than lazy: the alternative demonstrably lands a wrong size.

## Item 5 — Post-fix census recount: PASS

Counted directly from the committed post-fix `extract_out.txt` (not from any STATUS): 2,213 `FIELD` lines + 298 `STRUCT` lines + 89 `GLOBAL ` lines + 6 atom cases + 1 chain threshold = **2,607 elements** ✓. The Rust manifest carries the new values (e.g. the size-92 Collidable entry is present in `havok_file_data.rs`), and the FIX lane's manifest-vs-extractor test (47 passed, 0 failed) covers the element diff of landed values; my hand recomputes in Items 1–2 independently confirm the newly landed values, so 0 differing among landed stands.

## Item 6 — Correction section accuracy: PASS

The correction appended to `S2-DATALAYOUT-S5-DRAFT-STATUS.md` (original draft text preserved verbatim above it, including the wrong 2,503/90 census and the "live in other rows' files" claim, both left intact and explicitly superseded):
- Root cause stated accurately: `BLOCK_RE` accepted only `: public <name>` inheritance; plain `: Base` blocks were skipped and misreported as "no block in file" (inaccurate for 11 of 22 names) ✓ matches my canon inspection.
- Breakable858 discrepancy stated accurately: audit said 44, landed 40 with the body-end-38/align-4 derivation and the 0x28 allocation ✓ (independently adjudicated in Item 2).
- Census correction (2,503→2,502 pre-fix, 90→89 globals, `GLOBAL_FN_VA_COUNT` header artifact) and post-fix census 2,607 both match my recounts ✓.
- Grammar-scope decision and the expression-length-array hardening are stated with their reasons; the consequential landings (G263:11 size 112, G279:13 ConstraintReference size −1 with base 8, G286:3 Type2/6/7 as −1, G270:6 −1 entry) are all disclosed and are exactly the additions my semantic diff found — no undisclosed changes.

## Overall verdict

**DL-S5's 45 rows are now audit-clean.** The 3 former FAIL rows (G279:5, G285:8, G286:3) are resolved with values I reproduced from canon by hand; no previously landed element changed; the census is correct at 2,607.
Rows that remain **partial** (landed elements all correct; named sub-elements held with verified-genuine reasons): the rows carrying the 60 offset-−1 fields / 23 size-−1 structs (template/stand-in/scoped types, incl. G263:11's remaining holds, G279:13 ConstraintReference size, G286:3 Type2/6/7Object858 sizes, G270:6, G273:5 chain cluster, G274:7 hkpPoweredChainData), the 11 unmatched trace names listed in Item 4, G267:7 (layout lives in the Havok header per the canon trace itself), and G259:6 (switch values rest on canon source; the bounded binary cross-check is inconclusive, as adjudged acceptable in the first audit). These are genuine indeterminables from the canon files, not completeness gaps.
