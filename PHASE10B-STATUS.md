# Phase 10b — Environment (WTHR/CLMT/WATR/PWAT/REGN/LGTM/GRAS/TREE) — STATUS

Lane started 2026-12-04 ~08:12 JST. Base: port/main @ 84cf378. Branch: port/p10b-environment in A:\Project\openfo3-p10b. Local commits only, NO push.

## Before numbers (Phase 0 census, phase0_subrecords.json — VERIFIED full walk)
All 8 types ✕ ABSENT (no parser at all):
- WTHR 45 records — EDID 45, \x00IAD 35, \x01IAD 36, \x02IAD 35, \x03IAD 35, DNAM/CNAM/ANAM/BNAM/LNAM/ONAM/PNAM/NAM0/FNAM/INAM/DATA 45 each, SNAM 42
- CLMT 29 — EDID 29, WLST 28, FNAM 27, GNAM 27, MODL 25, TNAM 29
- WATR 62 — EDID/NNAM/ANAM/FNAM/MNAM/DATA/GNAM 62, XNAM 57, DNAM 51, FULL 42, SNAM 8
- PWAT 65 — EDID/OBND/MODL/DNAM 65 each
- REGN 170 — EDID/RCLR 170, WNAM 135, RPLI 259 occ/135 rec, RPLD 259 occ/135 rec, RDAT 120 occ/113 rec, RDSD 60, RDWT 22, RDOT 18, RDMP 16, ICON 3, RDMD 2
- LGTM 24 — EDID/DATA 24 each
- GRAS 16 — EDID/OBND/MODL/DATA 16 each
- TREE 9 — EDID/OBND/MODL/ICON/SNAM/CNAM/BNAM 9 each
- LTEX 76 — typed at Phase 0, 0 drops (audit) — re-verify at this base ("guilty until tested")
- Reference side: CELL consumes LTMP (14,747) already; CELL XCLR (9,454 region refs), XCWT (401 water-type refs), XCLW (16,265 water heights), XCCM (2 climate refs) were DROPPED at Phase 0 audit — check current state at base. WRLD consumes CNAM (climate) + NAM2 (water) already.

## Progress log
- 08:12 lane start; read PLAN.md Phase 10, COMPARISON.md Tier-1 #11, phase0 audit + census JSON. Environment family confirmed as above.
- 08:2x clone ready: A:\Project\openfo3-p10b, branch port/p10b-environment @ 84cf378, clean, origin re-pointed, identity set. diff-harness-p10b copied from p9, paths repointed; added lane-local `dump`/`find` modes (raw subrecord layout dumper + FormID lookup).
- 08:3x-09:0x LAYOUTS PINNED (real-data dumps + fopdoc cross-check, which is adapted from TES5Edit definitions; every layout verified size-consistent over the full population):
  - **WTHR**: \x00IAD..\x03IAD = IMAD FormIDs per time of day (0 Sunrise/1 Day/2 Sunset/3 Night — proven: targets are IMADs named ...SunriseISFX/...DayISFX/...SunsetISFX/...NightISFX). DNAM/CNAM/ANAM/BNAM = cloud layer textures 0-3. LNAM = unknown [u8;4]. ONAM = cloud layer speeds [u8;4] (value/2550 per layer). PNAM = cloud layer colors: [4 layers][4 times] RGBA (64B). NAM0 = colors: [10 categories][4 times] RGBA (160B); category order Sky-Upper, Fog, Unused, Ambient, Sunlight, Sun, Stars, Sky-Lower, Horizon, Unused. FNAM = 6×f32 fog (day near/far, night near/far, day power, night power). INAM = 304B **unused** (often 0xCD junk) — preserve raw. DATA 15B = wind speed, cloud speed lower/upper, trans delta, sun glare, sun damage, precip fade in/out, thunder fade in/out, thunder frequency, classification flags (1 Pleasant/2 Cloudy/4 Rainy/8 Snow), lightning color RGB. SNAM = {SOUN formid, u32 type: 0 Default/1 Precip/2 Wind/3 Thunder}, repeatable.
  - **CLMT**: WLST = array of {WTHR formid, chance i32, GLOB formid}. FNAM sun texture, GNAM sun glare texture, MODL model (stars NIF in data). TNAM 6×u8 = sunrise begin/end, sunset begin/end, volatility, moons phase length (values like 30/54/96/120 = 10-minute units → 5:00/9:00/16:00/20:00; conversion to be confirmed against the clock code).
  - **WATR**: NNAM noise texture, ANAM opacity u8, FNAM flags u8 (0x01 Causes Damage, 0x02 Reflective), MNAM material ID **cstring** (empty in data), SNAM sound formid (8), XNAM actor-effect SPEL formid (57; proven: target is SPEL WaterHeal4Bad), DATA = damage u16 (2B variant in this data; fopdoc also documents a long DATA variant carrying the visual struct + trailing damage — handle both), DNAM = 196B visual struct (49 slots: head [f32;4] = fopdoc "unknown byte[16]" whose values match wind speed/dir + wave amp/freq, sun power, reflectivity, fresnel, unused, above-water fog near/far, shallow/deep/reflection RGBA, unused, rain force/velocity/falloff/dampener, displacement start size/force/velocity/falloff/dampener, rain start size, noise scale, noise wind dir ×3, noise wind speed ×3, depth falloff start/end, above-water fog amount, normals UV scale, under-water fog amount/near/far, distortion, shininess, reflection HDR mult, light radius, light brightness, noise UV scale ×3, noise amplitude scale ×3). GNAM = {day WATR, night WATR, underwater WATR} formids (engine-unused per fopdoc; all zero in samples).
  - **PWAT**: OBND, MODL, DNAM = {flags u32 (reflect/refract bitmask, named per fopdoc), WATR formid}.
  - **REGN**: RCLR map color RGBA. WNAM worldspace formid. Areas: RPLI edge fall-off u32 (values 0/512/1024/2048) + RPLD point list {f32 x, f32 y}[]. Data entries grouped by RDAT header {type u32, override u8 (0/1 measured), priority u8 (50 default; 0/51/55/60/65/70/75/80/100 measured), unused u16}. Type→payload measured: 2→RDOT, 3→RDWT, 4→RDMP, 5→ICON (land icon; all 3 REGN ICONs in data are this), 7→RDSD and/or RDMD. RDOT = 52B entries {object formid (TREE/STAT/LTEX), parent index u16 (0xFFFF=none), unused, density f32, clustering u8, min/max slope u8, flags u8, radius wrt parent u16, radius u16, unknown[4], max height f32, sink f32, sink variance f32, size variance f32, angle variance u16×3, unknown[6]} — decoded sample matches (TreeDead02 STAT, density 3.0). RDSD = 12B entries {SOUN formid, weather flags u32 (1/2/4/8), chance u32} — chance values measured: max exactly 10,000,000 (=100%), others ≈ percent×100,000 with float noise (u32 raw preserved; normalization documented as measured). RDWT = 12B entries {WTHR formid, chance u32, GLOB formid}. RDMP = map name cstring. RDMD = music type u32 enum (0 Default/1 Public/2 Dungeon; both real occurrences are 0, under a type-7 RDAT, no RDMO in data). RDGS = {GRAS formid, unknown[4]} (0 occurrences in data; parse anyway).
  - **LGTM**: DATA 40B = exactly the existing CellLighting layout → reuse `CellLighting`.
  - **GRAS**: DATA 32B = density u8, min slope u8, max slope u8, unused u8, units-from-water amount u16, unused[2], units-from-water type u32 (enum 0-7), position range f32, height range f32, color range f32, wave period f32, flags u8 (0x01 Vertex Lighting/0x02 Uniform Scaling/0x04 Fit To Slope), unused[3] (0xCD junk in base-game records).
  - **TREE**: MODL = .spt path, ICON = leaf/billboard texture, SNAM = SpeedTree seed u32[] (variable count, 1-5 measured), CNAM 32B = leaf curvature f32, min leaf angle f32, max leaf angle f32, branch dimming f32, leaf dimming f32, shadow radius i32 (512/128/64 measured), rock speed f32, rustle speed f32. BNAM = billboard {width f32, height f32}.
  - **CELL additions**: XCLW water height f32, XNAM water noise texture cstring, XCLR region formid[], XCCM climate formid, XCWT water formid. XCLC third field = force-hide-land u32 flags (parser currently reads only X/Y). LNAM = per-field inherit mask from LTMP template (bits per CellLighting field) — the template-application semantics.
  - **LTEX**: already typed; GNAM grass list consumed. Will re-verify 0/0 at this base.
- Population variance measured (all 6 ESMs): WTHR all fixed sizes uniform (LNAM always 4; classification Pleasant 28 / Cloudy 13 / Snow 1 / none 3). WATR: DNAM 196B ×50 + 184B ×1 (LamplightWater), long DATA 186B ×11 (incl. DefaultWater, PPurityWater01Murky) — the 46-slot variant = same layout minus final 3 noise-amplitude slots (rain anchor aligns at slot 14 in both). CLMT: WLST exactly 1 entry in 28 records (chance 100 ×27, 99 ×1, global always 0), 1 CLMT without WLST; TNAM 8 distinct values, times all <144 and ordered, volatility always 0, phase length mostly 131. REGN: RDAT priority byte distribution {50: 79, 55: 15, 100: 6, 75: 3, 0: 11, ...}; RDOT sizes all multiples of 52; RDSD flags mostly 15; RDWT chances {0, 100}; 259 areas / 1,993 points total. PWAT DNAM always 8B; LGTM DATA always 40B; GRAS DATA always 32B; TREE CNAM 32B / BNAM 8B.
- CODE WRITTEN: types.rs (+REC_WTHR/CLMT/WATR/PWAT/REGN/GRAS/TREE, +SUB_* incl. \x00IAD-\x03IAD), records/weather.rs (WthrRecord + TimeOfDay + fog lerp), records/climate.rs (ClmtRecord: WLST distribution, pick_weather, phase_at), records/water.rs (WatrRecord + WaterVisualData 49-slot parse incl. 46-slot legacy variant, PwatRecord), records/region.rs + region_parse.rs (RegnRecord: areas, point-in-polygon, RDAT entries, winning_entry by override+priority), records/lgtm.rs (LgtmRecord reusing CellLighting), records/grass_tree.rs (GrasRecord, TreeRecord), cell.rs (+XCLW/XNAM/XCLR/XCCM/XCWT, XCLC force-hide-land, effective_lighting with LNAM inherit mask), records/mod.rs + lib.rs registration, reader.rs read_environment_maps(), master.rs 8 new maps + load + merge.

## Result — COMPLETE (2026-12-04 ~10:1x JST)
Commit **969c192** on port/p10b-environment (local only, no push), 15 files, +2818/−14, tree clean.

### After numbers (diff-harness esm mode, all 6 ESMs, 932,168 records walked)
| type | records | parse errors | dropped subrecords |
|---|---|---|---|
| WTHR | 45 | 0 | 0 |
| CLMT | 29 | 0 | 0 |
| WATR | 62 | 0 | 0 |
| PWAT | 65 | 0 | 0 |
| REGN | 170 | 0 | 0 |
| LGTM | 24 | 0 | 0 |
| GRAS | 16 | 0 | 0 |
| TREE | 9 | 0 | 0 |
| LTEX (re-verify) | 76 | 0 | 0 |
| CELL | 51,106 | 0 | env subrecords all consumed (XCLR 9,454 / XCWT 401 / XCLW 16,265 / XCCM 2 / XNAM 13,197); remaining 2,413 drops are other lanes' (XCIM 600 = 10c, XCAS/XCMO audio = 11, XEZN, XOWN/XRNK, IMPF, XCET, XCMT) |

### Behavioural verification (crates/fo3_esm/tests/real_environment_test.rs + environment_fixtures_test.rs)
- Climate selection: deterministic 10,000-roll sweep per climate matches WLST weights exactly; population pinned (28 climates × 1 entry, total chance 2,799 = 27×100 + 99; residual = keep-current).
- Region membership: all 259 areas / 1,993 points pass interior-grid + exterior-corner checks; RDAT population pinned (120 entries, 79 at priority 50; RDSD chance max exactly 10,000,000).
- Reference census over the full load order: CELL LTMP 14,747 refs (14,333 null; all 414 nonzero resolve), XCWT/XCCM, WRLD CNAM/NAM2, PWAT→WATR, REGN RDWT/RDOT/RDGS, LTEX GNAM→GRAS resolve 100%. **XCLR exception (original-data defect)**: exactly 3 dangling targets / 253 cells, all in Fallout3.esm — 0x0006D4AB (133 cells; the ID now belongs to a REFR), 0x0003E52F (12 cells; no such record), 0x0101883F (108 cells; out-of-range master byte, falls back to Fallout3.esm 0x0001883F, also nonexistent). Pinned as the expected set in the census test.
- LNAM measurement: LTMP without LNAM = 0, LNAM without LTMP = 0 (always co-occur) → the inherit-all default for missing LNAM never fires on real data.
- Population facts pinned: WTHR LNAM always 4, INAM always 304B, classification {Pleasant 28, Cloudy 13, Snowy 1, none 3}; WATR visuals present 62/62 (46-slot legacy layouts = 12), GNAM all zero, MNAM empty; GRAS flags uniformly 0x06, water type ≤ 7; TREE shadow radius ∈ {64, 128, 512}.
- Fixtures from real bytes: MegatonFalloutDecay, UrbanDCMONTopClimate, PotomacNRShallow, PPurityWater01Murky (long DATA), AudioExtDCWorld12, GrassWasteland07, OasisElm01, NukaColaPlant02Template + effective-lighting inherit cases — 9/9 pass.
- **Tests: workspace total 244 passed / 0 failed** (fo3_esm 81 = 52 lib + 9 fixtures + 5 real-environment + 6 real-character + 6 real-esm + 2 real-navm + 1 navm-walk; other crates 163). Base was 229; +14 new test functions (+1 suite-count delta in the harness's own counting). No new warnings.

### Unproven / seams (stated plainly)
- Visual match of weather/water/sky is NOT verified here — that is Phase 10c's frame differentials (renderer), per the brief.
- .spt (SpeedTree) file internals are 10c's seam; TREE models the record side only (seeds, leaf/shadow/sway parameters, billboard dimensions).
- CLMT TNAM time fields are modelled as 10-minute units (all 29 climates: values < 144, strictly ordered — strong data evidence; not yet confirmed in the binary's clock code). Moon phase length unit is left raw (values 131/63/3) for the same reason.
- WTHR INAM (304B) is preserved raw: fopdoc marks it Unused and real values are mostly 1.0-float patterns / junk; no semantics assigned.
- WATR DNAM head 16 bytes are fopdoc-"unknown"; stored as legacy_head [f32;4] (values match wind speed/direction + wave amplitude/frequency patterns).
- RDSD chance normalization (÷10^7) is measured from data (max exactly 10^7; other values ≈ percent × 100,000 with float noise), not from binary code.
- The 3 dangling XCLR targets are original-data defects; resolution treats them as "no region" (same as the original engine must).
