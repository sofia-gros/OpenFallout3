# S2-GEN-F004-PREP status — family #2 prep (f004_0, ledger-S038, 422 rows, fo3_ui)

Lane: S2-GEN-F004-PREP. VM-side only. No ledger edits, no worktree edits, no PC work.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-f004/
Started/finished 2026-12-05 (JST). No tool result was flagged during this lane.

## VA space verdict: REAL-exe space (not twin-space)

- VM exe copy ~/workspace/openfallout3/playercam-work/Fallout3.exe: size 15,038,976,
  MD5 cca1519163124089e768cfe336c416a5 — identical to the MD5 recorded in the header
  of audit/rdata-f004_0-values.txt. PE imagebase 0x400000.
- Every ledger VA lands on the expected bytes in this exe: all 422 initializer
  bodies byte-decode to exactly their ledger parameters (verify_inits.py: 422/422),
  and all four ctor VAs hold the 165-byte ctor bodies bound in f3_decomp
  build/units.json. (Contrast family #1, where one ledger ctor VA did NOT hold
  its body in this exe; here nothing is displaced.)

## Structure findings (binary + f3_decomp, not ledger paraphrase)

- Initializer shape (all 422, byte-verified): `fld dword [value_VA]; push ecx;
  fstp [esp]; push name_VA; mov ecx, object_VA; call ctor; push thunk_VA;
  call atexit(IAT); pop ecx; ret` (37 bytes). So each row constructs the object
  at object_VA with (name_ptr, float_value) and registers a per-object exit
  destructor thunk (thunk = `mov ecx, object; jmp <family dtor>`, e.g. row 0's
  thunk 0x00d86c00 jumps to 0x0043109c, the dtor right after ctor 0x00430ff0).
- FOUR ctors, each 165 bytes, byte-identical except three constants — object
  vtable, cached registry-pointer slot, registry vtable:
  | ctor | rows | object vtable | registry slot | registry vtable | ledger class paraphrase |
  |---|---|---|---|---|---|
  | 0x00430ff0 | 393 | 0x00db8684 | 0x0116d6f4 | 0x00db84ec | RegisteredBase subclass |
  | 0x0043b950 | 13 | 0x00db8fd0 | 0x0117957c | 0x00db8d44 | ListenerBase subclass |
  | 0x00575370 | 9 | 0x00de7728 | 0x01072b18 | 0x00de76f4 | Setting (BlendSettingCollection) |
  | 0x004913e0 | 7 | 0x00dc1824 | 0x01179578 | 0x00dc17f8 | NativeSettings Setting |
- Object layout (all four ctors, from disassembly): 12 bytes —
  +0x00 vtable, +0x04 float value (fstps from arg 2), +0x08 name pointer
  (dword store of arg 1). Same field order as the F3BLK-CA Setting object.
- Registration mechanism: ctor stores vtable/value/name, then lazily creates
  its registry: if its cached slot is null, shared helper 0x0086b930 is called
  with ecx = 0x01090a78 (shared static descriptor) and arg 0x114; the returned
  0x114-byte (276) collection object gets byte +4 = 0 and dwords
  +0x108/+0x10c/+0x110 = 0 and the family registry vtable; the pointer is
  cached in the family's own slot; then the ctor calls registry vtable slot
  +4 (Register/Add) with `this`. Four DISTINCT collections (own slot, own
  vtable), NOT the F3BLK-CA SettingCollection and NOT each other.
- f3_decomp corroboration: src/f3twins/f004_0.cpp declares exactly these four
  ctor structs, all `__thiscall (const char*, float)`; units.json binds all
  four ctors at the ledger VAs with size 165. (units.json mangled symbols for
  0x00430ff0/0x0043b950 read `(int, float)` — the binary store at +8 is a raw
  dword and the call sites pass a name-string address, and the decomp header
  declares `const char*`; the draft follows the call-site/decomp-header
  reading: name pointer.)

## Parameter table

- Scratch: step2-scratch-gen-f004/f004_parameter_table.tsv (422 rows) via
  extract_f004.py — parameters re-read independently from the exe bytes
  (ledger traces used only for row/object/name/value/thunk VAs).
- EXTRACTED 422 / 422, EXCLUDED 0. Cross-check vs the prior extraction
  audit/rdata-f004_0-values.txt: 422/422 MATCH (row VA, ctor, object VA,
  name VA/string, value VA/bits).
- 422 unique names, 422 unique objects, no duplicates. 4 names carry no
  `:Section` suffix (fPC360ControllerMouseXMult, fPC360ControllerMouseYMult,
  fLowPerfCombatantVoiceDistance, fAvoidanceAvoidNodeCost).
- 6 values live in the .data zero-fill virtual tail and are exactly 0.0
  (all 0x0043b950 family): fLightLODStartFade:Display, fShadowLODStartFade:Display,
  fSpecularLODStartFade:Display, fGrassStartFadeDistance:Grass,
  fBlockLoadDistanceLow:TerrainManager, fTreeLoadDistance:TerrainManager.

## Draft

- Scratch: step2-scratch-gen-f004/registered_float_settings.rs (4,411 lines) via
  generate_draft.py. Model follows THIS family's canon, not the CA pattern:
  `RegisteredFloatSetting` (value_bits + full name + registry kind),
  `FloatSettingRegistryKind` (4 kinds), four separate lazily-created
  `FloatSettingRegistry` instances with register/remove/lookup, exit-cleanup
  runner mirroring the atexit thunks, 422 statics, per-kind slices
  (393/13/9/7), ALL_FLOAT_SETTINGS slice in initializer order, 422 per-row
  `initialize_*` functions with descriptive names (0 collisions), bulk
  `initialize_all_float_settings()`, and census/spot/registration tests.
- Decompiler-identifier grep (FUN_/DAT_/Cls_/GlobalObjectO2): 0 hits.
- NOT compiled (no rustc on VM) — first gate for the follow-up lane is a VM
  cargo check of the module dropped into fo3_ui.

## Recommended integration

- Crate/module: fo3_ui, new module `registered_float_settings.rs` beside the
  existing ini_registry.rs / the CA setting_collection.rs (do NOT merge into
  setting_collection.rs — different ctor/collection canonically). Suggested
  worktree: the same integration tree the F3BLK-CA slices land in
  (audit/port/port-main lineage), as one 422-row batch (single pattern,
  fully extracted — no need for 25-row slices), followed by the usual
  scoped VM cargo check + PC gate per standing rules.
- Follow-up lane must also decide the consumer wiring: canon registers these
  objects at static-init time; the port's flat INI_DEFAULTS table in
  ini_registry.rs currently carries string defaults for many of the same
  names (67 known canon-vs-port value DIFFERs are recorded in the ledger
  file-scope row) — reconciliation of those defaults is integration work,
  not part of this prep.
