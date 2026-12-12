# RA-DATALAYOUT-S4-2 — independent re-audit of the S4 fix (READ-ONLY, VM only, PC untouched)

Lane RA-DATALAYOUT-S4-2 auditing branch `datalayout-s4-draft` @ commit 2a4a33a (S4-FIX).
Audit clone: ~/workspace/openfallout3/ra-datalayout-s4-2/work (local clone, audited tree
unmodified — `git status` clean at close). Owner pre-authorization: git operations, builds
and tests on this project's worktrees are pre-approved by the owner (stated in brief).
VM only — owner gaming, PC completely banned. Independent lineage throughout: canon
definitions read directly by me, my own capstone probes, my own manifest recount and
manifest-diff; the fix lane's extractor output was re-derived, not trusted.
Canon anchors re-measured by me: exe MD5 cca1519163124089e768cfe336c416a5 ✓;
f3_decomp @ f5bac1b54fc8 ✓.

## Headline verdict

**ALL 8 ITEMS PASS** (item 8 is an adjudication — the fix lane's claim is UPHELD).
The S4 fix is sustained at element level. **Flip-eligible (fully-landed) DL-S4 rows: 40
of 44**; the remaining 4 rows are landed-with-justified-held-sub-elements (below).
No new defects found in the fix.

## Item 1 — the 5 wrongly-held rows: PASS

Each canon definition read directly by me; each port table diffed field-by-field:

- **G295:7 hkStepInfo** — canon hkpdefaultworldmaintenancemgr.cpp:188, 4 floats in
  order. Port STEP_INFO_LAYOUT: @0/4/8/0xC w4, size Some(0x10) ✓.
- **G297:14 hkpSimulation** — canon include/havok/hkpSimulation.h: explicit `// +0x8…+0x28`
  comments + sizeof assert 0x2C in the same header. Port SIMULATION_LAYOUT: base @0 w8,
  m_eLastProcessingStep@0x8, m_pOwningWorld@0xC, m_bHasStepped@0x10 w1, pad11@0x11 w3,
  then @0x14/0x18/0x1C/0x20/0x24, m_uiSimulationType@0x28, size Some(0x2C) ✓.
- **G298:12 AgentJob** — canon hkpcpuagentsectorjob.cpp AgentJob def + FourFloatVector
  (4×f32) same file. My own MSVC layout computation: type@0 w2, islandIndex@2 w2,
  island@4, taskHeader@8, field0c@0xC, header@0x10, taskIndex@0x14 w2, numTotalTasks@0x16
  w2, numElements@0x18 w2, numElementsPerTask@0x1A w2, elements@0x1C, stepInfo@0x20 w0x10,
  union @0x30 (sectorIndex w4 / forceManifoldQualityType w1), size 0x34. Port
  AGENT_JOB_LAYOUT matches all 14 elements, size Some(0x34) ✓.
- **G016:393 StartMenu Option** — canon f3blk_00660000_o2.cpp:8244, the definition
  immediately following the OptionCallback typedef (:8243). Port START_MENU_OPTION_LAYOUT:
  12 fields, mask@0xC, kind@0x1C, callback@0x2C, size Some(0x30) ✓.
- **G016:394 MessageMenuEntry** — canon same file:22057; BSString {char*, u16, u16} = 8
  at :22021. Port MESSAGE_MENU_ENTRY_LAYOUT: strIconFilename@0 w8, strTitle@8,
  strMessageText@0xC w8, strButtonsText@0x14 w8, cFirstButtonResult@0x1C w1,
  strHotkeys@0x20 w8, fpResultCallback@0x28, iWarningContext@0x2C, size Some(0x30) ✓.
- The five FIELD_NAMES constants are gone from the port (grep: no hits) ✓.

## Item 2 — G059:4 vtable slot: PASS

Canon row file (bstempeffectgeometrydecal_o2_variant.cpp) declares vfn_000 (line 95) …
vfn_100 (line 159) followed immediately by PurgeSkinInstance (line 160) → slot 0x104;
src/NiRenderedTexture.h:183 independently annotates `/*104*/`. Port
TEMP_EFFECT_RENDERER_LAYOUT carries ("PurgeSkinInstance", 0x104); my count of the port
vtable: 66 slots, contiguous 0x0–0x104 step 4 ✓.

## Item 3 — generator regex defect + sweep: PASS

gen_port.py probe_stores now accepts `(0x[0-9a-f]+|\d+)`. My own capstone probe of the
exe (my script, my PE parsing) at ListBox ctor A 0x00660830 shows `mov [esi+4],edi` /
`mov [esi+8],edi` (0x66085b/0x66085e). Port LIST_BOX_LAYOUT_LAYOUT = 9/9 offsets
{4, 8, 0xC, 0x10, 0x14, 0x18, 0x1C w2, value@0x20, flags@0x2C w2} ✓; port
STRING_SETTING_OBJECT_LAYOUT = {+4, +8} ✓ (S025:818). My own old-vs-new regex sweep over
every PROBE block in extract_out.txt: decimal misses were exactly G016:392 {4,8},
S025:818 {4,8}, StartMenu init {8} (a load, not consumed), and none in the SetFullPath /
hkaAnimation probes. probe_stores is consumed only by the ListBox and string-Setting
tables — no other unlanded elements exist from this defect ✓.

## Item 4 — test blind spot removed: PASS

Generated manifest tests (read in full) re-read layout_manifest.tsv via include_str!,
build expectations from it, and now diff every element kind: plain fields, `<vtable:…>`
against the layout's vtable, `<base:…>` subobjects, `<vptr>` (via the field path),
`<size-only>` counted; struct sizes asserted for every (row, struct) pair with a landed
size, minus a disclosed SIZE_EXCLUSIONS list (G028 segment variants, 1 G074 entry) and
enumerated generated segment-variant element exclusions printed in the test code.
Test inventory recounted by me: **10** DL-S4 test functions (6 manifest + 2 esm pins +
2 repr(C)) — all 10 pass in my run. Note (not a failure): the diff is one-directional
(manifest ⊆ port), as in the original design.

## Item 5 — minor caveats + vtable slicing: PASS

- G074: port read_only_flag @0x20 width **1**; canon nimemstream.cpp reads
  `*(unsigned char*)(pThis + 0x20)` — verified by me ✓.
- S025:819: Setting / SettingBase / SettingRegistration sizes now Some(0x1);
  SettingRegistration's base entry stays width 0 (empty-base optimisation) ✓.
- Vtable-name slicing fixed to `field[8:-1]` in generator and generated tests; port slot
  names are whole ("Register", "AttachFileStream", "ReferencedObjectE2F", …) and
  destructors land as "destructor" ✓.

## Item 6 — census recount + holds: PASS

My recount from the raw manifest: **830 elements** = 585 field + 200 vtable + 21 base +
22 vptr + 2 size-only, over **96 (row, struct) pairs, 0 held**. Plus 30 non-manifest
elements (17 G021 asserts — 19 ASSERT lines minus Player.m5a9 / Info.md0, which belong
to other structs — + 9 ListBox probe + 2 string-Setting probe + 1 S020 float bits +
1 S033 first record) = **860 elements**. Manifest diff vs 7f333b2 (my own diff) contains
exactly the intended changes: +116 elements (67 renderer + 14 AgentJob + 12 Option +
11 hkpSimulation + 8 MessageMenuEntry + 4 hkStepInfo) and 4 corrected lines (3× S025:819
size, 1× G074 width) — nothing else moved. Port tables: 75 struct layouts
(33/17/13/6/1/5 per crate, confirmed in my generator re-run).
Row split confirmed: **40 fully landed + 4 landed-with-held-sub-elements = 44**. The 4
holds are the ones the first RA judged justified, each with a named reason:
G016:392 (chain globals + item sub-layout: no canon byte source for the 3-field item
identification), G075:20 (the +0x144/+0x248 body casts: binary probes land on unrelated
fragments, header layout landed), G291:24 (+0x150/+0x154: absent from the row's canon
file, trace-only), S025:818 (object size: probes show only +4/+8 this-stores; the +0x108…
writes go through a separately allocated sub-object).

## Item 7 — scoped tests / warnings / reproducibility: PASS

My run (flock, CARGO_BUILD_JOBS=2, private target dir):
`cargo test -p fo3_gamebryo_core -p fo3_physics -p fo3_ui -p fo3_esm -p fo3_script
-p fo3_combat --lib` → **2,061 passed / 1 failed of 2,062** (combat 150, esm 361,
gamebryo 1014, physics 42, script 43, ui 451 + 1 failed) — exactly the claimed numbers;
the single failure is the hk_string_ptr item adjudicated below. `cargo check
--all-targets` on the 6 crates: **0 warnings referencing any touched file**
(canon_layouts.rs ×6); pre-existing warnings in untouched files remain, as disclosed.
Reproducibility: I re-ran the extractor (capstone PYTHONPATH) and generator in my own
copy — layout_manifest.tsv (md5 c486366d…), extract_out.txt (2264da0f…) and all 6
canon_layouts.rs modules are **byte-identical** to the committed files; extractor
reports "manifest rows: 830; structs ok: 96; held: []". No decompiler identifiers
(FUN_/DAT_/Cls_ with values) appear in any port canon_layouts.rs.

## Item 8 — ADJUDICATION, hk_string_ptr test: fix lane's claim UPHELD

- The port code is **correct**. hk_string_ptr.rs (untouched by the fix commit — verified
  in the commit's file list) documents and implements the mask semantics: `assign` stores
  the pointer exactly as given; `c_string()` returns `stored & !1` because the stored
  value's lowest bit is a flag, not part of the address. The sibling tests
  (`assign_stores_the_exact_pointer`, `flag_bit_is_masked_on_read`,
  `copy_assign_stores_the_masked_pointer`, `reassign_replaces_the_stored_pointer`) all
  encode the same semantics and pass.
- The failing test `assign_returns_the_holder_itself` (hk_string_ptr.rs:108) asserts
  **full** pointer equality `holder.c_string() == text.as_ptr()`, contradicting the
  documented read-mask. A byte-string literal has alignment 1, so the outcome depends on
  the literal's address parity. Reproduced by me: at 2a4a33a the test fails with
  left 0x…a6 (masked) vs right 0x…a7 (raw) — the `b"abc\0"` literal sits at an odd
  address; at base 7f333b2 the same untouched test passes. The fix commit's added tables
  merely shifted the literal's address.
- The recommended fix is **the right one**: test-side, one line — compare against
  `text.as_ptr() as usize & !1`, the same shape as the sibling test directly above it.
  **Not applied by this lane (adjudication only).**

## New defects found

None in the fix. One cosmetic observation (not a defect): the generated physics manifest
test prints its G028 segment-variant exclusion block twice; behaviour is unaffected.

**Final: 8/8 items PASS (item 8 = adjudication upheld). Flip-eligible DL-S4 rows: 40.**
