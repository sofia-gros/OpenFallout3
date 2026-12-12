# S2-DATALAYOUT-S4-FIX — STATUS

Lane: S2-DATALAYOUT-S4-FIX (VM only, PC untouched — owner gaming ban respected).
Worktree: ~/workspace/openfallout3/step2-scratch-datalayout-s4-draft/work,
branch `datalayout-s4-draft`, **new commit 2a4a33a on top of 7f333b2** (local only, no push).
Input: RA-DATALAYOUT-S4 audit (36 PASS / 8 FAIL). All 8 FAILs addressed; both RA minor caveats were real and are fixed.
No execution-risk notices were hit. No key material touched. Scratch: ~/workspace/openfallout3/s2-datalayout-s4-fix-scratch/.

## Fix 1 — the 5 wrongly held-named rows: LANDED (each verified in canon by this lane before landing)

Values enter only via the extractor pipeline (SPEC §3): the extractor now parses the canon
definitions; the generator transcribes the extractor output. No hand-typed offsets.

| Row | Canon definition (verified) | Extractor result | Port landing |
|---|---|---|---|
| G295:7 hkStepInfo | hkpdefaultworldmaintenancemgr.cpp:188 — 4 float fields in order | 4 fields @0/4/8/0xC, size 0x10 | fo3_physics STEP_INFO_LAYOUT, size Some(0x10) |
| G297:14 hkpSimulation | include/havok/hkpSimulation.h:30-39 — explicit `// +0x8…+0x28` comments; size assert typedef 0x2C in the same header | base hkReferencedObject @0 w8; 9 named fields at the commented offsets (m_eLastProcessingStep@0x8, m_pOwningWorld@0xC, m_bHasStepped@0x10 w1, m_fElapsedSimulationTime@0x14, m_fSimulationTime@0x18, m_fStepDeltaTime@0x1C, m_fFrameMarkerTime@0x20, m_fFrameMarkerPsiSnap@0x24, m_uiSimulationType@0x28) + pad11@0x11 w3, size 0x2C | fo3_physics SIMULATION_LAYOUT, size Some(0x2C) |
| G298:12 AgentJob | hkpcpuagentsectorjob.cpp:303-313; FourFloatVector same file:87 | 14 elements: type@0 w2, islandIndex@2 w2, island@4, taskHeader@8, field0c@0xC, header@0x10, taskIndex@0x14 w2, numTotalTasks@0x16 w2, numElements@0x18 w2, numElementsPerTask@0x1A w2, elements@0x1C, stepInfo@0x20 w0x10, sectorIndex@0x30 w4 + forceManifoldQualityType@0x30 w1 (anonymous union — extractor gained anonymous-union support), size 0x34 | fo3_physics AGENT_JOB_LAYOUT, size Some(0x34) |
| G016:393 StartMenu Option | f3blk_00660000_o2.cpp:8244 — the file carries 7 same-named segment `Option` definitions; the row's is the one following the OptionCallback typedef (extractor gained an anchored-definition selector keyed on that typedef) | 12 fields: unk00@0, label@4, unk08@8, **mask@0xC**, tileTemplate@0x10, unk14@0x14, unk18@0x18, **kind@0x1C**, count@0x20, limit@0x24, unk28@0x28, callback@0x2C, size 0x30 | fo3_ui START_MENU_OPTION_LAYOUT, size Some(0x30) |
| G016:394 MessageMenuEntry | same file:22057 (first of two identical-layout definitions; BSString {char*, u16, u16} = 8 at :22021) | 8 fields: strIconFilename@0 w8, strTitle@8, strMessageText@0xC w8, strButtonsText@0x14 w8, cFirstButtonResult@0x1C w1, strHotkeys@0x20 w8, fpResultCallback@0x28, iWarningContext@0x2C, size 0x30 | fo3_ui MESSAGE_MENU_ENTRY_LAYOUT, size Some(0x30) |

The five FIELD_NAMES constants are removed from the port. Supporting extractor changes:
`hkUint8`/`hkInt8` type sizes (canon hktypes), `OptionCallback` function-pointer typedef size.

## Fix 2 — G059:4 vtable slot: LANDED at 0x104

Verified: bstempeffectgeometrydecal_o2_variant.cpp declares the renderer interface
vfn_000…vfn_100 (65 slots, 0x00–0x100) followed by PurgeSkinInstance → slot offset **0x104**;
src/NiRenderedTexture.h:183 independently annotates `/*104*/`. The extractor now emits the
renderer's full vtable (66 slots + vptr, size 0x4); port fo3_gamebryo_core
TEMP_EFFECT_RENDERER_LAYOUT carries `("PurgeSkinInstance", 0x104)`. The draft's held 0x100
was vfn_100's slot.

## Fix 3 — generator regex defect: FIXED + sweep

Root cause (confirmed): gen_port.py `probe_stores` required `0x` before the displacement;
capstone prints small displacements in decimal (`[esi + 4]`). Pattern now accepts
`(0x[0-9a-f]+|\d+)` with base-aware parsing. After regeneration:
- G016:392 LIST_BOX_LAYOUT_LAYOUT: **9 of 9** probe offsets (+0x04/+0x08 restored).
- S025:818 STRING_SETTING_OBJECT_LAYOUT: **2 fields** (+4/+8; was empty).

**Sweep of ALL probe sections in extract_out.txt** (old vs new pattern, every PROBE block):
- ListBox ctor A (consumed): misses were exactly offsets {4, 8} — now landed.
- string-Setting ctor (consumed): misses were exactly {4, 8} — now landed.
- ListBox ctor B (not consumed by the generator; cross-check only): decimal misses {4, 8} — same offsets, no port elements derive from it.
- StartMenu init (not consumed): one decimal miss, a load at +8 — no port elements derive from it; G016:393 now lands from the canon definition instead.
- SetFullPath and hkaAnimation copy-ctor probes: 0 misses.
Conclusion: the only probe-derived port tables are ListBox and StringSettingObject; both are complete now; no other instance of the regex miss affects any port element.

## Fix 4 — test blind spots: CLOSED

The generated manifest tests (one per crate, still `include_str!` of the committed
layout_manifest.tsv, expectations built from the extractor output, never from the port
tables) now:
- diff **every** manifest element kind, scoped to the element's own (row, struct) layout
  via a generated index: plain fields, `<vtable:…>` slots, `<base:…>` subobjects, `<vptr>`,
  `<size-only>` entries — previously all `<…>` entries were skipped (134+ elements);
- assert **struct sizes** for every (row, struct) pair whose manifest size is landed.
Disclosed, generator-produced exclusions (printed in the generated test code, derived from
the manifest itself): the G028 segment-variant views (vs the landed consensus), the G074
ray-helper namesake (evidence `computed`), the general segment-variant list (45 G028 entries,
already covered by the G028 mechanism, plus exactly **1** elsewhere: the G075:19 NiFile
destructor slot, which belongs to a non-landed segment view of NiFile — the landed table
carries the G009 view's Seek/FileName/GetFileSize slots), and size-exclusion pairs whose
manifest size is a segment variant of the landed consensus.
Test-side struct indexing keys on a djb2 hash of the canon struct name so no decompiler
identifier text enters the generated code (generator's prohibition assert still passes).
Test inventory: **10** DL-S4 test functions (6 manifest + 2 esm pins + 2 repr(C)) — the fix
extended the 6 manifest tests in place; no new test functions.

**Additional defect found by this fix:** the generator sliced vtable names with
`field[9:-1]`, dropping the first character of every slot name ("Register"→"egister",
"~NiFile"→"NiFile" instead of the destructor). Fixed to `field[8:-1]`; port vtable names
are now correct (destructors land as "destructor", decompiler-named slots as "unnamed_slot").
This was invisible only because vtable entries were never diffed.

## Fix 5 — corrections + the RA's two caveats

- A correction section is appended to S2-DATALAYOUT-S4-DRAFT-STATUS.md (original text
  preserved): the false "no offsets exist" claim, the 0x100→0x104 slot, the regex root
  cause and the 4 never-landed elements, the test-inventory correction (10 not 11;
  esm pins ×2 not ×5), the vtable-slicing defect, and the recounted census below.
- **G074 caveat — REAL, fixed.** Canon reads the +0x20 flag as
  `*(unsigned char*)(pThis + 0x20)` (nimemstream.cpp:32). The extractor now derives
  this-offset widths from the canon cast types at each offset; field_20 (read_only_flag)
  is width **1** (other offsets verified: +0x10 void** → 4, +0x14/+0x18/+0x1C unsigned int → 4).
  The +0x21 flag stays held (named-member access in a segment struct only, no cast).
- **S025:819 caveat — REAL, fixed.** MSVC: a complete object is never 0 bytes. The
  extractor's layout engine now returns size ≥ 1 for an empty class while an empty *base
  subobject* still contributes 0 bytes (empty-base optimisation, matching the existing
  hkBaseObject precedent). Setting / SettingBase / SettingRegistration sizes are now **1**
  (SettingRegistration's base entry stays width 0). Full-manifest diff confirms no other
  struct's layout changed from this rule.

## Census — before / after (recounted from the raw records, same counting method as the draft)

- Before: manifest 714 elements; claimed total 776 with "0 differing" — not sustained
  (4 of the 776 never landed; 38 determinable elements held).
- After: manifest **830 elements** (585 field + 200 vtable + 21 base + 22 vptr + 2 size-only)
  over **96 (row, struct) pairs, 0 held**; plus 30 extract_out-derived elements
  (17 G021 asserts, 9 ListBox probe, 2 string-Setting probe, 1 S020 float bits, 1 S033
  first record) and 0 name-set entries = **860 elements, 0 differing among landed**
  (diffed by the extended suite; segment-variant exclusions as disclosed above).
  Delta check: 776 + 116 new manifest elements (49 from the five rows + 67 renderer)
  − 32 name-set entries (now inside the 830) = 860 ✓.
- Per-row: **40 fully landed + 4 landed-with-held-sub-elements** (G016:392 chain globals +
  item sub-layout; G075:20 two cast offsets; G291:24 +0x150/+0x154; S025:818 object size)
  = 44 rows. Remaining holds are exactly the ones the RA judged justified.
- Port tables: 75 struct layouts (gamebryo 33, physics 17, ui 13, esm 6, script 1, combat 5).
- Reproducibility: re-running the extractor (capstone venv python) and the generator
  reproduces layout_manifest.tsv, extract_out.txt and all 6 modules **byte-identically**
  (md5sum -c clean). Manifest diff vs 7f333b2 contains only the intended changes listed above.

## Tests (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR)

`cargo test -p fo3_gamebryo_core -p fo3_physics -p fo3_ui -p fo3_esm -p fo3_script -p fo3_combat --lib`:
**2,061 passed / 1 failed of 2,062** (combat 150, esm 361, gamebryo 1014, physics 42,
script 43, ui 451+1 failed). All 10 DL-S4 test functions pass, including the 6 extended
manifest tests.

The 1 failure is **pre-existing and outside this slice**: `hk_string_ptr::tests::assign_returns_the_holder_itself`
(fo3_ui, file untouched by this lane). It asserts exact pointer equality for a value whose
documented read masks the low flag bit (the sibling test directly above asserts the masked
comparison); it passes only when the `b"abc\0"` literal lands at an even address. Verified:
the test passes on the base commit 7f333b2's binary layout and fails with the added tables
shifting the literal to an odd address (left 0x…a6 = masked, right 0x…a7 = raw). Recommended
follow-up (not done here, out of slice scope): change that assertion to compare against
`text.as_ptr() as usize & !1`, matching the module's documented semantics.

`cargo check --all-targets` on the 6 crates: **0 warnings in all touched files**
(canon_layouts.rs ×6; pre-existing warnings in untouched files left as-is).
