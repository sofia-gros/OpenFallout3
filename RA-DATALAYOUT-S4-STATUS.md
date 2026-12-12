# RA-DATALAYOUT-S4 — independent re-audit STATUS (READ-ONLY, VM only, PC untouched)

Lane RA-DATALAYOUT-S4 auditing S2-DATALAYOUT-S4-DRAFT commit 7f333b2 (branch `datalayout-s4-draft`).
Canon verified independently: exe MD5 `cca1519163124089e768cfe336c416a5` ✓ (re-measured);
f3_decomp @ `f5bac1b54fc8` ✓ (re-measured). Audit scratch: `~/workspace/openfallout3/ra-datalayout-s4/`
(my own layout engine `myengine.py`, my own capstone probes `probe.py` — neither reuses draft code).

## Headline verdict

**36 PASS / 8 FAIL.** The 714-element manifest and the landed port tables for the
manifest-covered rows reproduce independently (see item 1). The failures are concentrated
exactly where the draft left the manifest: the probe-derived elements and the held rows.
Four claimed-landed probe elements never reached the port (generator regex defect), and
**all five "held-named" rows are in fact determinable from canon definitions**, as is the
one held vtable slot in G059:4. The draft's census claim "776 elements, 0 differing among
landed" is therefore not sustained: at least 4 of the 776 are not landed, and 38 held
elements (the 5 rows' 32 field offsets + their 5 sizes + 1 vtable slot) were
determinable from canon after all.

## Item 1 — independent layout recomputation (44 rows)

Method: my own 32-bit MSVC layout engine parsing the canon tree (per-row canon file
scoped, explicit `// +0xXX` comments and FNV_STATIC_ASSERT/_sizecheck_ asserts honoured),
plus my own signature diff of the committed manifest against the 6 port modules
(size + every field offset/width + every vtable-slot offset), plus direct canon-source
reads for every pair my engine flagged.

- Manifest: 714 data lines (recounted: 578 field + 134 vtable + 2 size-only = 714 ✓).
  90 (row,struct) groups; my signature diff matches a port struct exactly for 82/90.
  The 8 non-matching groups are precisely the disclosed segment-variant artifacts
  (G028 hkSweptTransform partial view in 165; hkReferencedObject segment vtable views in
  171/198/419/426/432/446; G074 NiMemStream ray-helper same-name struct) — in each case
  the landed consensus matches the complete canon definition / canon header, which I
  read directly (e.g. hkArray 0xC in f3blk_00980000_od_2.cpp:440; hkReferencedObject
  0x8 with fields +0x4/+0x6 and size assert in include/havok/hkReferencedObject.h).
- My engine independently checked 289 field/base elements over 60 (row,struct) pairs
  with **0 genuine mismatches**: every initial flag resolved to my engine picking a
  same-named definition from a different canon file, one-line definitions, MI vptr
  sharing, or empty-class size — each adjudicated by reading the row's canon source:
  - BSFile family (G009:3): canon `_sizecheck_` typedefs in archive.cpp:125-128 confirm
    NiFile 0x30 / BSFile 0x158 / ArchiveFile 0x160 / CompressedArchiveFile 0x178 ✓;
    ArchiveStreamFile manifest has StreamSecondary base at +0x158, size 0x15c ✓.
  - G021:365: canon file carries 5 sizeof asserts (TESForm 0x18, TESChildCell 4,
    TESObjectREFR 0x60, MobileObject 0x80, Projectile 0x140) + 14 offsetof asserts;
    the 17 counted elements are the 5 sizeofs + the 12 offsetofs belonging to the
    row's structs (Player.m5a9 / Info.md0 belong to other structs) ✓.
  - G047:7 BGSExplosion = 36 ints + pointer @0x90 = 0x94 ✓ (computersmenu.cpp:3687).
  - G048:5 Derived = primary base 8 + secondary base at +8 (size 4) = 0xC ✓
    (bhktelekinesislistener_o2_variant.cpp:65-83, incl. the file's own comment that
    the secondary subobject starts at offset 8).
  - G075:20 header layout = 0x403: FolderPath@0, DriveLetter@0x100, Extension@0x103,
    BaseName@0x203, DirectoryComponent@0x303 ✓ (nifilename_packet.h:10-20 — note a
    different field order exists in niimageconverter.cpp's segment def; the row's
    named header wins).
  - G292:8 NativeCollector1486 = 0xC header + union Storage518 0x18E8
    (deferred[1594]×4) + count @0x18F4 = 0x18F8 ✓ (hkpbroadphaseborder.cpp:289-295).
  - G294:89 = base 8 + 4×hkArrayD065 (0xC) → m_name @0x38, size 0x44 ✓.
  - S024 Menu = vptr + 8 ints = 0x24 ✓; Tile = vptr + 14 ints = 0x3C ✓
    (f3blk_00be0000_o2.cpp:16-81).
  - S025:817 StartupEntry 6 ints = 0x18 ×20 and StartupEntry84 0x54 ×2: zero-fill
    proven by my own PE section arithmetic (.data raw size 0x126800; deltas
    0x128350 / 0x12c598 both beyond raw) ✓.
  - S020:428: my own exe read @0x00db7260 → bits 0xff7fffff = −FLT_MAX ✓, landed as
    VECTOR_LIMIT_NEGATIVE_BITS = 0xFF7FFFFF ✓; 4 zero-fill globals ✓ by section math.
  - S033:4751 Entry = 0x18, all 9 field offsets match the canon def
    (f3blk_00d80000_o2.cpp:48-58); my own exe reads of both tables give an identical
    first record (name 0x00e3ff58, category 0x18, attributes 0x03, id 0x000c, rest 0),
    byte-equal to the port's DESCRIPTOR_TABLE_FIRST_RECORD ✓.
- Caveats (not failures): G074 field_20 (read-only flag) is recorded with width 4
  although the canon body reads it as `unsigned char` at +0x20 — offset correct, width
  is the extractor's this-offset granularity. S025:819's method-only shells are
  recorded as size 0 (a shell convention; strict MSVC sizeof of an empty class is 1) —
  disclosed in the draft STATUS, no fields exist to diff.

## Item 2 — G075:20 adjudication

**Holding the two casts is CORRECT.** My own bounded probes (global function set,
88,818 VAs, same bound as the draft):
- @0x00b006b0 (canon-attributed SetFullPath): a tiny unrelated epilogue fragment
  (`mov ecx,[ebp+0x1c]; mov edx,[ecx]; mov eax,[edx+0x24]; call eax; … ret 4`) — not
  the canon body. The draft's probe result is confirmed.
- @0x00aa27d0 (canon-attributed ctor): also an unrelated tail fragment (zeroes three
  pointed-to dwords, `ret 0xc`) — not the _splitpath_s ctor, so the binary cannot
  confirm the header field order either.
- A raw .text scan for disp32 0x144/0x248 co-occurrence finds hundreds of unrelated
  uses; none is attributable to SetFullPath. **No other binary evidence in this build
  decides the +0x144/+0x248 casts.** The header layout (source (a)) is landed and
  verified; the canon body's casts (strcpy_s(this+0x144,260), *(uint*)(this+0x248)=0)
  fall inside the Extension/BaseName buffers and contradict the header boundaries —
  a genuine recorded (a)/(b) disagreement, correctly held. Row PASS.

## Item 3 — the 6 partial rows' held sub-elements

- G016:392 chain globals + item sub-layout: hold **justified**. The generic canon
  BSSimpleList<T> (include/layout_support.h:275) is a 2-field {item, next} template
  and does not match the row's 3-field {obj,data,next} item identification; no
  ListBox-specific instantiation or byte source exists. (But see the FAIL below:
  two *landed* probe offsets are missing from the port.)
- G059:4 renderer vtable slot: **NOT indeterminable — FAIL.** The row's own canon
  file declares the renderer interface in order vfn_000 … vfn_100 followed by
  PurgeSkinInstance (bstempeffectgeometrydecal_o2_variant.cpp:93-161), putting
  PurgeSkinInstance at vtable offset **0x104**; include/NiRenderedTexture.h
  independently annotates `/*104*/ virtual void PurgeSkinInstance(...)`. The draft
  held "0x100" — that is vfn_100's slot, not PurgeSkinInstance's.
- G291:24 detail-array +0x150/+0x154: hold **justified** — neither offset appears
  anywhere in hkpaabbphantom.cpp (grep: no hits); identification is trace-only and
  SPEC §2.1/§3 bars trace-only offsets.
- S025:818 size: hold **justified** (my probe of 0x005752c0 confirms only +4/+8
  this-stores; the +0x108.. writes go through a separately allocated sub-object).
  But the two *landed* elements are missing from the port — FAIL, below.
- S025:819 method-only shells: **justified** — the row file's Setting/SettingBase
  segment defs are method-only (f3blk_00c80000_o2.cpp:316ff); size-only recording
  is the honest representation (with the size-0 caveat in item 1).

## Item 4 — the 5 held-named rows: ALL FIVE ARE DETERMINABLE → ALL FAIL

The draft claims no offsets exist in any canon definition after both recovery
attempts. Independent search of the canon tree refutes this for every row:

- **G295:7 FAIL** — the row's own file defines it: hkpdefaultworldmaintenancemgr.cpp:188
  `struct hkStepInfo { float m_uiStartTime; float m_fEndTime; float m_fTimeStep;
  float m_fInverseDeltaTime; };` — exactly the row's 4 names, in order →
  offsets 0, 4, 8, 0xC, size 0x10.
- **G297:14 FAIL** — include/havok/hkpSimulation.h:30-39 gives explicit `// +0xXX`
  comments for the field set on hkReferencedObject (size 8): m_eLastProcessingStep
  +0x8, m_pOwningWorld +0xC, m_bHasStepped +0x10, m_fElapsedSimulationTime +0x14,
  m_fSimulationTime +0x18, m_fStepDeltaTime +0x1C, m_fFrameMarkerTime +0x20,
  m_fFrameMarkerPsiSnap +0x24, m_uiSimulationType +0x28 (size 0x2C). All 8 of the
  row's named fields are offset-pinned there.
- **G298:12 FAIL** — the row's own file defines it: hkpcpuagentsectorjob.cpp:303-313
  `struct AgentJob { unsigned short type, islandIndex; Island* island; int
  taskHeader, field0c; Batch* header; unsigned short taskIndex, numTotalTasks;
  unsigned short numElements, numElementsPerTask; Entry** elements; FourFloatVector
  stepInfo; union { int sectorIndex; unsigned char forceManifoldQualityType; }; }`
  with FourFloatVector = {float x,y,z,w} (same file:87) → type@0, islandIndex@2,
  island@4, taskHeader@8, field0c@0xC, header@0x10, taskIndex@0x14, numTotalTasks@0x16,
  numElements@0x18, numElementsPerTask@0x1A, elements@0x1C, stepInfo@0x20,
  sectorIndex/forceManifoldQualityType@0x30, size 0x34.
- **G016:393 FAIL** — f3blk_00660000_o2.cpp:8244-8257 defines the StartMenu
  `struct Option` with named fields in order: unk00@0, label@4, unk08@8, **mask@0xC**,
  tileTemplate@0x10, unk14@0x14, unk18@0x18, **kind@0x1C**, count@0x20, limit@0x24,
  unk28@0x28, callback@0x2C (size 0x30) — the same file's OptionArray
  basicOptions/userOptions usage (lines 8388, 8405ff) accesses ->mask/->kind/->label.
- **G016:394 FAIL** — f3blk_00660000_o2.cpp:22057-22066 defines
  `struct MessageMenuEntry { BSString strIconFilename; char* strTitle; BSString
  strMessageText; BSString strButtonsText; char cFirstButtonResult; BSString
  strHotkeys; void* fpResultCallback; int iWarningContext; … }` with BSString =
  {char*, u16, u16} = 8 bytes (same file:22021) → icon@0, title@8, messageText@0xC,
  buttonsText@0x14, firstButtonResult@0x1C, hotkeys@0x20, callback@0x28,
  warningContext@0x2C, size 0x30. The row's DAT_00f6b19c is declared in the same
  segment as `extern EntryArray DAT_00f6b19c` of MessageMenuEntry**.

## Item 5 — reproducibility: PASS

Re-ran the committed extractor (capstone venv python) and generator from copies in
my scratch: `layout_manifest.tsv` and `extract_out.txt` byte-identical to the
committed copies (md5 1daeff15802fc6be71e2ea860aa2e8eb / 3bf1e2aa6a1a2c65649f673a17f2a4e9),
and all 6 generated modules byte-identical (`cmp` clean ×6). Note: the extractor
needs a python with capstone (system python3 lacks it; a project venv works).

## Item 6 — test independence + completeness: PARTIAL FAIL

- The manifest tests do re-read the committed layout_manifest.tsv via include_str!
  and build expectations from it (not from the port tables) ✓; I re-ran the DL-S4
  tests myself (flock, CARGO_BUILD_JOBS=2, private target dir): all pass.
- But coverage is narrower than the draft STATUS claims:
  (a) every manifest test skips all `<…>` entries — **no vtable slot and no base
  subobject is diffed by any test** (134 vtable elements unverified by the suite;
  my signature diff verified them instead, 82/90 groups exact);
  (b) struct **sizes are never asserted** by the manifest tests — only the 2 esm pin
  tests and 2 repr(C) tests pin any size;
  (c) the draft STATUS's test inventory is wrong: there are **10** new test
  functions, not 11 (6 manifest + 2 esm pins + 2 repr_c), and the esm pins are
  ×2 (MobileObject 0x80, Projectile 0x140), not "×5" — TESForm/TESChildCell/
  TESObjectREFR sizes have no pin test;
  (d) probe-derived elements (ListBox, string-Setting) are not in the manifest at
  all, so no test covers them — which is how the item-3/4-element loss below
  went unnoticed.
- Census recount: manifest counted from data lines only = 714 ✓; the +62
  (17 G021 asserts + 9 ListBox + 2 string-Setting + 1 S020 float + 1 S033 record +
  32 name-set entries: 4+8+10+3+7 ✓) gives 776 as claimed — but 4 of those 776
  are not actually landed (next section), so "0 differing among landed" fails.

### Landed-element loss (generator defect, affects G016:392 and S025:818)

gen_port.py's `probe_stores` regex requires a `0x` prefix
(`\[… \+ (0x[0-9a-f]+)\]`), but capstone prints small offsets as `[esi + 4]` /
`[esi + 8]`. My own disassembly of both ctors confirms the stores exist
(0x00660830: `mov [esi+4],edi; mov [esi+8],edi; …`; 0x005752c0: `mov [esi+8],eax;
mov [esi+4],ecx`). Consequences:
- G016:392: port LIST_BOX_LAYOUT_LAYOUT has 7 fields; **+0x04 and +0x08 are
  missing** (the other 7 probe offsets landed, incl. value@0x20 and flags@0x2C w2).
- S025:818: port STRING_SETTING_OBJECT_LAYOUT has **0 fields** — both claimed
  landed elements (+4, +8) are absent.

## Item 7 — scope: PASS

44 rows exactly: final_groups DL-LAYOUT-NAMED = 42 + G295:7 + G297:14 taken from
DL-RESIDUAL per SPEC §1 = 44 ✓. G091:17 sits in DL-FILESCOPE-GENERIC (DL-S6) and
is not in this slice ✓ (not double-counted). Group sizes across final_groups.json
sum to 286 ✓ — the 286-row reconciliation is intact.

## Per-row table (44)

| Row | Verdict | Basis |
|---|---|---|
| G003:4 | PASS | engine + canon defs (MyRTTI 8, MyCtrl 0x34, MyHost 0x10) |
| G003:5 | PASS | elem 8 + shell items@0x14/count@0x18 from body casts |
| G009:3 | PASS | _sizecheck_ asserts 0x30/0x158/0x160/0x178; StreamSecondary @+0x158 |
| G016:392 | **FAIL** | probe offsets +0x04/+0x08 missing from port (gen regex); chain/item hold justified |
| G016:393 | **FAIL** | held-named claim false: Option def f3blk_00660000_o2.cpp:8244 (mask@0xC, kind@0x1C) |
| G016:394 | **FAIL** | held-named claim false: MessageMenuEntry def f3blk_00660000_o2.cpp:22057 (size 0x30) |
| G021:365 | PASS | 5 sizeof + 12 offsetof asserts verified in canon file |
| G028:165 | PASS | consensus matches canon defs; 165 SweptTransform partial view disclosed |
| G028:171 | PASS | consensus vs include/havok/hkReferencedObject.h; segment views disclosed |
| G028:173 | PASS | hkArray/hkReferencedObject consensus verified; 2-field segment view disclosed |
| G028:198 | PASS | as 171 |
| G028:200 | PASS | as 173 |
| G028:419 | PASS | hkArray 0xC verified in row file (line 5675); consensus landed |
| G028:426 | PASS | vptr-less segment view disclosed; consensus (0x8) matches canon header |
| G028:432 | PASS | as 426 |
| G028:446 | PASS | as 173 |
| G028:449 | PASS | hkArray complete def 0xC verified in row file (line 440); 2-field view disclosed |
| G047:7 | PASS | 0x94 recomputed from canon def |
| G048:4 | PASS | Emitter 0x178 + Vector4 0x10, engine-verified |
| G048:5 | PASS | Base 8 / Secondary 4 / Derived 0xC, secondary @+8 from canon def |
| G053:6 | PASS | engine-verified incl. stream record 0x1c, shape-key set 0xc4 |
| G053:7 | PASS | Obj6b9 0x70 + asserts (NiUpdateData 0xc, NiMemObject 0x1) |
| G056:5 | PASS | Holder/Base 0x14 verified vs row file def |
| G059:4 | **FAIL** | held vtable slot determinable: PurgeSkinInstance @0x104 (row file decl order + NiRenderedTexture.h /*104*/) |
| G068:77 | PASS | NiRTTI 0x8 assert in nirtti.cpp |
| G074:65 | PASS | body-cast offsets 0x10-0x20 + fn ptrs 0x8/0xC landed; ray-helper entries excluded (disclosed); width caveat on +0x20 flag |
| G075:19 | PASS | NiBinaryStream 0x10 / NiFile 0x30 verified |
| G075:20 | PASS | header layout 0x403 verified; casts correctly held (item 2) |
| G077:4 | PASS | AnimationObject 0x28, field order = canon copy-ctor assignment order |
| G092:4 | PASS | QsTransformMatrix 48, repr(C) test passes |
| G291:24 | PASS | AabbPhantomLayout landed; +0x150/+0x154 hold justified (absent from row file) |
| G292:8 | PASS | 0x18F8 recomputed from canon def incl. union |
| G293:3 | PASS | Record 0x10 / Object 0x34 / Flags 0x14 verified |
| G294:89 | PASS | 0x44, m_name @0x38 recomputed |
| G295:7 | **FAIL** | held-named claim false: hkStepInfo def in row file:188 (size 0x10) |
| G297:14 | **FAIL** | held-named claim false: include/havok/hkpSimulation.h explicit +0x8..+0x28 |
| G298:12 | **FAIL** | held-named claim false: AgentJob def in row file:303 (size 0x34) |
| S020:428 | PASS | −FLT_MAX bits re-read from exe; zero-fill globals by section math |
| S024:442 | PASS | Menu 0x24 recomputed; GetID slot by declaration order |
| S024:443 | PASS | Tile 0x3C recomputed |
| S025:817 | PASS | StartupEntry 0x18×20 + 0x54×2, zero-fill proven independently |
| S025:818 | **FAIL** | claimed landed +4/+8 absent from port (empty table; gen regex); size hold justified |
| S025:819 | PASS | vptr-only 4-byte layouts landed; method-only shells justified (size-0 convention caveat) |
| S033:4751 | PASS | Entry 0x18 all offsets + first-record image re-read from exe |

**Totals: 36 PASS, 8 FAIL** (G016:392, G016:393, G016:394, G059:4, G295:7, G297:14,
G298:12, S025:818). No code, ledger, or draft files were modified by this audit.
