# S2-INI-RECONCILE status — flat INI_DEFAULTS vs canon registered settings (F004 follow-on)

Lane: S2-INI-RECONCILE. PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05,
expected baseline HEAD 3b02e936e0eb6cb413c1876571c3069ab35f5e0e.
Scratch: ~/workspace/openfallout3/step2-scratch-ini-reconcile/
Started 2026-12-05 14:39 JST.

## Scope
- Correct ONLY flat-table default VALUES in crates/fo3_ui/src/ini_registry.rs (+ its tests)
  where they disagree with the canon-verified registered Setting objects.
- No changes to setting_collection.rs / registered objects. No ledger flips.
- Golden crates/fo3_ui/tests/golden_ini.tsv: DO NOT edit to match output; report interaction only.

## Stage 1 — source-of-the-67 investigation (IN PROGRESS)
- ledger-S038.tsv file-scope row (va "-", 422 pairs) READ. It records COUNTS ONLY:
  151 MATCH / 67 DIFFER / 172 REGISTRY-ONLY / 32 ABSENT, with only 4 named DIFFER examples:
  fDialogMaxDistance:Audio canon 50000.0 vs port '1800.00';
  fLightLODMaxStartFade:Display canon 1200.0 vs port '3500.0';
  fFilterDistortionGain:Audio canon -18.200000762939453 vs port '-7.5';
  fSunGlareSize:Weather canon 350.0 vs port '800.0000'.
  The row's port_trace DOES state the comparison method exactly:
  canon name split key:Section -> port (section,key); port value string parsed to
  float32 and compared bit-exactly to canon float32; 4 suffix-less names looked up
  by key across all port sections.
- The 67-item list is NOT enumerated as text in ledger-S038, S2-BATCH-F004-STATUS,
  S2-RA-F004-1/2-STATUS, or S2-GEN-F004-PREP-STATUS (checked).
- Canon side IS enumerable independently: step2-scratch-gen-f004/f004_parameter_table.tsv
  (422 rows, re-extracted from the real exe, MD5 cca1519163124089e768cfe336c416a5,
  cross-checked 422/422 vs audit/rdata-f004_0-values.txt; RA-F004-1/2 re-verified
  all 422 against exe + port registered_float_settings.rs, PASS 422/422).
- RESOLVED: recomputing the DIFFER set by the ledger's own stated method
  (canon parameter table vs w05 ini_registry.rs) reproduces the ledger counts
  EXACTLY: 151 MATCH / 67 DIFFER / 172 REGISTRY-ONLY / 32 ABSENT. The 67 list is
  therefore enumerable from the records (ledger method + exe-extracted canon table).
- w05 baseline VERIFIED on PC: HEAD 3b02e936e0eb6cb413c1876571c3069ab35f5e0e,
  branch port/s2-w05, clean tree.
- All 67 DIFFERs re-verified DIRECTLY against the exe (name C-string + f32 bits at
  the canon VAs, independent PE reader): 0 mismatches.
- Cross-check vs w05 setting_collection.rs (1,360 entries): NONE of the 422 canon
  names appear there (different family; names there carry no :Section suffix) —
  no F004-vs-registered-entry disagreement exists. The F004 registered objects
  themselves live on the w02 lineage (registered_float_settings.rs @ a83ed73,
  RA-F004-1/2 PASS 422/422 vs exe + parameter table).

## Stage 2 — implementation (DONE, VM-side staging)
- ini_registry_new.rs built in scratch: exactly the 67 flat values replaced with
  shortest-round-trip decimal renderings of the canon f32 bits; CRLF preserved.
- Post-patch recomputation: MATCH 218 (151+67) / DIFFER 0 / triples still 722.
- Added #[cfg(test)] mod tests in ini_registry.rs: one test asserting all 67
  (section,key) entries parse to the exact canon f32 bits (expected values from
  exe/parameter table, never from port values). No addresses / decompiler
  identifiers in added code (bit patterns are value data).
- Diff vs baseline: 67 value lines changed + test module appended. Nothing else.
- GOLDEN interaction: NONE expected. golden_real_data.rs's INI census compares
  the real Fallout_default.ini key count + count_referenced(doc), which depends
  on INI_REGISTRY (untouched) — not on INI_DEFAULTS values; INI_DEFAULTS count
  stays 722. The stale referenced=535 (vs canon 572) is pre-existing and untouched.
- Expected test count: baseline 151/0 + 1 new test = 152 passed / 0 failed.

## Stage 3 — PC deploy + build/test (IN PROGRESS)

## Stage 3 — PC deploy + build/test (DONE)

- Telemetry before build: RAM free 16.1 GB; GPU 44 C; A: 107.9 GB free; C: 30.9 GB free (both >= 30 GB floor). No cargo/rustc processes running (checked before build and again immediately before commit).
- cargo check -p fo3_ui: PASS (exit 0; only the 2 pre-existing fo3_esm warnings).
- cargo test -p fo3_ui: **152 passed / 0 failed** (lib 149 + golden_formulas 1 + golden_real_data 2 + doc 0) — matches the stated expectation (baseline 151/0 + 1 new test). Golden INI census passed unchanged, as predicted (no golden interaction).
- CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-w05, cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- Deployed file SHA-256 d3c1d7dfb6a4103a43bf3f3d6d270943c1156d104b9f076431e9de5cfdbe9b24 identical VM/PC.
- COMMIT (local only, no push): **f87ebb84f55f4806cd1ef154eee1dfbb852d6f94** on port/s2-w05, parent 3b02e936e0eb6cb413c1876571c3069ab35f5e0e, 1 file changed (crates/fo3_ui/src/ini_registry.rs), tree clean after commit.
- No ledger flips. No changes to setting_collection.rs or any registered object.

## Corrected entries (67) — name | old flat value -> canon value (canon f32 bits)

- fLODBoundRadiusMult:LOD | '10' -> '3.0' (bits 0x40400000)
- fLODFadeOutPercent:LOD | '0.6000' -> '0.9' (bits 0x3f666666)
- fDistanceMultiplier:LOD | '1' -> '1.2' (bits 0x3f99999a)
- fFadeOutTime:LOD | '2.0' -> '1.2' (bits 0x3f99999a)
- fLODFadeOutMultActors:LOD | '6' -> '2.5' (bits 0x40200000)
- fAlphaAddInterior:BlurShader | '0.7000' -> '0.5' (bits 0x3f000000)
- fBlurRadius:BlurShaderHDR | '7.0000' -> '4.0' (bits 0x40800000)
- fBrightClamp:BlurShaderHDR | '0.2250' -> '0.35' (bits 0x3eb33333)
- fBrightScale:BlurShaderHDR | '2.2500' -> '1.5' (bits 0x3fc00000)
- fSunlightDimmer:BlurShaderHDR | '1.5000' -> '1.3' (bits 0x3fa66666)
- fEyeAdaptSpeed:BlurShaderHDR | '0.5000' -> '0.7' (bits 0x3f333333)
- fTreeDimmer:BlurShaderHDR | '1.0000' -> '1.2' (bits 0x3f99999a)
- fGrassDimmer:BlurShaderHDR | '1.5000' -> '1.3' (bits 0x3fa66666)
- fTargetLUM:BlurShaderHDR | '1.0000' -> '1.2' (bits 0x3f99999a)
- fLightLODMaxStartFade:Display | '3500.0' -> '1200.0' (bits 0x44960000)
- fShadowLODMaxStartFade:Display | '1000.0' -> '300.0' (bits 0x43960000)
- fSpecularLODMaxStartFade:Display | '2000.0' -> '600.0' (bits 0x44160000)
- fEyeEnvMapLOD1:Display | '500.0000' -> '45.0' (bits 0x42340000)
- fEyeEnvMapLOD2:Display | '800.0000' -> '65.0' (bits 0x42820000)
- fTexturePctThreshold:Grass | '0.0000' -> '0.3' (bits 0x3e99999a)
- fGrassMinStartFadeDistance:Grass | '0.0' -> '400.0' (bits 0x43c80000)
- fMinSoundVel:Audio | '90.0000' -> '10.0' (bits 0x41200000)
- fSunBaseSize:Weather | '750.0000' -> '250.0' (bits 0x437a0000)
- fSunGlareSize:Weather | '800.0000' -> '350.0' (bits 0x43af0000)
- fMenuBackgroundOpacity:Interface | '0.76' -> '0.8' (bits 0x3f4ccccd)
- fTalkingDistance:LOD | '1000.0000' -> '2000.0' (bits 0x44fa0000)
- fHighBlockLoadDistanceLow:TerrainManager | '50000.0' -> '75000.0' (bits 0x47927c00)
- fCreditsScrollSpeed:Menu | '40.0000' -> '55.0' (bits 0x425c0000)
- fRSMFaceSliderDefaultMin:Interface | '-3.5' -> '-5.0' (bits 0xc0a00000)
- fRSMFaceSliderDefaultMax:Interface | '3.5' -> '5.0' (bits 0x40a00000)
- fActorLODDefault:LOD | '5' -> '6.5' (bits 0x40d00000)
- fBlurIntensityHUD:InterfaceFX | '1.2000' -> '1.5' (bits 0x3fc00000)
- fBlurRadiusMenus:InterfaceFX | '0.3000' -> '2.0' (bits 0x40000000)
- fBlurRadiusPipboy:Pipboy | '3.5' -> '2.0' (bits 0x40000000)
- fDefaultBurstIntensity:InterfaceFX | '2' -> '3.0' (bits 0x40400000)
- fMiniBurstDuration:InterfaceFX | '200' -> '150.0' (bits 0x43160000)
- fMiniBurstIntensity:InterfaceFX | '1.5' -> '2.0' (bits 0x40000000)
- fPulseBrightenIntensity:InterfaceFX | '0.25' -> '0.1' (bits 0x3dcccccd)
- fPulseRadiusIntensity:InterfaceFX | '0.5' -> '0.02' (bits 0x3ca3d70a)
- fPulseRate:InterfaceFX | '0.0006' -> '0.00025' (bits 0x3983126f)
- fVertHoldChance:InterfaceFX | '0.08' -> '0.05' (bits 0x3d4ccccd)
- fScreenLightBaseIntensity:InterfaceFX | '0.6' -> '0.3' (bits 0x3e99999a)
- fScreenLightRadius:InterfaceFX | '6' -> '32.0' (bits 0x42000000)
- fRaceSexMenuVPos:RenderedTerminal | '-0.6' -> '0.38' (bits 0x3ec28f5c)
- fRaceSexMenuZoom:RenderedTerminal | '70.0' -> '92.0' (bits 0x42b80000)
- fRenderedTerminalZoom:RenderedTerminal | '36' -> '20.0' (bits 0x41a00000)
- fScreenLightBaseIntensity:RenderedTerminal | '1.2' -> '0.3' (bits 0x3e99999a)
- fScreenLightRadius:RenderedTerminal | '80' -> '32.0' (bits 0x42000000)
- fASFadeOutTime:Audio | '10.0' -> '5.0' (bits 0x40a00000)
- fRegionLoopFadeInTime:Audio | '5.0' -> '0.6' (bits 0x3f19999a)
- fCollisionSoundHeavyThreshold:Audio | '60.0' -> '100.0' (bits 0x42c80000)
- fPlayerFootVolume:Audio | '0.6500' -> '0.9' (bits 0x3f666666)
- fMenuBGBlurRadius:Interface | '2.0000' -> '0.01' (bits 0x3c23d70a)
- fMaxTime:HAVOK | '0.016' -> '0.016666668' (bits 0x3c888889)
- fOnOffGain:FootIK | '0.5' -> '0.01' (bits 0x3c23d70a)
- fGroundAscendingGain:FootIK | '0.4' -> '0.35' (bits 0x3eb33333)
- fGroundDescendingGain:FootIK | '0.4' -> '0.3' (bits 0x3e99999a)
- fFootRaisedGain:FootIK | '0.9000' -> '0.2' (bits 0x3e4ccccd)
- fRagdollFeedback:FootIK | '0.7' -> '0.9' (bits 0x3f666666)
- fNoLODFarDistanceMin:Display | '100.0000' -> '1700.0' (bits 0x44d48000)
- fDefault1stPersonFOV:Display | '55.0000' -> '75.0' (bits 0x42960000)
- fPipboy1stPersonFOV:Display | '47.0' -> '68.0' (bits 0x42880000)
- fLODMultTrees:LOD | '0.5000' -> '1.2' (bits 0x3f99999a)
- fDialogMinDistance:Audio | '125.00' -> '70.0' (bits 0x428c0000)
- fDialogMaxDistance:Audio | '1800.00' -> '50000.0' (bits 0x47435000)
- fDefaultMusicVolume:Audio | '0.3000' -> '0.4' (bits 0x3ecccccd)
- fFilterDistortionGain:Audio | '-7.5' -> '-18.2' (bits 0xc191999a)

## Reconciliation count
- Confirmed + corrected: 67 / 67. Not-reproduced: 0. Out-of-scope: 0.
- Remaining unreconciled within scope: none. (The 172 REGISTRY-ONLY and 32 ABSENT canon pairs from the same file-scope row carry no flat default to correct; per brief scope guard they are NOT findings this lane was asked to fix — adding defaults for them is a separate coordinator decision, noted here for visibility.)
- Golden_ini interaction finding: none. Harness compares real Fallout_default.ini counts via INI_REGISTRY (untouched); INI_DEFAULTS count unchanged at 722; golden tests passed.
DONE 2026-12-05.
