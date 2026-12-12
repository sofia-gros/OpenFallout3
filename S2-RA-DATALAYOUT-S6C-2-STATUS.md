# S2-RA-DATALAYOUT-S6C-2 — STATUS (full independent re-audit after FIX, in progress)

Lane: S2-RA-DATALAYOUT-S6C-2 (VM only, NO PC work). Read-only audit of FIX commits db922a4 + e738dad on branch datalayout-s6c-draft (clone step2-scratch-datalayout-s6c-draft/work). Draft tree and ledgers NOT modified.
Authorization: owner go-ahead 2026-12-06 11:48 JST covers git/builds/tests on project worktrees; execution-risk notices on project output recorded, work continues.

## Method (independent — FIX extractor/census NOT used as sole derivation)
- Primary census: RA-1's own from-scratch parser (ra-s6c-scratch/mycensus.py), written before the FIX existed, re-run against the NEW committed manifest. Plus fresh direct canon-text reads for every adjudication and FIX item.
- Coverage definition: (stated before counting — see census section; carried from RA-1, restated explicitly below)

## Coverage definition (stated explicitly)
Same scope as RA-1, restated: per canon file (16 files fixed by the 12 rows in rows286.tsv): (a) STRUCT ELEMENTS = every field declarator of every struct/class/union block the row's ledger trace names or that a trace-named block needs; all declarator forms (plain/comma-listed, arrays with decimal/hex/identifier/constant-expression lengths EVALUATED, function pointers, ::-scoped/template/elaborated types, qualifiers stripped, __declspec(align) applied, bitfields sharing allocation units, anonymous union/struct members). Layout = 32-bit MSVC. (b) GLOBALS = every extern declaration statement (any depth, incl. extern "C"), each declarator once; VA from address-coded name else 0. (c) Landed = committed manifest filescope_staging_data.rs at e738dad, parsed independently. Declared==landed, dropped==0 required; every element compared (offset/size/align/bits/array_len; global VA+type; init_bytes vs exe raw bytes where VA maps into .data/.rdata raw). The 5 drop/defect classes tracked: (1) phantom/fabricated elements, (2) wrongful holds (offset/size −1 where canon determines the value), (3) address-element loss (VA or canon name dropped), (4) junk records (extractor artifacts that are not canon declarations), (5) undeclared landed records (in manifest, no canon declaration).

## Findings so far
- FIX commits db922a4 + e738dad verified present on datalayout-s6c-draft, tree clean.
- Independent census re-run (RA-1 parser, pre-FIX code, vs NEW manifest): 117 structs / 683 fields / 1182 globals landed; 116/117 structs matched by field-name sequence (1 unmatched = CSpeedTreeRT duplicate-name pairing ambiguity, same as RA-1, resolved manually below); held_but_mine_determines = 0 in ALL 16 files (was 50); bytes_bad = 0 and bytes_missing = 0 in ALL 16 files (init_bytes still exhaustively exact).
- Manifest scan: ZERO fields with offset −1 remain; the ONLY size −1 struct is Alloc with base std::allocator<Outer> — RA-1's one defensible hold. ✓
- hkMatrix3 (hkmatrix3.cpp): manifest now size 48, align 16, 3 fields — phantom `this` gone. ✓ (My parser's residual hkmatrix3.cpp diffs are the known type-spelling conventions: columns recorded as hkVector4 vs locally-seen float[4], CD4AF0Matrix3 columns float[4] vs CD4AF0Vector4 — offsets/sizes identical, same as RA-1.)
- CSpeedTreeRT held blocks verified element-by-element against RA-1's independently computed values: five 13-field blocks = 160 with unk14@20(28), instanceRefCount@48, instanceOf@52, unk38@56(13), computed@69, unk46@70(26), frondGeometry@96, unk64@100(60) — EXACT; 6-field = 72 (reserved@16(53), computed@69); 5-field = 72 (beforeComputed@16(53), m_bTreeComputed@69); 7-field = 100; 4-field = 72 (beforeComputed@20(49), m_bTreeComputed@69). ✓
- A616E0Pool: m_buckets @0, size 19992, array_len 7. ✓ (= RA-1's 7×2856.)
- Junk globals: manifest grep finds NO `) const float` / `) float` / `) const __m128` types and no junk global named `f` (the one remaining hit is a legitimate struct FIELD named f of type float). ✓
- Const restorations: NiFixedString m_kHandle = `const char*`; BB5F0C0RTTI m_pcName = `const char*`, m_pBaseRTTI = `const BB5F0C0RTTI*` — exactly RA-1's three. ✓
- Old↔new manifest multiset diff (my own, from git 63eef6a vs e738dad): 99 global records changed, all in the FIX's stated classes (junk-type records replaced by clean records at same VA with identical init_bytes; va=0 records replaced by VA+name records). No struct/field changes outside the FIX classes.

## Adjudication (a) — SlotObject field type: FIX is RIGHT, `int`
Canon blk_00a60000_o2.cpp: the struct literally named SlotObject (line ~1487, immediately followed by `extern SlotObject* g_pendingTable[10];` at :1494) declares `int m_iObjectReferenceCount; // +0x04`. The `long m_iObjectReferenceCount` at :941 belongs to `class NiShader`; the one at :1281 belongs to `class RefCountedNodeObject`. RA-1's `long` diff was a field-name-sequence pairing artifact (my parser paired the manifest SlotObject with the wrong same-field-name block). Manifest keeps `int` — canon-faithful. (Minor: FIX STATUS said :1281 was "FUN_00a61ec0_cls"; the block is actually RefCountedNodeObject — immaterial, both are not SlotObject.)

## Adjudication (b) — str_00ea72a0: REAL canon global, FIX is RIGHT to keep it
Canon f3blk_00ba0000_o2.cpp: `extern char str_00ea72a0[];` declared on the line at :3036 (same line as `extern Logger DAT_01068a70;`, after an inline struct definition — why RA-1's scan missed it), used at :3065 (`DAT_01068a70.FUN_0042f100(str_00ea72a0,0x44)`), and f3_decomp/build/units.json maps `?str_00ea72a0@tree_ba4bd0@f3m_00ba4bd0@@3PADA` → 0x00ea72a0. Manifest record: va 0x00ea72a0, type char, init_bytes `6e6f2066726f6e642067656f6d657472` = ASCII "no frond geometr" — matches the exe string at that VA ("no frond geometry exists, possible prior…", found independently in the exe image), consistent with the log call. RA-1's "undeclared lane global" verdict is WITHDRAWN.

## Census result (independent derivation)
- Landed (my parse of e738dad manifest): 117 structs, 683 fields, 1182 globals, 1 enum / 2 values.
- Declared (my canon parse): 683 fields in the selected blocks — the phantom is gone, so FIX's declared 683 == landed 683, dropped 0 is CONFIRMED by an independent method (RA-1's pre-FIX parser), not just by the FIX lane's own census.
- Drop classes after FIX: (1) phantom/fabricated: 0 (hkMatrix3 `this` removed). (2) Wrongful holds: 0 — no offset −1 anywhere; the single size −1 (Alloc/std::allocator<Outer>) is the defensible hold RA-1 already accepted. (3) Address-element loss: 0 — old↔new multiset diff shows every formerly va=0/blanked g_ record now carries VA + canon name (spot-verified against canon extern declarations: g_aspObjects_11f4514 and g_kSettings_11f4600 at blk_00a60000_o2.cpp:1557/:1556; g_unk012685ec, g_vtblInst0104da28, g_01269fe8 likewise declared in canon). (4) Junk records: 0 — all `)`-typed and name-`f` records gone, replaced by the real declarations at the same VAs with identical init_bytes. (5) Undeclared landed records: 0 — the one candidate (str_00ea72a0) is adjudicated REAL (above).
- init_bytes: exhaustively re-verified vs exe raw bytes — 0 bad, 0 missing across all 16 files.
- Residual diffs (all pre-existing RA-1-adjudicated conventions, NOT regressions; identical in kind to RA-1's list): empty-block size-0 convention (~20 stand-in blocks, MSVC would say 1); base=0 for hkReferencedObject (undefined in the 16 files; whole-canon 8 — slice convention now stated in the manifest header per FIX); stand-in type blanking (SdmBase m_buckets, FUN_00aa2020_Holder m_pImpl); type-spelling equivalences with identical offsets/sizes (hkMatrix3/CD4AF0Matrix3 columns); name-collision pairing artifacts of my own parser (Alloc ×many in S022, Manager/DeviceInterface/FUN_00aa09c0_base/FUN_00a744a0 pairings — RA-1 verified the lane values directly: Manager 4/4 ✓, DeviceInterface 4/4 ✓; FUN_00a744a0 4/4 and FUN_00aa09c0_base 0/1 remain named minor defects carried from RA-1, unchanged by FIX, which disputes their selection — unresolved but immaterial to layout of any trace-named element).

## Literal tests — canon-derivation verified
The 4 new tests in the manifest assert hard-coded values, each checked against canon/RA-1 independent values: hkmatrix3_literals (48 B, 3 fields, no `this`) ✓; a616e0_pool_literals (19992, m_buckets @0 size 19992 arr 7) ✓; speedtree_literals (160, unk14@20, computed@69, unk64@100, no offset<0 in the S022 file) ✓; g_global_literals (g_kSettings_11f4600 @0x011f4600) ✓. None derives its expectation from extractor output.

## Per-row verdicts (flip-eligible = every element landed AND correct; RA-1 definition)
| row | RA-2 verdict | grounds |
|---|---|---|
| G083:5 | FLIP-ELIGIBLE with caveat | Unchanged from RA-1 (all verified); caveat = hkReferencedObject base=0 convention (now stated in manifest header). |
| G083:6 | FLIP-ELIGIBLE (was NOT) | 4 junk global records removed; the real declarations they garbled are landed (DAT_01017d10/DAT_010c71e0 `const float`, DAT_01267e30 `float`, same VAs, init_bytes identical). Structs were already perfect. |
| G091:17 | FLIP-ELIGIBLE (was NOT) | hkMatrix3 phantom removed, 48/3 fields; 2 junk globals gone (g_signClear now `const __m128`, masks restored). Residual diffs = column type-spelling conventions only. |
| G345:99 | FLIP-ELIGIBLE | RA-1 defects cured: 5 g_ VA-losses now landed with VA+name; NiFixedString const restored. Remaining = size-0 convention notes. |
| G345:101 | FLIP-ELIGIBLE | Same g_ cure ×5; MemoryManager size-0 convention only. |
| G345:210 | FLIP-ELIGIBLE (was NOT) | Wrongful holds cured: A616E0Pool 19992, m_buckets @0. SlotObject `int` adjudicated CORRECT (see (a)). 2 g_ VA-losses cured. |
| G345:308 | FLIP-ELIGIBLE with defects noted | No −1; g_ cure ×? (file-level: all address-coded records landed). Carried minor defect: FUN_00a744a0 4/4 pairing dispute (unchanged, immaterial). |
| G345:349 | FLIP-ELIGIBLE with defects noted | No −1. Carried minor defect: FUN_00aa09c0_base 0/1 pairing dispute (unchanged, immaterial). |
| G345:410 | FLIP-ELIGIBLE | BB5F0C0RTTI const ×2 restored; 1 g_ VA-loss cured; size-0 conventions only otherwise. |
| S021:515 | FLIP-ELIGIBLE | Was clean in RA-1; re-verified: init bytes exhaustive 0 bad/0 missing; 1 g_ VA-loss cured. |
| S022:498 | FLIP-ELIGIBLE with caveat (was NOT) | All 55 wrongful field holds + 9 wrongful size holds cured with RA-1's exact values; str_00ea72a0 adjudicated REAL (see (b)). Caveat: 1 defensible hold remains — Alloc size −1 (base std::allocator<Outer>, undefined in the 16 canon files). Enum re-verified. |
| G349:409 | FLIP-ELIGIBLE | 4 g_ VA-losses cured; hkReferencedObject size-0 convention noted. |

**DL-S6c flip-eligible count: 12 / 12** (3 with caveats/defects noted as above; the two carried pairing disputes in G345:308/G345:349 concern non-trace-named stand-in blocks and do not block, per RA-1's own treatment of the same items).

## Progress
- [x] RA-1 + FIX STATUS files read.
- [x] Verify FIX commits present, tree clean.
- [x] Independent census re-run (declared vs landed, 5 drop classes).
- [x] Element verification of every FIX item (hkMatrix3, CSpeedTreeRT blocks, A616E0Pool, 43 g_ globals, junk removals, 3 const restorations, init_bytes).
- [x] Adjudications: (a) SlotObject = `int` (FIX right); (b) str_00ea72a0 = REAL (FIX right).
- [x] 4 new literal tests verified canon-derived (values above).
- [x] Scoped suite re-run DONE: `cargo test -p fo3_physics` under flock, CARGO_BUILD_JOBS=2, private target dir (deleted after): **51 passed / 0 failed** (48 lib incl. the 4 new literal tests, + 1 + 2 integration; doc-tests 0) — FIX's 51/0 independently reproduced; RA-1's withdrawn reproduction is closed. (First attempt's output was lost to a runtime restart mid-build — no confirmed outcome, not a failure; the re-run completed cleanly.) Draft tree verified clean afterwards; audit made no modifications to the draft tree or ledgers.
- [x] Per-row verdicts (12 rows) + flip-eligible count = 12.
