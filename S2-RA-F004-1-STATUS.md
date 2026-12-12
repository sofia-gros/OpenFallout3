# S2-RA-F004-1 status — re-audit FIRST HALF f004_0 (ledger-S038, 422 rows)

Lane: S2-RA-F004-1. VM-side only. No PC builds/tests, no ledger flips, no pushes.
Scope: commit a83ed73 (port/s2-w02, A:\Project\openfo3-s2-w02), crates/fo3_ui/src/registered_float_settings.rs,
FIRST 211 entries of ALL_FLOAT_SETTINGS (file order). Sibling lane owns entries 212–422 — not touched.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-f004-1/ (audit_ra.py, audit_ctor.py, audit_results.json, run.log, ctor.log)
Started 2026-12-05 07:52 JST, finished 2026-12-05 JST. No tool result was flagged during this lane.

## Code acquisition
- PC git archive of a83ed73 (single tar, only the target file) → scp with inline quoted options →
  SHA-256 e9df002d3c3cf594624271f57bfebe79d20eadee1d7903e250115922a971aca0 identical both sides. Extracted after transfer completed.

## Method (Improvement #8, exe arbitrates)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5, PE sections parsed from header.
- For EACH of the 211 rows, capstone independently re-disassembled the 37-byte initializer at the init VA
  (fld [value_VA]; push ecx; fstp [esp]; push name_VA; mov ecx, object_VA; call ctor; push thunk_VA; call atexit; pop ecx; ret — 10 insns, 37 bytes),
  re-read the name C-string at name_VA and the f32 bits at value_VA (.data zero-fill tail → 0x00000000),
  and compared exe vs parameter table vs port static (name, value bits, object VA from doc comment, registry kind)
  and the port initialize_* fn (doc init VA + referenced static). PASS only if all elements agree in all three sources.

## Per-row result: PASS 211 / 211, NOT-PASS 0
- PASS rows, compactly: slice indices 0–210, init VAs 0x00c85a20 – 0x00ceabd0 (single contiguous range, no gaps in verdict),
  first row fLODBoundRadiusMult:LOD (init 0x00c85a20), last row fTabKnobMaxPosition:Pipboy (init 0x00ceabd0).
  Full per-row record: step2-scratch-ra-f004-1/audit_results.json (211 PASS entries).
- NOT-PASS rows: none. No disagreeing element in any row (name, value bits, object VA, ctor/registry kind, init VA, name VA, value VA, thunk VA all agreed exe = table = port).
- Kind mix in this half: registered_base 189, listener_base 13, blend_setting 9, native_setting 0 (no native rows in first half).
- ALL_FLOAT_SETTINGS[:211] name sequence == parameter-table rows 0–210 name sequence, exactly.
- The 6 zero-fill-tail values in this half (fLightLODStartFade:Display, fShadowLODStartFade:Display, fSpecularLODStartFade:Display,
  fGrassStartFadeDistance:Grass, fBlockLoadDistanceLow:TerrainManager, fTreeLoadDistance:TerrainManager) read as 0x00000000 in the exe and match table+port.

## FLIP-READY list (this half)
- All 211 rows, slice indices 0–210, init VAs 0x00c85a20–0x00ceabd0, are flip-ready. No exclusions, no caveats per row.

## Family-model judgement (kinds present in this half re-verified from exe ctor bytes)
- All three ctors present in this half re-disassembled at 165 bytes each and CONFIRMED identical in shape, differing only in their three constants:
  - 0x00430ff0 registered_base: obj vtable 0x00db8684 (`mov [esi],0xdb8684`), cached slot 0x0116d6f4, registry vtable 0x00db84ec (`mov [eax],0xdb84ec`).
  - 0x0043b950 listener_base: obj vtable 0x00db8fd0, cached slot 0x0117957c, registry vtable 0x00db8d44.
  - 0x00575370 blend_setting: obj vtable 0x00de7728, cached slot 0x01072b18, registry vtable 0x00de76f4.
  - (native_setting ctor 0x004913e0 has no rows in this half — not re-verified here; sibling lane's half contains it.)
- Object layout CONFIRMED in all three: `fstp dword [esi+4]` (value), `mov [esi+8], eax` (name pointer arg), `mov [esi], vtable` (+0).
- Lazy creation CONFIRMED: cached slot null-checked (`mov ecx,[slot]; cmp ecx,0; jne register`); on null, `push 0x114; mov ecx,0x1090a78; call 0x86b930`,
  returned collection gets byte +4 = 0, dwords +0x108/+0x10c/+0x110 = 0, [eax] = family registry vtable, pointer stored back to the family's own slot.
- Register CONFIRMED: `mov edx,[ecx]; mov eax,[edx+4]; push esi(this); call eax` — registry vtable slot +4.
- Atexit thunks spot-verified (one per kind in half): `mov ecx, object_VA; jmp <family dtor>` — form matches.
- Port model expresses this faithfully: four DISTINCT FloatSettingRegistry instances (one Mutex<Option<…>> static per kind, lazily created by ensure_*),
  register_float_setting routes by kind to that kind's registry register() (the slot-+4 Register abstraction), exit-cleanup runner mirrors the atexit thunks,
  RegisteredFloatSetting carries value_bits + full name + kind (vtable itself is represented by the kind discriminant rather than a stored pointer — a faithful Rust-side expression of the +0/+4/+8 layout, whose doc comment states the canon layout). No conflation with the F3BLK-CA SettingCollection.

## Naming / tests
- Decompiler-identifier grep on the committed module (FUN_/DAT_/Cls_/GlobalObjectO2/param_N/local_hex): 0 hits.
- Module tests assert canon-derived values only: census counts (422 total; 393/13/9/7 per kind — canon ctor census),
  spot bits (FLODBOUNDRADIUSMULT_LOD = 3.0, FLODFADEOUTPERCENT_LOD bits 0x3f666666 — both re-verified against the exe in this audit, rows 0–1),
  registration routing counts (393/13/9/7, then cleanup to 0). No port-derived expectation found. (Tests assert family-global totals, which span both halves; values themselves are canon.)

## Counts
- Audited 211, PASS 211, NOT-PASS 0, flip-ready 211.
DONE 2026-12-05.
