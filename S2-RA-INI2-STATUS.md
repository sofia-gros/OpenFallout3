# S2-RA-INI2 STATUS — independent re-audit of INI2 (commit 8cd9ea5) — COMPLETE

## OVERALL VERDICT: PASS — 107/107 implemented rows PASS; blocked row correctly excluded.

## Method (all re-derived by this lane, nothing taken from PREP/impl claims)
- Exe: p12-3-scratch/Fallout3.exe, md5 cca1519163124089e768cfe336c416a5 ✓ self-verified.
- Committed file fetched read-only from PC worktree A:\Project\openfo3-s2-w120 @8cd9ea5
  (git show + scp, inline quoted options, explicit path only): SHA-256
  15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477 ✓ = impl record.
  Copy: step2-scratch-ra-ini2/setting_collection.rs (25,758 lines).
- Own disassembly (capstone, PE parsed by hand) of every row body + every ctor body;
  own parser of the model's INI2 statics/init-fns. Script + raw results:
  step2-scratch-ra-ini2/audit.py, audit_results.json, row_table.md.
- PC test reproduction: NOT reproduced by this lane (per brief — impl ran on PC,
  CK re-verifies the snapshot). VM-side standalone rustc --test compile of the
  committed file was run instead (see Test adequacy).

## Binary facts independently established
- All 108 scope bodies are exactly: push VALUE; push NAME_PTR; mov ecx, OBJECT;
  call CTOR; push THUNK; call 0xc00d1f (_atexit); pop ecx; ret — instruction order
  confirmed per row. 108 distinct objects, 108 distinct thunks, 107 distinct names + 1 NULL.
- Ctor split (each ctor body disassembled by me): 0x43b7f0 ×103 (vtable store 0xdb8684),
  0x43b8a0 ×1 (byte store at +4, vtable 0xdb8684 — byte store confirmed in ctor body),
  0x491570 ×1 (vtable 0xdb8fd0), 0x6ed270 ×1 (vtable 0xe113bc), 0x6f00a0 ×1 (vtable
  0xdc1824), 0x7fbb00 ×1 = blocked row only.
- Variant rows verified individually:
  - S052:2 0x00c866b0 bFileGoneMessage:TestAllCells: push 1; name@0xdba9f4; obj 0x106ce58;
    ctor 0x43b8a0; thunk 0xd86f90 → model new_byte(1) ✓ width 1 ✓ vtable std ✓
  - G041:379 0x00d83af0 iMaxAnisotropy:Display: push 8; obj 0x116f2dc; ctor 0x491570
    (vt 0xdb8fd0); thunk 0xd99750 → model new_with_class(8, …, 0xdb8fd0) ✓
  - S028:398 0x00cf4f80 sBasePath: value ptr 0xe11110 → string ".\\" (bytes read from
    exe); obj 0x107a374; ctor 0x6ed270 (vt 0xe113bc); thunk 0xd973b0 →
    model new_string_with_class(".\\\\", …, 0xe113bc) ✓
  - S028:449 0x00cf8ba0 iDifficulty:GamePlay: push 2; obj 0x107bbc4; ctor 0x6f00a0
    (vt 0xdc1824); thunk 0xd979e0 → model new_with_class(2, …, 0xdc1824) ✓
- Blocked row 0x00cf9440 (S028:459) independently re-traced: push 8; push 0 (NULL name);
  mov ecx, 0x107bd18; call 0x7fbb00; push 0xd97950; call _atexit. CONFIRMED not a
  GameSetting ctor row and CONFIRMED absent from the model (no init fn, no static).
- Slice runners initialize_ini2_{a,b,c,d}_settings call their rows in strictly
  ascending binary-VA order (20/73/10/4) ✓.

## Test adequacy
- 216 INI2 tests present (107×2 per-row + ini2_variant_class_identities_are_distinct
  + ini2_slice_arrays_carry_all_rows_in_address_order) = impl record's +216 ✓.
  Expectations are independent literals in the test bodies (name string, value bits,
  default_string, class_vtable, value_width_bytes asserted against literals).
- VM standalone compile of the committed file (rustc 1.99.1 --test, std-only file):
  full file 377/377 tests pass, INI2 subset 216/216 pass.
- Real mutations run on scratch copies (both caught):
  1. VALUE mutation (iConcentricLengthMaxEasy 0xc8→0xc9 in the static): its
     carries_traced_name_and_default test FAILED as required.
  2. NAME-SWAP mutation (iSweetSpotLengthMinEasy ↔ iSweetSpotLengthMinAverage name
     strings swapped in the statics): 4 tests FAILED as required.
- Caveats (modelling scope, precedent seam — NOT per-row failures):
  (a) The model carries no per-row OBJECT address and no per-row atexit THUNK VA;
      rows are anchored by the initializer VA in each init fn's doc comment (all 107
      doc VAs verified == binary VAs — that is the key the audit compared on) and the
      atexit step is modelled as register_setting_exit_cleanup(setting). A wrong
      object address / thunk VA therefore cannot be caught by any test — there is
      nothing in the code to be wrong. Same seam as the landed INI precedent.
  (b) Per-row registers_for_lookup tests call collection.register directly, not the
      initialize_setting_* fns, so the ensure→register→exit-cleanup path is covered
      only by the shared machinery tests, not per INI2 row.
  (c) ini2_slice_arrays_carry_all_rows_in_address_order asserts only the four array
      lengths (20/73/10/4), despite its name.

## Warnings
- Impl record: 0 warnings in the touched file. My own standalone rustc compile of
  the committed file: 0 warnings. AGREES.

## Per-row verdict table (107 implemented rows; key = ledger, line, VA)
Columns: object VA and thunk VA are the binary-traced values (see caveat (a));
value = exact bits (int) or exact string bytes read from the exe (string).

| ledger | line | VA | object | name | value | ctor (vtable) | thunk | verdict |
|---|---|---|---|---|---|---|---|---|
| S052 | 2 | 0x00c866b0 | 0x0106ce58 | bFileGoneMessage:TestAllCells | 0x1 | 0x43b8a0 (vt 0xdb8684) | 0xd86f90 | PASS |
| G041 | 328 | 0x00c8ef20 | 0x0106fe94 | uNearWaterPoints:Water | 0x8 | 0x43b7f0 (vt 0xdb8684) | 0xd88d50 | PASS |
| G041 | 330 | 0x00cd5bc0 | 0x01073320 | iSweetSpotLengthMinVeryEasy | 0x190 | 0x43b7f0 (vt 0xdb8684) | 0xd90ae0 | PASS |
| S027 | 1171 | 0x00cd5be0 | 0x010732fc | iSweetSpotLengthMinEasy | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90af0 | PASS |
| S027 | 268 | 0x00cd5c00 | 0x010732cc | iSweetSpotLengthMinAverage | 0x64 | 0x43b7f0 (vt 0xdb8684) | 0xd90b00 | PASS |
| S027 | 275 | 0x00cd5c20 | 0x01073314 | iSweetSpotLengthMinHard | 0x32 | 0x43b7f0 (vt 0xdb8684) | 0xd90b10 | PASS |
| S027 | 537 | 0x00cd5c40 | 0x010732c0 | iSweetSpotLengthMinVeryHard | 0x19 | 0x43b7f0 (vt 0xdb8684) | 0xd90b20 | PASS |
| G041 | 331 | 0x00cd5c60 | 0x01073338 | iSweetSpotLengthMaxVeryEasy | 0x190 | 0x43b7f0 (vt 0xdb8684) | 0xd90b30 | PASS |
| S027 | 461 | 0x00cd5c80 | 0x010732a8 | iSweetSpotLengthMaxEasy | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90b40 | PASS |
| S027 | 1085 | 0x00cd5ca0 | 0x01073344 | iSweetSpotLengthMaxAverage | 0x64 | 0x43b7f0 (vt 0xdb8684) | 0xd90b50 | PASS |
| S027 | 670 | 0x00cd5cc0 | 0x01073350 | iSweetSpotLengthMaxHard | 0x32 | 0x43b7f0 (vt 0xdb8684) | 0xd90b60 | PASS |
| S027 | 970 | 0x00cd5ce0 | 0x0107329c | iSweetSpotLengthMaxVeryHard | 0x19 | 0x43b7f0 (vt 0xdb8684) | 0xd90b70 | PASS |
| S027 | 298 | 0x00cd5d00 | 0x010732b4 | iConcentricLengthMinVeryEasy | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90b80 | PASS |
| S027 | 394 | 0x00cd5d20 | 0x010732e4 | iConcentricLengthMinEasy | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90b90 | PASS |
| S027 | 655 | 0x00cd5d40 | 0x01073278 | iConcentricLengthMinAverage | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90ba0 | PASS |
| S027 | 783 | 0x00cd5d60 | 0x01073260 | iConcentricLengthMinHard | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90bb0 | PASS |
| S027 | 986 | 0x00cd5d80 | 0x0107335c | iConcentricLengthMinVeryHard | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90bc0 | PASS |
| S027 | 654 | 0x00cd5da0 | 0x0107326c | iConcentricLengthMaxVeryEasy | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90bd0 | PASS |
| S027 | 181 | 0x00cd5dc0 | 0x010732f0 | iConcentricLengthMaxEasy | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90be0 | PASS |
| S027 | 976 | 0x00cd5de0 | 0x0107332c | iConcentricLengthMaxAverage | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90bf0 | PASS |
| S027 | 264 | 0x00cd5e00 | 0x01073284 | iConcentricLengthMaxHard | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90c00 | PASS |
| S027 | 577 | 0x00cd5e20 | 0x01073308 | iConcentricLengthMaxVeryHard | 0xc8 | 0x43b7f0 (vt 0xdb8684) | 0xd90c10 | PASS |
| S027 | 342 | 0x00cdf480 | 0x01073a14 | uiFaceGenMaxEGMDataSize:General | 0x4000000 | 0x43b7f0 (vt 0xdb8684) | 0xd94910 | PASS |
| S027 | 11 | 0x00cdf4a0 | 0x01073b0c | uiFaceGenMaxEGTDataSize:General | 0x4000000 | 0x43b7f0 (vt 0xdb8684) | 0xd94920 | PASS |
| G041 | 332 | 0x00cdf4c0 | 0x01073a68 | uiEGTClampSize:General | 0x1e | 0x43b7f0 (vt 0xdb8684) | 0xd94930 | PASS |
| S028 | 2 | 0x00ce0020 | 0x01073cf8 | iCanopyShadowScale:SpeedTree | 0x200 | 0x43b7f0 (vt 0xdb8684) | 0xd94a20 | PASS |
| S028 | 147 | 0x00ce61f0 | 0x010758f8 | uTerrainTextureFadeTime:TerrainManager | 0x3e8 | 0x43b7f0 (vt 0xdb8684) | 0xd956e0 | PASS |
| S028 | 152 | 0x00ce69e0 | 0x01075bdc | iXenonMenuStickDeadZone:Controls | 0x4e20 | 0x43b7f0 (vt 0xdb8684) | 0xd95820 | PASS |
| S028 | 153 | 0x00ce6c50 | 0x01075c50 | iSafeZoneX:Interface | 0xf | 0x43b7f0 (vt 0xdb8684) | 0xd95900 | PASS |
| S028 | 154 | 0x00ce6c70 | 0x01075c68 | iSafeZoneY:Interface | 0xf | 0x43b7f0 (vt 0xdb8684) | 0xd95910 | PASS |
| S028 | 155 | 0x00ce6c90 | 0x01075c74 | iSafeZoneXWide:Interface | 0xf | 0x43b7f0 (vt 0xdb8684) | 0xd95920 | PASS |
| S028 | 156 | 0x00ce6cb0 | 0x01075c38 | iSafeZoneYWide:Interface | 0xf | 0x43b7f0 (vt 0xdb8684) | 0xd95930 | PASS |
| S028 | 159 | 0x00ce6eb0 | 0x01075d1c | iConsoleHistorySize:Menu | 0x32 | 0x43b7f0 (vt 0xdb8684) | 0xd959a0 | PASS |
| S028 | 160 | 0x00ce6ed0 | 0x01075d28 | iConsoleVisibleLines:Menu | 0xf | 0x43b7f0 (vt 0xdb8684) | 0xd959b0 | PASS |
| S028 | 161 | 0x00ce6ef0 | 0x01075d54 | iConsoleFont:Menu | 0x2 | 0x43b7f0 (vt 0xdb8684) | 0xd959c0 | PASS |
| G041 | 333 | 0x00ce6f10 | 0x01075d60 | iConsoleTextXPos:Menu | 0x1e | 0x43b7f0 (vt 0xdb8684) | 0xd959d0 | PASS |
| S028 | 162 | 0x00ce6f30 | 0x01075d34 | iConsoleTextYPos:Menu | 0x3ac | 0x43b7f0 (vt 0xdb8684) | 0xd959e0 | PASS |
| S028 | 163 | 0x00ce6f50 | 0x01075d44 | iConsoleLineSpacing:Menu | 0x23 | 0x43b7f0 (vt 0xdb8684) | 0xd959f0 | PASS |
| S028 | 181 | 0x00ce87a0 | 0x010769e0 | sTitleMusic:Loading | 'MainTitle' | 0x43b7f0 (vt 0xdb8684) | 0xd95ba0 | PASS |
| S028 | 182 | 0x00ce87c0 | 0x01076a60 | sInitialSound:Loading | 'fx\\ui\\loadscreen\\initial\\ui_loadscreen_initial.wav' | 0x43b7f0 (vt 0xdb8684) | 0xd95bb0 | PASS |
| S028 | 183 | 0x00ce8800 | 0x01076a10 | iMaxScreens_MainMenu:Loading | 0x14 | 0x43b7f0 (vt 0xdb8684) | 0xd95bd0 | PASS |
| S028 | 203 | 0x00ce9bb0 | 0x01077188 | sCharGenQuest:General | '00014E85' | 0x43b7f0 (vt 0xdb8684) | 0xd95f60 | PASS |
| S028 | 223 | 0x00ceb320 | 0x01077818 | iDistortMaxInterval:InterfaceFX | 0x1194 | 0x43b7f0 (vt 0xdb8684) | 0xd96540 | PASS |
| S028 | 224 | 0x00ceb340 | 0x01077704 | sScanlineTexture:InterfaceFX | 'Data\\Textures\\Pipboy3000\\PipboyScanlines.dds' | 0x43b7f0 (vt 0xdb8684) | 0xd96550 | PASS |
| S028 | 228 | 0x00cebb30 | 0x01077a50 | iDistortMaxInterval:VATS | 0x1194 | 0x43b7f0 (vt 0xdb8684) | 0xd966f0 | PASS |
| S028 | 229 | 0x00cebd90 | 0x01077a38 | sScanlineTexture:VATS | 'Data\\Textures\\Pipboy3000\\PipboyScanlines.dds' | 0x43b7f0 (vt 0xdb8684) | 0xd967c0 | PASS |
| S028 | 317 | 0x00cf1a10 | 0x0107912c | iMusicTransitionInMS:Audio | 0x3e8 | 0x43b7f0 (vt 0xdb8684) | 0xd96870 | PASS |
| S028 | 319 | 0x00cf1c20 | 0x0107934c | iRadioUpdateInterval:Audio | 0x4b | 0x43b7f0 (vt 0xdb8684) | 0xd968f0 | PASS |
| S028 | 320 | 0x00cf1c40 | 0x0107938c | iRadioStationTimeout:Audio | 0x3e8 | 0x43b7f0 (vt 0xdb8684) | 0xd96900 | PASS |
| S028 | 327 | 0x00cf1f40 | 0x01079608 | iCollisionSoundTimeDelta:Audio | 0x14d | 0x43b7f0 (vt 0xdb8684) | 0xd96970 | PASS |
| S028 | 328 | 0x00cf2350 | 0x010796a8 | iMaxImpactSoundCount:Audio | 0x20 | 0x43b7f0 (vt 0xdb8684) | 0xd96ad0 | PASS |
| S028 | 337 | 0x00cf3280 | 0x01079b20 | sSaveGameSafeMarkerID:SaveGame | '32D4' | 0x43b7f0 (vt 0xdb8684) | 0xd96b10 | PASS |
| S028 | 344 | 0x00cf3ee0 | 0x01079ef4 | sIntroSequence:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd96b90 | PASS |
| S028 | 345 | 0x00cf3f00 | 0x01079f04 | sMainMenuMovieIntro:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd96ba0 | PASS |
| S028 | 346 | 0x00cf3f20 | 0x01079ee4 | sIntroMovie:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd96bb0 | PASS |
| S028 | 368 | 0x00cf4600 | 0x0107a4ec | sEssentialFileCacheList:General | 'Data\\Fallout3.esm, Data\\Fallout - Misc.bsa, Data\\Fallout - Sound.bsa, Data\\final_master_xml.dat, Data\\Shaders\\shaderpackage.sdp, Data\\Music\\Battle\\*, Data\\Music\\Battle\\Finale\\*, Data\\Music\\Base\\*, Data\\Music\\Dungeon\\*, Data\\Music\\Endgame\\*, Data\\Music\\Explore\\*, Data\\Music\\Public\\*, Data\\Music\\Special\\*, Data\\Music\\Tension\\*, Data\\Music\\TranquilityLane\\*' | 0x43b7f0 (vt 0xdb8684) | 0xd96fa0 | PASS |
| S028 | 369 | 0x00cf4620 | 0x0107a3b0 | sUnessentialFileCacheList:General | 'Data\\Fallout - Meshes.bsa, Data\\Fallout - Textures.bsa' | 0x43b7f0 (vt 0xdb8684) | 0xd96fb0 | PASS |
| S028 | 370 | 0x00cf4640 | 0x0107a23c | sArchiveList:Archive | 'Fallout - Textures.bsa, Fallout - Meshes.bsa, Oblivion - Voices1.bsa' | 0x43b7f0 (vt 0xdb8684) | 0xd96fc0 | PASS |
| S028 | 371 | 0x00cf4660 | 0x0107a294 | sTestFile1:General | 'FALLOUT3.ESM' | 0x43b7f0 (vt 0xdb8684) | 0xd96fd0 | PASS |
| S028 | 372 | 0x00cf4680 | 0x0107a230 | sTestFile2:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd96fe0 | PASS |
| S028 | 373 | 0x00cf46a0 | 0x0107a380 | sTestFile3:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd96ff0 | PASS |
| S028 | 374 | 0x00cf46c0 | 0x0107a510 | sTestFile4:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97000 | PASS |
| S028 | 375 | 0x00cf46e0 | 0x0107a2d4 | sTestFile5:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97010 | PASS |
| S028 | 376 | 0x00cf4700 | 0x0107a480 | sTestFile6:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97020 | PASS |
| S028 | 377 | 0x00cf4720 | 0x0107a398 | sTestFile7:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97030 | PASS |
| S028 | 378 | 0x00cf4740 | 0x0107a4bc | sTestFile8:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97040 | PASS |
| S028 | 379 | 0x00cf4760 | 0x0107a134 | sTestFile9:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97050 | PASS |
| S028 | 380 | 0x00cf4780 | 0x0107a3c8 | sTestFile10:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97060 | PASS |
| S028 | 381 | 0x00cf47a0 | 0x0107a3dc | sStartingCell:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97070 | PASS |
| S028 | 382 | 0x00cf47e0 | 0x0107a1f0 | sStartingWorld:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd97090 | PASS |
| S028 | 383 | 0x00cf4800 | 0x0107a500 | sStartingCellX:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd970a0 | PASS |
| S028 | 384 | 0x00cf4820 | 0x0107a26c | sStartingCellY:General | '' | 0x43b7f0 (vt 0xdb8684) | 0xd970b0 | PASS |
| S028 | 385 | 0x00cf4940 | 0x0107a4a4 | sNif:CameraPath | 'Test\\CameraPath.nif' | 0x43b7f0 (vt 0xdb8684) | 0xd97140 | PASS |
| S028 | 386 | 0x00cf4960 | 0x0107a474 | iFPS:CameraPath | 0x3c | 0x43b7f0 (vt 0xdb8684) | 0xd97150 | PASS |
| S028 | 387 | 0x00cf4980 | 0x0107a1b4 | sDirectoryName:CameraPath | 'TestCameraPath' | 0x43b7f0 (vt 0xdb8684) | 0xd97160 | PASS |
| S028 | 388 | 0x00cf4cc0 | 0x0107a278 | sCopyProtectionTitle:CopyProtectionStrings | 'CD-ROM Drive Not Found' | 0x43b7f0 (vt 0xdb8684) | 0xd97290 | PASS |
| S028 | 389 | 0x00cf4ce0 | 0x0107a528 | sCopyProtectionMessage:CopyProtectionStrings | 'Unable to find a CD-ROM/DVD drive on this computer.' | 0x43b7f0 (vt 0xdb8684) | 0xd972a0 | PASS |
| S028 | 390 | 0x00cf4d00 | 0x0107a2a0 | sCopyProtectionTitle2:CopyProtectionStrings | 'Fallout Disc Not Found' | 0x43b7f0 (vt 0xdb8684) | 0xd972b0 | PASS |
| S028 | 391 | 0x00cf4d20 | 0x0107a260 | sCopyProtectionMessage2:CopyProtectionStrings | 'Insert the Fallout Disc.' | 0x43b7f0 (vt 0xdb8684) | 0xd972c0 | PASS |
| S028 | 393 | 0x00cf4df0 | 0x0107a308 | sInvalidationFile:Archive | 'ArchiveInvalidation.txt' | 0x43b7f0 (vt 0xdb8684) | 0xd97320 | PASS |
| S028 | 394 | 0x00cf4e50 | 0x0107a38c | sDebugText:Display | 'VATS' | 0x43b7f0 (vt 0xdb8684) | 0xd97350 | PASS |
| S028 | 395 | 0x00cf4e90 | 0x0107a254 | iDebugTextTopBottomOffset:Display | 0xa | 0x43b7f0 (vt 0xdb8684) | 0xd97370 | PASS |
| S028 | 396 | 0x00cf4eb0 | 0x0107a534 | iDebugTextLeftRightOffset:Display | 0xa | 0x43b7f0 (vt 0xdb8684) | 0xd97380 | PASS |
| S028 | 398 | 0x00cf4f80 | 0x0107a374 | sBasePath | '.\\' | 0x6ed270 (vt 0xe113bc) | 0xd973b0 | PASS |
| S028 | 410 | 0x00cf5920 | 0x0107a710 | sScreenShotBaseName:Display | 'ScreenShot' | 0x43b7f0 (vt 0xdb8684) | 0xd974d0 | PASS |
| S028 | 411 | 0x00cf59b0 | 0x0107a78c | iNumBitsForFullySeen:General | 0xf8 | 0x43b7f0 (vt 0xdb8684) | 0xd974f0 | PASS |
| S028 | 417 | 0x00cf6070 | 0x0107adcc | iDetectionPicks:GamePlay | 0x15 | 0x43b7f0 (vt 0xdb8684) | 0xd97640 | PASS |
| S028 | 418 | 0x00cf6090 | 0x0107acec | iDetectionHighNumPicks | 0x28 | 0x43b7f0 (vt 0xdb8684) | 0xd97650 | PASS |
| S028 | 424 | 0x00cf69c0 | 0x0107b028 | iAIThread1HWThread:General | 0x3 | 0x43b7f0 (vt 0xdb8684) | 0xd97770 | PASS |
| S028 | 448 | 0x00cf8b60 | 0x0107bc90 | iActorsDismemberedPerFrame:GamePlay | 0x2 | 0x43b7f0 (vt 0xdb8684) | 0xd979c0 | PASS |
| S028 | 449 | 0x00cf8ba0 | 0x0107bbc4 | iDifficulty:GamePlay | 0x2 | 0x6f00a0 (vt 0xdc1824) | 0xd979e0 | PASS |
| S028 | 450 | 0x00cf8be0 | 0x0107bc54 | sTrackProgressPath:GamePlay | '\\\\vault2\\Fallout\\LevelData\\' | 0x43b7f0 (vt 0xdb8684) | 0xd97a00 | PASS |
| S028 | 451 | 0x00cf8dd0 | 0x0107bca0 | iJoystickMoveFrontBack:Controls | 0x2 | 0x43b7f0 (vt 0xdb8684) | 0xd97ab0 | PASS |
| S028 | 452 | 0x00cf8e10 | 0x0107bd4c | iJoystickLookUpDown:Controls | 0x6 | 0x43b7f0 (vt 0xdb8684) | 0xd97ad0 | PASS |
| S028 | 453 | 0x00cf8e30 | 0x0107bad0 | iJoystickLookLeftRight:Controls | 0x3 | 0x43b7f0 (vt 0xdb8684) | 0xd97ae0 | PASS |
| S028 | 454 | 0x00cf91b0 | 0x0107bd0c | iHoursToSleep:General | 0x3 | 0x43b7f0 (vt 0xdb8684) | 0xd97c20 | PASS |
| S028 | 455 | 0x00cf92d0 | 0x0107bd00 | iXenonHorizLookAccel:Controls | 0x2 | 0x43b7f0 (vt 0xdb8684) | 0xd97c90 | PASS |
| S028 | 456 | 0x00cf92f0 | 0x0107bb24 | iXenonVertLookAccel:Controls | 0x2 | 0x43b7f0 (vt 0xdb8684) | 0xd97ca0 | PASS |
| S028 | 462 | 0x00cf97c0 | 0x0107c078 | iLowProcessingMilliseconds | 0x2 | 0x43b7f0 (vt 0xdb8684) | 0xd97cf0 | PASS |
| S028 | 522 | 0x00cffca0 | 0x0108ebcc | iPreloadSizeLimit:General | 0x1900000 | 0x43b7f0 (vt 0xdb8684) | 0xd98240 | PASS |
| S028 | 523 | 0x00cffcc0 | 0x0108ebd8 | iIntroSequencePriority:General | 0x3 | 0x43b7f0 (vt 0xdb8684) | 0xd98250 | PASS |
| G041 | 354 | 0x00d02030 | 0x010f2bcc | iMinNumSubSteps:HAVOK | 0x8 | 0x43b7f0 (vt 0xdb8684) | 0xd98960 | PASS |
| G041 | 355 | 0x00d02730 | 0x010f2e1c | iNumFramesFootEaseOut:FootIK | 0x1e | 0x43b7f0 (vt 0xdb8684) | 0xd98c30 | PASS |
| G041 | 356 | 0x00d02810 | 0x010f2e58 | uiFeedbackTimeout:RagdollFeedback | 0x5dc | 0x43b7f0 (vt 0xdb8684) | 0xd98c80 | PASS |
| G041 | 377 | 0x00d83a10 | 0x0116eef4 | iFadeNodeMinNearDistance:LOD | 0x190 | 0x43b7f0 (vt 0xdb8684) | 0xd99280 | PASS |
| G041 | 378 | 0x00d83a90 | 0x0116ef24 | iDistantLODGroupWidth:DistantLOD | 0x8 | 0x43b7f0 (vt 0xdb8684) | 0xd992c0 | PASS |
| G041 | 379 | 0x00d83af0 | 0x0116f2dc | iMaxAnisotropy:Display | 0x8 | 0x491570 (vt 0xdb8fd0) | 0xd99750 | PASS |
