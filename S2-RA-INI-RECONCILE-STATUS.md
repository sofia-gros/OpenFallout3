# S2-RA-INI-RECONCILE status — READ-ONLY re-audit of S2-INI-RECONCILE commit f87ebb8

Lane: S2-RA-INI-RECONCILE (VM-side, read-only). No code changes, no ledger edits, no commits.
Target: commit f87ebb84f55f4806cd1ef154eee1dfbb852d6f94, PC A:\Project\openfo3-s2-w05 branch port/s2-w05, parent 3b02e936e0eb6cb413c1876571c3069ab35f5e0e.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-ini-reconcile/ (audit.py, audit_output.txt, ra_differ_parent.json, ra_diffpos.json, diff.txt, committed_raw.bin, parent_raw.bin)
Done: 2026-12-05.

## VERDICT: PASS — 67/67 rows, 0 defects

## Stage 1 — fetch + diff scope (PASS)
- Exe re-verified: MD5 cca1519163124089e768cfe336c416a5 (matches brief), size 15038976.
- Fetched both versions via ssh-pc.sh `git show`. Git-blob cross-proof EXACT: committed file blob eb732079f35786dd2c094ce44701452fb2f7c295 and parent blob 3c78ee7e2aa43f58b3c98a77ee858ea9f1e6b344 both equal the PC `git rev-parse <rev>:crates/fo3_ui/src/ini_registry.rs` values (SHA-256 LF-normalized committed 7779551c…, parent 736f73b4…).
- `git diff --name-only 3b02e93 f87ebb8` = crates/fo3_ui/src/ini_registry.rs ONLY (158 insertions / 67 deletions).
- Line diff classification: removed = exactly 67 lines, ALL INI_DEFAULTS triples; added = exactly 67 INI_DEFAULTS triple lines (same (section,key) set as the DIFFER set) + 91 lines = the new #[cfg(test)] mod tests appended at committed line 1774. NO other change.

## Stage 2 — method reproduction vs PARENT (CONFIRMED EXACTLY)
- My own PE reader: parsed ledger-S038 canon_trace VAs for all 422 f004_0 rows (422 parsed, 0 skipped), read name C-string + f32 bits directly from the exe at those VAs. Cross-check vs step2-scratch-gen-f004/f004_parameter_table.tsv: 0 mismatches (secondary only; primary is exe).
- Ledger method applied (canon name split key:Section -> port (section,key); port string parsed to f32, bit-exact compare; 4 suffix-less names by key across sections; REGISTRY-ONLY = in INI_REGISTRY but no default; ABSENT = in neither):
  PARENT: MATCH 151 / DIFFER 67 / REGISTRY-ONLY 172 / ABSENT 32 (sum 422) — reproduces ledger-S038 file-scope row EXACTLY.
  Parent tables: INI_DEFAULTS 722 triples (719 unique), INI_REGISTRY 1036 pairs.

## Stage 3 — per-row exe verification + post-patch recount (PASS 67/67)
- Each of the 67: committed decimal string parsed (f32) == exe f32 bits at the canon value VA, AND exe name C-string at name VA == setting name. 67 PASS / 0 FAIL.
- Post-patch whole-table recomputation (not sampled): MATCH 218 / DIFFER 0 / REGISTRY-ONLY 172 / ABSENT 32. INI_DEFAULTS still 722 triples.
- The 151 previously-MATCH entries: value lists byte-identical parent vs committed (0 changed). Positional defaults diff = exactly the 67 rows.

## Stage 4 — test module, scope guard, naming (PASS)
- Test module (reconciled_defaults_match_registered_settings): EXPECTED table of 67 (section,key,u32 bits); asserts INI_DEFAULTS entry parsed .to_bits() == EXPECTED bits, with assert_eq!(EXPECTED.len(),67). NOT a self-referential test: I verified all 67 EXPECTED bit constants == exe bits for those rows (0 mismatches), EXPECTED key set == DIFFER set, and none of the constants equals any canon name/value VA (they are f32 bit patterns, value data).
- Scope guard: git diff name-only = ini_registry.rs only; setting_collection.rs blob 181c3ead1459a05d65e04a327d05cb9fc6db5e55 IDENTICAL at parent and commit — untouched, no registered object changed.
- Naming grep over added lines: FUN_ 0, DAT_ 0, Cls_ 0, GlobalObjectO2 0, canon addresses 0 (only hex literals are the 67 f32 bit patterns above).

## Per-row results (67) — name | canon VAs + exe bits | parent -> committed
- PASS fLODBoundRadiusMult:LOD | nameVA 0xdb8854 valueVA 0xdb886c exe bits 0x40400000 | parent '10' -> committed '3.0' (parses to exe bits)
- PASS fLODFadeOutPercent:LOD | nameVA 0xdb8870 valueVA 0xdb8888 exe bits 0x3f666666 | parent '0.6000' -> committed '0.9' (parses to exe bits)
- PASS fDistanceMultiplier:LOD | nameVA 0xdb9208 valueVA 0xdb9220 exe bits 0x3f99999a | parent '1' -> committed '1.2' (parses to exe bits)
- PASS fFadeOutTime:LOD | nameVA 0xdb9268 valueVA 0xdb9220 exe bits 0x3f99999a | parent '2.0' -> committed '1.2' (parses to exe bits)
- PASS fLODFadeOutMultActors:LOD | nameVA 0xdb94f4 valueVA 0xdb9510 exe bits 0x40200000 | parent '6' -> committed '2.5' (parses to exe bits)
- PASS fAlphaAddInterior:BlurShader | nameVA 0xdc1bb0 valueVA 0xdbe1e0 exe bits 0x3f000000 | parent '0.7000' -> committed '0.5' (parses to exe bits)
- PASS fBlurRadius:BlurShaderHDR | nameVA 0xdc1e04 valueVA 0xdbe7bc exe bits 0x40800000 | parent '7.0000' -> committed '4.0' (parses to exe bits)
- PASS fBrightClamp:BlurShaderHDR | nameVA 0xdc1e20 valueVA 0xdc1e3c exe bits 0x3eb33333 | parent '0.2250' -> committed '0.35' (parses to exe bits)
- PASS fBrightScale:BlurShaderHDR | nameVA 0xdc1e40 valueVA 0xdc1e5c exe bits 0x3fc00000 | parent '2.2500' -> committed '1.5' (parses to exe bits)
- PASS fSunlightDimmer:BlurShaderHDR | nameVA 0xdc1ee0 valueVA 0xdc1f00 exe bits 0x3fa66666 | parent '1.5000' -> committed '1.3' (parses to exe bits)
- PASS fEyeAdaptSpeed:BlurShaderHDR | nameVA 0xdc1f04 valueVA 0xdb9254 exe bits 0x3f333333 | parent '0.5000' -> committed '0.7' (parses to exe bits)
- PASS fTreeDimmer:BlurShaderHDR | nameVA 0xdc1f44 valueVA 0xdb9220 exe bits 0x3f99999a | parent '1.0000' -> committed '1.2' (parses to exe bits)
- PASS fGrassDimmer:BlurShaderHDR | nameVA 0xdc1f60 valueVA 0xdc1f00 exe bits 0x3fa66666 | parent '1.5000' -> committed '1.3' (parses to exe bits)
- PASS fTargetLUM:BlurShaderHDR | nameVA 0xdc1f9c valueVA 0xdb9220 exe bits 0x3f99999a | parent '1.0000' -> committed '1.2' (parses to exe bits)
- PASS fLightLODMaxStartFade:Display | nameVA 0xdc2170 valueVA 0xdc2190 exe bits 0x44960000 | parent '3500.0' -> committed '1200.0' (parses to exe bits)
- PASS fShadowLODMaxStartFade:Display | nameVA 0xdc220c valueVA 0xdc222c exe bits 0x43960000 | parent '1000.0' -> committed '300.0' (parses to exe bits)
- PASS fSpecularLODMaxStartFade:Display | nameVA 0xdc22b8 valueVA 0xdb8d10 exe bits 0x44160000 | parent '2000.0' -> committed '600.0' (parses to exe bits)
- PASS fEyeEnvMapLOD1:Display | nameVA 0xdc230c valueVA 0xdc2324 exe bits 0x42340000 | parent '500.0000' -> committed '45.0' (parses to exe bits)
- PASS fEyeEnvMapLOD2:Display | nameVA 0xdc2328 valueVA 0xdc2340 exe bits 0x42820000 | parent '800.0000' -> committed '65.0' (parses to exe bits)
- PASS fTexturePctThreshold:Grass | nameVA 0xdccc98 valueVA 0xdb8b4c exe bits 0x3e99999a | parent '0.0000' -> committed '0.3' (parses to exe bits)
- PASS fGrassMinStartFadeDistance:Grass | nameVA 0xdcf5ac valueVA 0xdcf5d0 exe bits 0x43c80000 | parent '0.0' -> committed '400.0' (parses to exe bits)
- PASS fMinSoundVel:Audio | nameVA 0xde7114 valueVA 0xdb8ea4 exe bits 0x41200000 | parent '90.0000' -> committed '10.0' (parses to exe bits)
- PASS fSunBaseSize:Weather | nameVA 0xde80e0 valueVA 0xdc0a88 exe bits 0x437a0000 | parent '750.0000' -> committed '250.0' (parses to exe bits)
- PASS fSunGlareSize:Weather | nameVA 0xde80f8 valueVA 0xdca964 exe bits 0x43af0000 | parent '800.0000' -> committed '350.0' (parses to exe bits)
- PASS fMenuBackgroundOpacity:Interface | nameVA 0xdf40bc valueVA 0xde20b0 exe bits 0x3f4ccccd | parent '0.76' -> committed '0.8' (parses to exe bits)
- PASS fTalkingDistance:LOD | nameVA 0xdfc024 valueVA 0xdb4cd0 exe bits 0x44fa0000 | parent '1000.0000' -> committed '2000.0' (parses to exe bits)
- PASS fHighBlockLoadDistanceLow:TerrainManager | nameVA 0xe03174 valueVA 0xe031a0 exe bits 0x47927c00 | parent '50000.0' -> committed '75000.0' (parses to exe bits)
- PASS fCreditsScrollSpeed:Menu | nameVA 0xe04fa8 valueVA 0xdcd2ac exe bits 0x425c0000 | parent '40.0000' -> committed '55.0' (parses to exe bits)
- PASS fRSMFaceSliderDefaultMin:Interface | nameVA 0xe074a4 valueVA 0xe074c8 exe bits 0xc0a00000 | parent '-3.5' -> committed '-5.0' (parses to exe bits)
- PASS fRSMFaceSliderDefaultMax:Interface | nameVA 0xe074cc valueVA 0xdb954c exe bits 0x40a00000 | parent '3.5' -> committed '5.0' (parses to exe bits)
- PASS fActorLODDefault:LOD | nameVA 0xe083f0 valueVA 0xe08408 exe bits 0x40d00000 | parent '5' -> committed '6.5' (parses to exe bits)
- PASS fBlurIntensityHUD:InterfaceFX | nameVA 0xe08d34 valueVA 0xdc1e5c exe bits 0x3fc00000 | parent '1.2000' -> committed '1.5' (parses to exe bits)
- PASS fBlurRadiusMenus:InterfaceFX | nameVA 0xe08d78 valueVA 0xdbcbd0 exe bits 0x40000000 | parent '0.3000' -> committed '2.0' (parses to exe bits)
- PASS fBlurRadiusPipboy:Pipboy | nameVA 0xe08f58 valueVA 0xdbcbd0 exe bits 0x40000000 | parent '3.5' -> committed '2.0' (parses to exe bits)
- PASS fDefaultBurstIntensity:InterfaceFX | nameVA 0xe091ac valueVA 0xdb886c exe bits 0x40400000 | parent '2' -> committed '3.0' (parses to exe bits)
- PASS fMiniBurstDuration:InterfaceFX | nameVA 0xe091d0 valueVA 0xe00d1c exe bits 0x43160000 | parent '200' -> committed '150.0' (parses to exe bits)
- PASS fMiniBurstIntensity:InterfaceFX | nameVA 0xe091f0 valueVA 0xdbcbd0 exe bits 0x40000000 | parent '1.5' -> committed '2.0' (parses to exe bits)
- PASS fPulseBrightenIntensity:InterfaceFX | nameVA 0xe092d4 valueVA 0xdbe8fc exe bits 0x3dcccccd | parent '0.25' -> committed '0.1' (parses to exe bits)
- PASS fPulseRadiusIntensity:InterfaceFX | nameVA 0xe092f8 valueVA 0xdcc204 exe bits 0x3ca3d70a | parent '0.5' -> committed '0.02' (parses to exe bits)
- PASS fPulseRate:InterfaceFX | nameVA 0xe0931c valueVA 0xe09334 exe bits 0x3983126f | parent '0.0006' -> committed '0.00025' (parses to exe bits)
- PASS fVertHoldChance:InterfaceFX | nameVA 0xe09338 valueVA 0xdb91dc exe bits 0x3d4ccccd | parent '0.08' -> committed '0.05' (parses to exe bits)
- PASS fScreenLightBaseIntensity:InterfaceFX | nameVA 0xe093e8 valueVA 0xdb8b4c exe bits 0x3e99999a | parent '0.6' -> committed '0.3' (parses to exe bits)
- PASS fScreenLightRadius:InterfaceFX | nameVA 0xe09410 valueVA 0xdbeb38 exe bits 0x42000000 | parent '6' -> committed '32.0' (parses to exe bits)
- PASS fRaceSexMenuVPos:RenderedTerminal | nameVA 0xe09644 valueVA 0xe09668 exe bits 0x3ec28f5c | parent '-0.6' -> committed '0.38' (parses to exe bits)
- PASS fRaceSexMenuZoom:RenderedTerminal | nameVA 0xe0966c valueVA 0xe09690 exe bits 0x42b80000 | parent '70.0' -> committed '92.0' (parses to exe bits)
- PASS fRenderedTerminalZoom:RenderedTerminal | nameVA 0xe09754 valueVA 0xdb8d0c exe bits 0x41a00000 | parent '36' -> committed '20.0' (parses to exe bits)
- PASS fScreenLightBaseIntensity:RenderedTerminal | nameVA 0xe0981c valueVA 0xdb8b4c exe bits 0x3e99999a | parent '1.2' -> committed '0.3' (parses to exe bits)
- PASS fScreenLightRadius:RenderedTerminal | nameVA 0xe09848 valueVA 0xdbeb38 exe bits 0x42000000 | parent '80' -> committed '32.0' (parses to exe bits)
- PASS fASFadeOutTime:Audio | nameVA 0xe0c698 valueVA 0xdb954c exe bits 0x40a00000 | parent '10.0' -> committed '5.0' (parses to exe bits)
- PASS fRegionLoopFadeInTime:Audio | nameVA 0xe0c6b0 valueVA 0xdb91a0 exe bits 0x3f19999a | parent '5.0' -> committed '0.6' (parses to exe bits)
- PASS fCollisionSoundHeavyThreshold:Audio | nameVA 0xe0d300 valueVA 0xdc0bc8 exe bits 0x42c80000 | parent '60.0' -> committed '100.0' (parses to exe bits)
- PASS fPlayerFootVolume:Audio | nameVA 0xe0d324 valueVA 0xdb8888 exe bits 0x3f666666 | parent '0.6500' -> committed '0.9' (parses to exe bits)
- PASS fMenuBGBlurRadius:Interface | nameVA 0xe11af4 valueVA 0xdb75c8 exe bits 0x3c23d70a | parent '2.0000' -> committed '0.01' (parses to exe bits)
- PASS fMaxTime:HAVOK | nameVA 0xe32878 valueVA 0xe32888 exe bits 0x3c888889 | parent '0.016' -> committed '0.016666668' (parses to exe bits)
- PASS fOnOffGain:FootIK | nameVA 0xe32f44 valueVA 0xdb75c8 exe bits 0x3c23d70a | parent '0.5' -> committed '0.01' (parses to exe bits)
- PASS fGroundAscendingGain:FootIK | nameVA 0xe32f58 valueVA 0xdc1e3c exe bits 0x3eb33333 | parent '0.4' -> committed '0.35' (parses to exe bits)
- PASS fGroundDescendingGain:FootIK | nameVA 0xe32f74 valueVA 0xdb8b4c exe bits 0x3e99999a | parent '0.4' -> committed '0.3' (parses to exe bits)
- PASS fFootRaisedGain:FootIK | nameVA 0xe32f94 valueVA 0xdbe620 exe bits 0x3e4ccccd | parent '0.9000' -> committed '0.2' (parses to exe bits)
- PASS fRagdollFeedback:FootIK | nameVA 0xe33110 valueVA 0xdb8888 exe bits 0x3f666666 | parent '0.7' -> committed '0.9' (parses to exe bits)
- PASS fNoLODFarDistanceMin:Display | nameVA 0xe8ab44 valueVA 0xe8ab64 exe bits 0x44d48000 | parent '100.0000' -> committed '1700.0' (parses to exe bits)
- PASS fDefault1stPersonFOV:Display | nameVA 0xe8abf4 valueVA 0xdcd610 exe bits 0x42960000 | parent '55.0000' -> committed '75.0' (parses to exe bits)
- PASS fPipboy1stPersonFOV:Display | nameVA 0xe8ac14 valueVA 0xe8ac30 exe bits 0x42880000 | parent '47.0' -> committed '68.0' (parses to exe bits)
- PASS fLODMultTrees:LOD | nameVA 0xe8fdf8 valueVA 0xdb9220 exe bits 0x3f99999a | parent '0.5000' -> committed '1.2' (parses to exe bits)
- PASS fDialogMinDistance:Audio | nameVA 0xea8510 valueVA 0xe0cf98 exe bits 0x428c0000 | parent '125.00' -> committed '70.0' (parses to exe bits)
- PASS fDialogMaxDistance:Audio | nameVA 0xea852c valueVA 0xe03144 exe bits 0x47435000 | parent '1800.00' -> committed '50000.0' (parses to exe bits)
- PASS fDefaultMusicVolume:Audio | nameVA 0xea87a4 valueVA 0xdc2f0c exe bits 0x3ecccccd | parent '0.3000' -> committed '0.4' (parses to exe bits)
- PASS fFilterDistortionGain:Audio | nameVA 0xea8fec valueVA 0xea9008 exe bits 0xc191999a | parent '-7.5' -> committed '-18.2' (parses to exe bits)
