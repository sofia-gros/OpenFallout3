# S2-RA-INI-CENSUS-R — scoped re-audit confirmation of S2-W1-INI-CENSUS (w08 @ 3d05053, fo3_ui)

Verdict: **CONFIRMED — the regenerated golden `referenced` 572 is canon-derived,
not port-output-derived. The INI fo3_ui scope is flip-ready subject to CK +
batch re-run (this lane ran no builds/tests and flips nothing).**

Method (adversarial, anti-fabrication): my census script
(step2-scratch-ra-ini-census-r/rederive.py) NEVER opens the new port
registry. Canon sets were built only from: the real Fallout_default.ini,
audit/rdata-f004_0-values.txt (422 S038 binary pairs), audit/rdata-f006_0-strings.txt
(186 G036 binary strings), audit/s025_work/setting_names.txt + direct
ledger-S025.tsv trace rows. The OLD registry (step2-scratch-ini/ini_registry.rs.orig)
was used only to reproduce the old baseline and define the delta exclusion.

## 1. Independent re-derivation — 572 reproduced from canon

- Real INI: local copy SHA-256 140841a1502ceba2… — identical to the hash the
  diagnosis record cites for the PC's real file. My own cp1252 parser
  (section headers; `=` lines not starting with `;`; case-insensitive):
  **total_keys = 722 lines** (719 unique (section,key); the INI itself carries
  3 duplicate keys: sTestFile1, fAudioDebugDelay, bDisplayLODBuildings — the
  census counts lines, and both goldens use that same semantics).
- Old baseline reproduced: old registry ∩ INI = 533 unique, **+2 duplicate
  lines** (sTestFile1 and fAudioDebugDelay are in the old registry;
  bDisplayLODBuildings is not) = **535 line count** — the old golden was a
  faithful snapshot of the pre-canon-fix registry, exactly as diagnosed.
- Delta (canon-attested, present in the real INI, absent from the old
  registry) = **37 keys**:
  - **33 via the 422 S038 rdata pairs** (each taken directly from
    audit/rdata-f004_0-values.txt by my script): (BlurShaderHDR,fBrightScale),
    (BlurShaderHDR,fEyeAdaptSpeed), (BlurShaderHDRInterior,fBrightScale),
    (BlurShaderHDRInterior,fEyeAdaptSpeed), (Display,fEnvMapLOD2),
    (Display,fEyeEnvMapLOD1), (Display,fEyeEnvMapLOD2), (Display,fGammaMax),
    (Display,fLightLODMaxStartFade), (Display,fLightLODMinStartFade),
    (Display,fNoLODFarDistanceMax), (Display,fShadowLODDefaultStartFade),
    (Display,fSpecularLODDefaultStartFade), (GamePlay,fHealthBarWidth),
    (GethitShader,fBlockedTexOffset), (Grass,fGrassDefaultStartFadeDistance),
    (Grass,fGrassFadeRange), (Grass,fGrassMaxStartFadeDistance),
    (Interface,fInterfaceTintB), (Interface,fInterfaceTintG),
    (Interface,fMenuBGBlurRadius), (InterfaceFX,fVertHoldChance),
    (Landscape,fLandFriction), (LOD,fFadeOutThreshold),
    (LOD,fLODFadeOutMultItems), (LOD,fLODFadeOutPercent),
    (MAIN,fLowPerfCombatantVoiceDistance), (RenderedTerminal,fRaceSexMenuScale),
    (RenderedTerminal,fRaceSexMenuZoom), (TerrainManager,fDefaultBlockLoadDistanceLow),
    (TerrainManager,fHighBlockLoadDistanceLow), (TerrainManager,fLowBlockLoadDistanceLow),
    (TerrainManager,fSplitDistanceMult). All six examples the diagnosis named
    are in this list.
  - **4 via ledger-S025 registration traces, each verified by me in the
    ledger row itself** (not via the gen script's transcription):
    (General,uInterior Cell Buffer) — row 0x00c85c60, literal registration
    `"uInterior Cell Buffer:General", 3u`, old registry recorded ABSENT;
    (General,uExterior Cell Buffer) — row 0x00c85c80, registration with
    computed `(value+2)*value+1`, old ABSENT; (HAVOK,iEntityBatchRemoveRate)
    — row 0x00c85eb0, literal `"iEntityBatchRemoveRate:HAVOK", 100`, old
    ABSENT; (MAIN,iLastHDRSetting) — row 0x00c8d800, registration call with
    default −1, old ABSENT. All 4 are present as lines in the real INI
    (sections General/General/HAVOK/MAIN respectively).
  - None of the 37 is one of the INI's 3 duplicate keys, so each contributes
    exactly 1 to the line count.
- **Independent canon count: 535 + 37 − 0 = 572** = the regenerated golden
  value in step2-scratch-ini-census/golden_ini.tsv and in the commit.

## 2. Removed entries — the convicted corrupted names, count-neutral

- (Combat, BbDisableCombatDialogue): canon is `bDisableCombatDialogue:Combat`
  (G036 dump audit/rdata-f006_0-strings.txt; rdata-values.md #3 convicts the
  extra leading `B`). (BudgetCaps, AuLoadedAreaNonActorMemoryBudgetCap):
  canon is `uLoadedAreaNonActorMemoryBudgetCap:BudgetCaps` (S025
  setting_names.txt line 91 + ledger-S025 row 0x00c8b5a0; spurious leading
  `A`). Both corrupted names: in old registry YES, in canon sets NO, **in
  Fallout_default.ini NO** — removal changes the count by 0. The corrected
  names are likewise absent from the INI, so the renames are also
  count-neutral, consistent with the diagnosis (+81/−2 registry arithmetic
  is the rename pair counted as remove+add plus the canon additions).

## 3. Commit diff — exactly the recorded one-line change

Verified on the PC (git only, no builds/tests): w08 HEAD =
3d05053a38542e47386b02a9362c0ef4f70cc0dd, tree clean; `git show 3d05053` =
1 file (crates/fo3_ui/tests/golden_ini.tsv), 1 insertion / 1 deletion:
`referenced 535 -> 572`, total_keys 722 unchanged, header line unchanged.

## 4. Scope note (observation, not a gap in the claim)

5 G036 binary strings present in the INI — (General,bCreate Maps Enable),
(Display,iLocation X), (Display,iLocation Y), (Display,bDynamicWindowReflections),
(Controls,bBackground Mouse) — sit in the old INI_DEFAULTS but in neither the
old registry nor the W1 rebuild's canon additions (422+S025+G036-absent-7),
so they affect neither 535 nor 572; the G036 audit (rdata-values.md #3)
counted them among its 178 port-matching pairs on a defaults-inclusive
comparison. They are outside the claimed delta and do not change the golden
equality; flagged here so the coordinator sees the full picture.

## 5. Disposition

CONFIRMED. The golden was regenerated from canon (535 baseline + exactly the
37 canon-attested registrations above), not from the port's own output. The
INI defaults scope + the 12 token_reader G350 rows held by S2-BATCH-8 are
flip-ready subject to the coordinator's PC batch re-run of
`cargo test -p fo3_ui` on w08 @ 3d05053 (the CK leg has since landed:
S2-CK-INI-R, CHECK-PASS at 3d05053). No builds/tests run, no rows
flipped by this lane.
