# OpenFallout3 — Step 5: Complete Comparison (Original × Repo)

**Goal (owner's definition): 100% match with the original Fallout 3 =
identical behaviour at source-code level.**

Compiled 2026-12-04 from three evidence passes:

- **A1 — binary inventory** (`partA-ghidra.md`): Ghidra 12.1.4 read-only
  exports from project `fallout3` (Fallout3.exe v1.7.0.3): 49,356 functions,
  22,530 strings, 313 imported symbols across 17 DLLs, 1,188,977 references,
  166,808 call edges; functions clustered into subsystems by direct
  string/API evidence + call-graph propagation.
- **A2 — data census** (`partA-data.md`): exact-EOF-verified walk of all
  6 ESMs; full parse of all 16 BSAs; full header scan of all 20,744
  NIF/KF files. Raw outputs in `exports/`.
- **B — repo inventory** (`partB-repo.md`): full read of
  sofia-gros/OpenFallout3 @ `58cfc508` (working tree, incl. the staged
  uncommitted changeset, marked **[STAGED]** wherever it makes the
  difference).

Status legend: **● Implemented** (behaviour present and data-driven) ·
**◐ Partial** (present but materially incomplete/approximate) ·
**○ Stub** (surface exists, behaviour faked/hardcoded) ·
**✕ Absent** (nothing there).

---

## 0. Headline comparison

| Dimension | Original (Fallout 3 GOTY) | Repo (OpenFallout3) |
|---|---|---|
| Code | 49,356 functions in one 15 MB exe (36,884 real functions + 12,472 MSVC EH stubs); Gamebryo 2.6 + Havok + Bink + FaceGen + SpeedTree, C++ | 47,285 lines of Rust in 11 crates (~185 files); wgpu + Rapier re-implementation |
| Game data read | Fallout3.esm + 5 DLC masters (+ user plugins), 932,174 records, 91 record types | **Fallout3.esm only**; 37 of 91 record types have typed parsers; no load order, no ESP, no DLC |
| Scripting | Compiled SCDA bytecode VM, ~380 script functions, ~150 CTDA condition functions (2,320 SCPT records) | SCTX source-text interpreter (338 command names with dispatch arms, uneven depth); **SCDA executor = 5 opcodes**; CTDA ≈ 11 functions + unimplemented→**true** fallback |
| Archives | 16 BSAs, 159,155 files, v104 | BSA v104 reader **complete for these archives**; but viewer mounts only 5 of 16 |
| Meshes | 17,172 NIF + 3,572 KF, 99.97% v20.2.0.7 | NIF parser: 47 of ~200 block types typed, rest preserved raw and ignored |
| Audio | 59,226 .ogg + 58,750 .lip + 3,276 .wav in BSAs; Miles/DSound + Vorbis | rodio (ogg/wav); voice+subtitles work; **.lip never parsed**; MUSC records unparsed; MenuVoices BSA never mounted |
| Save/load | Full FO3SAVEGAME system (699 functions in cluster) | **Nothing. No save or load code exists.** |
| Combat | Full combat/V.A.T.S. stack (1,042-function cluster) | **Nothing. No firing, projectile, or damage code exists.** |

The one-sentence verdict: **the repo is a competent data-reading and
rendering foundation with several real vertical slices (cells, NPC
assembly, dialogue, terminals, packages), but as a port of Fallout 3 it
is missing the game's load-order/data layer completeness, its actual
script execution model, and entire gameplay systems (saving, combat,
Pip-Boy) — by the owner's 100%-behaviour standard, the majority of the
original's behaviour surface is not yet reproduced.**

---

## 1. Engine subsystem matrix (binary × repo)

Original sizes = A1 cluster counts (T1 direct evidence + T2 propagation;
41.47% of functions are uncategorized — see caveats in §6).

| Subsystem | Original (functions) | Repo status | Evidence / gap |
|---|---|---|---|
| Compiler EH/unwind stubs | 12,472 (25.3%) | — | Not game code; excluded from comparison. |
| Gamebryo scene graph / NIF runtime | 6,232 (12.6%) | ◐ Partial | Repo has its own scene graph (fo3_render/scene) + NIF parser, but no NiObject RTTI/refcount/streaming model, and ¾ of NIF block semantics are raw-ignored (§3). |
| Havok physics | 2,292 (4.6%) | ◐ Partial | Rapier backend: bhk shape conversion, static/dynamic bodies, KCC. No constraints, no ragdoll, no Havok materials/behaviour tables — an approximation, not Havok. |
| UI / menus (Pip-Boy, HUD, tile XML) | 1,979 (4.0%) | ◐ Partial | Dialogue + terminal + chargen + crosshair HUD exist; ui_xml parses some game menu XML. **Pip-Boy absent**, main menu absent, most menus absent. |
| World / cell / terrain / LOD | 1,479 (3.0%) | ◐ Partial | Interior cells + exterior grids load; LAND splatting works. Streaming unload/ownership defective (repo's own M2); **no distant LOD**, no object LOD. |
| Combat / gameplay (VATS…) | 1,042 (2.1%) | ✕ Absent | No combat code in the viewer at all; WEAP/AMMO parsed as data only. |
| AI / packages / pathing | 795 (1.6%) | ◐ Partial | PACK records parsed; package evaluation + NAVM A* walking exist; semantics (priority, schedule, re-evaluation triggers, combat AI, flee, perception) largely unimplemented — repo's own M3. Original evidence: `Ai\FleePackage.cpp` etc. |
| Save / load | 699 (1.4%) | ✕ Absent | Zero code. Original: `FO3SAVEGAME` format, per-form save/load, ExtraDataList persistence. |
| D3D9 renderer backend | 563 (1.1%) + D3DX 50 imports | ◐ By-design different | Repo renders via wgpu. Visual equivalence is the question: original has HDR image-space pipeline (HLSL strings in exe), shadows, water, particles; repo has none of those (§3/§4). |
| FaceGen / chargen | 493 (1.0%) | ◐ Partial | EGM/EGT morph+texture synthesis implemented (facegen.rs); but RACE/EYES/HDPT/CLAS records unparsed, chargen is a hand-rolled name/sex menu, .tri unused. |
| Animation (NiController/KF) | 145 direct (undercount; most hides in Gamebryo cluster) | ◐ Partial | KF interp (linear/slerp/B-spline) + sequence blending exist; NPC blend/locomotion linkage incomplete (docs/plan.md N-3/N-4); 5 KF files are v20.0.0.4 (repo targets 20.2.0.7 only). |
| Quests / dialogue | 151 direct (undercount) | ◐ Partial | DIAL/INFO/QUST parsed; dialogue UI + voice + result scripts work for covered cases; correctness is capped by CTDA (§2) and SCDA (§2). |
| Memory / allocators | 200 (0.4%) | ● By-design | Rust ownership replaces Gamebryo allocators; not a behavioural surface. |
| Particles / effects | 76 direct (undercount) | ✕ Absent | No particle system in fo3_render (grep-verified); EFSH records unparsed. Original: `BSTempEffectParticle.cpp`, `Master Particle Systems`. |
| Input | 76 (0.2%) | ◐ Partial | winit keyboard/mouse; original also has DirectInput + XInput gamepad (XINPUT1_3 imports) — repo has no gamepad. |
| Scripting (VM + conditions) | 74 direct (severe undercount; table-driven) | ◐ Partial — see §2 | The single largest correctness gap per line of code: SCDA 5 opcodes; CTDA ≈11/~150 with true-fallback. |
| Audio | 43 direct (undercount) | ◐ Partial | Voice/SFX via rodio works for .ogg/.wav; no lip-sync (.lip unparsed), no MUSC-driven music, no acoustic spaces (ASPC unparsed), no radio stations system. |
| BSA / VFS | 30 direct (undercount) | ● Implemented (reader) / ◐ (mounting) | Reader complete; viewer mounts 5/16 archives. |
| Bink video | 10 (0.02%) + BINKW32 9 imports | ○ Substitute | Repo shells out to external `ffmpeg` process; original decodes in-process. Works only where ffmpeg is installed; timing/behaviour approximate. |
| ESM/ESP plugin loading | 7 direct (severe undercount) | ◐ Partial | Single-ESM only; no masters/override/load-order (repo's own M1/M5). |
| Threading | 5 direct (deliberately strict rule) | ◐ Partial | Original is multithreaded (Havok MT, streaming; 322 LeaveCriticalSection call sites). Repo: single-threaded loop + **[STAGED]** one preload thread. Mostly a performance/behaviour-under-load gap. |
| Network (Winsock) | 24 (0.05%) | ● Correctly absent | Debug/telemetry remnants in the original; no gameplay netcode. Not a gap. |
| Main loop / init | 3 direct | ◐ Partial | Original: INI-driven (`Fallout_default.ini` string), registry, GFWL-era init. Repo: CLI args, no INI at all. |

---

## 2. Scripting & data-logic matrix (the correctness core)

| Piece | Original | Repo | Gap |
|---|---|---|---|
| SCDA compiled bytecode | The execution format the engine actually runs; every SCPT carries it | **5 opcodes** (SetStage, AddItem, Unlock, Enable, Disable); unknown opcode → loop breaks, returns Ok (silent truncation) — vm.rs:912ff | ~All real script behaviour beyond those 5 verbs is unexecutable on the bytecode path. |
| SCTX source text | Editor-side source, also stored in SCPT | Full lexer/parser/AST VM; 338 command names have dispatch arms in `functions/` | This is the repo's real script engine — but the original never executes SCTX at runtime, so equivalence rests on the repo's own parser semantics; arm depth varies (many are state stubs, e.g. weather functions return constants). |
| Script functions (~380) | Full set in exe (condition + command sides) | 338 names with arms (source path); 24 FN_* constants; CTDA side ≈11 | Coverage looks broad by name, shallow by behaviour; no per-function equivalence testing exists. |
| CTDA conditions (~150 functions in data) | Gate dialogue, packages, quests, terminal options | ≈11 implemented; **default = true** for the rest (conditions.rs) | Conditions silently pass → wrong INFO selection, wrong package choice, wrong quest gating, everywhere, invisibly. **[STAGED]** adds GetIsVoiceType + fixes two wrong function IDs. |
| Quest system | QUST stages/objectives + script interplay (298 QUST) | QuestManager: stages, objectives, history — real | Works where scripts/conditions work. |
| AI packages | 4,567 PACK with schedules, targets, conditions | Parsed; basic evaluation + idle resolution | Priority/schedule/re-evaluation semantics incomplete (repo M3); plan.md documents NPC-specific hardcodes in animation resolution. |
| Dialogue | 8,542 DIAL + 28,607 INFO with CTDA, voice, lip | Parsed; UI + voice + subtitles + result scripts | Capped by CTDA; .lip unused → no lip-sync; speaker voice-type only **[STAGED]**. |

---

## 3. ESM record-type matrix (all 91 signatures; counts = total across 6 masters)

Repo status from Part B (typed parser = dedicated struct in fo3_esm;
"generic" = visible only as an untyped placed/base record; the low-level
reader walks **all** types losslessly, so nothing here is unreadable —
the gap is semantics).

| Sig | Count | Repo | Sig | Count | Repo |
|---|---:|---|---|---|---|
| REFR | 739,998 | ● typed | LVLN | 186 | ✕ |
| CELL | 51,106 | ● typed | IMAD | 183 | ✕ |
| LAND | 47,519 | ● typed | ANIO | 182 | ✕ |
| INFO | 28,607 | ● typed | EXPL | 182 | ✕ |
| STAT | 9,555 | ● typed | KEYM | 182 | ● typed |
| NAVM | 8,750 | ● typed | IDLM | 178 | ✕ |
| DIAL | 8,542 | ● typed | LSCR | 171 | ✕ |
| PACK | 4,567 | ● typed | REGN | 170 | ✕ |
| ACRE | 4,469 | ● placed-ref | ECZN | 150 | ✕ |
| ACHR | 3,324 | ● placed-ref | ENCH | 139 | ✕ |
| NPC_ | 2,736 | ● typed | VTYP | 131 | ✕ (ref-only **[STAGED]**) |
| SCPT | 2,320 | ● typed | LVLC | 119 | ✕ |
| SOUN | 2,036 | ● typed | ARMA | 118 | ✕ |
| IDLE | 1,797 | ● typed | PERK | 115 | ✕ |
| ACTI | 1,596 | ● typed | IPCT | 110 | ✕ |
| LVLI | 1,219 | ● typed | PROJ | 97 | ✕ |
| NOTE | 1,063 | ✕ | TACT | 85 | ✕ |
| CREA | 906 | ✕ | ALCH | 83 | ● typed |
| CONT | 736 | ● typed | LTEX | 76 | ● typed |
| MESG | 672 | ● typed | IMGS | 74 | ✕ |
| GMST | 561 | ● typed | ASPC | 73 | ✕ |
| TERM | 485 | ● typed | WRLD | 68 | ● typed |
| MSTT | 472 | ◐ generic | EFSH | 68 | ✕ |
| LIGH | 467 | ● typed | HAIR | 67 | ● typed |
| FACT | 451 | ✕ | PWAT | 65 | ✕ |
| DOOR | 431 | ● typed | WATR | 62 | ✕ |
| PGRE | 410 | ✕ | HDPT | 61 | ✕ |
| TXST | 340 | ● typed | AVIF | 60 | ✕ |
| ARMO | 316 | ● typed | CSTY | 57 | ✕ |
| CPTH | 308 | ✕ | CLAS | 55 | ✕ |
| FLST | 306 | ✕ | IPDS | 46 | ✕ |
| WEAP | 301 | ● typed (data only) | BPTD | 46 | ✕ |
| QUST | 298 | ● typed | WTHR | 45 | ✕ |
| MISC | 291 | ● typed | ADDN | 41 | ✕ |
| FURN | 272 | ● typed | AMMO | 33 | ● typed (data only) |
| SCOL | 255 | ◐ generic | RGDL | 33 | ✕ |
| CAMS | 230 | ✕ | MUSC | 31 | ✕ |
| GLOB | 225 | ● typed | RACE | 30 | ✕ |
| SPEL | 207 | ✕ | CLMT | 29 | ✕ |
| MGEF | 202 | ✕ | BOOK | 28 | ● typed |
| LGTM | 24 | ✕ | GRAS | 16 | ✕ |
| EYES | 12 | ✕ | TREE | 9 | ✕ |
| NAVI | 6 | ✕ | RADS | 5 | ✕ |
| MICN | 2 | ✕ | DOBJ | 1 | ✕ |
| INGR | 1 | ✕ | TES4 | 6 | ● typed (header) |

**Tally: 37 typed + 2 generic-only (SCOL, MSTT) + 52 absent = 91.**
Plus one curiosity: the repo has an **OTFT parser, but OTFT occurs
0 times** in all 932,174 original records (outfits are a later game's
mechanism) — dead code carried from reference material, while CREA
(906 records, every creature in the game) has no parser at all.

Grouped view of the absent 52 — entire record families missing:
- **Creatures & actors**: CREA, LVLC (creature levelled lists), RGDL (ragdolls), CSTY (combat styles), BPTD (body-part data), ARMA (armor addons)
- **Character**: RACE, EYES, HDPT (head parts), AVIF (actor values/SPECIAL), CLAS, PERK, FACT (factions), VTYP (voice types)
- **Magic/effects**: SPEL, MGEF, ENCH, EFSH — the whole spell/effect stack
- **Combat**: PROJ (projectiles), EXPL (explosions), IPCT/IPDS (impact data), TACT (talking activators also dialogue-relevant)
- **World/environment**: WATR + PWAT (water), WTHR (weather), CLMT (climate), REGN (regions), LGTM (lighting templates), GRAS (grass), TREE (SpeedTree), LSCR (load screens), CAMS/CPTH (cameras), IMGS/IMAD (image-space), NAVI, ECZN, ASPC (acoustic spaces), MUSC (music), NOTE (notes — readable text in game), FLST (form lists — referenced by scripts/packages), LVLN (levelled NPCs), ANIO, IDLM, ADDN, DEBR, MICN, RADS, DOBJ, INGR

---

## 4. File-format / asset-class matrix (BSA content: 159,155 files)

| Class | Original (files) | Repo status | Gap |
|---|---|---|---|
| BSA v104 archives | 16 archives, all flags (0x1/0x2/0x4/0x80/0x100) | ● Reader handles every flag incl. EMBEDDED_NAMES + compression toggle | None in the reader. Viewer mounts 5/16 (see §5). |
| .nif meshes | 17,172 (99.97% v20.2.0.7) | ◐ 47 block types typed; rest raw-ignored | Block semantics: §4.1 below. |
| .kf animations | 3,572 | ◐ Same parser path; interp + blending implemented | Controller variety (vis, morph, path, material controllers) unhandled; 5 files are v20.0.0.4. |
| .dds textures | 16,336 | ● ddsfile crate, mipmaps | — |
| .ogg audio | 59,226 | ● rodio vorbis | — |
| .lip lip-sync | 58,750 | ✕ Never parsed | No lip-sync; dialogue mouths are a hardcoded pose override (sequence.rs). |
| .wav audio | 3,276 | ● rodio wav | — |
| .mp3 | 66 in BSAs (+ loose Data\Music in the install) | ✕ rodio built without mp3 feature | Minor in archives; the loose-folder music library is MP3 — combined with unparsed MUSC, the original's music system is effectively absent. |
| .egm / .egt (FaceGen) | 250 / 36 | ● Parsed (facegen.rs) | — |
| .tri (FaceGen) | 49 | ✕ | Minor FaceGen incompleteness. |
| .xml menu definitions | 99 | ◐ ui_xml parses a subset + 1 .tai atlas | Most menus not driven by their XML. |
| .fnt fonts | 8 | ● Parsed (ui/font.rs) | — |
| .bik Bink video | (loose, in install Video) | ○ ffmpeg subprocess | External dependency; not the Bink SDK. |
| .spt SpeedTree | 10 (+ TREE records) | ✕ | Trees render as static NIFs only where present; SpeedTree wind/LOD behaviour absent. |
| .dlodsettings | 28 | ✕ | Distant LOD absent. |
| .dtl / .lst / .psa / misc | ~150 | ✕ | Minor data classes unhandled. |
| fallout.ini / Fallout_default.ini | Original is INI-driven | ✕ No INI reading anywhere | All settings are CLI args / hardcoded constants (e.g. GMST-driven camera values are partially honoured via GMST records instead). |

### 4.1 NIF block-type coverage (of the ~200 types nif.xml defines for this family)

Typed (47): NiNode, BSFadeNode, NiTriShape/Data, NiTriStrips/Data,
BSShader{PPLighting,NoLighting}Property, BSShaderTextureSet,
NiMaterialProperty, NiAlphaProperty, NiStencilProperty, BSXFlags,
NiString/Integer/FloatExtraData, BSBound, NiSkinData/Instance/Partition,
BSDismemberSkinInstance, NiStringPalette, NiTransform{Interpolator,Data,
Controller}, NiControllerSequence, NiBSpline{BasisData,Data,
CompTransformInterpolator}, 17 bhk/hk collision types.

Raw-preserved but semantically absent (verified by grep): NiLODNode,
NiSwitchNode, NiBillboardNode, NiCamera, all NIF lights
(NiPointLight/NiDirectionalLight/NiSpotLight), NiParticleSystem + all
modifiers/emitters, NiTexturingProperty, NiZBufferProperty,
NiVertexColorProperty, NiSpecularProperty, NiWireframeProperty,
NiMorphData/NiGeomMorpherController, NiVisController, bhk constraints
(ragdoll/hinge/…), BSSegmentedTriShape, and the long tail.
Consequences: no LOD switching, no billboards, no in-NIF lights, no
particles, no morph targets in the render path, no physics constraints
from data. (A per-block-type census of the actual 17,172 NIFs — which
of these types really occur in FO3 data and how often — was **not**
measured in this pass and is the first follow-up measurement for
step 6; see §6.)

---

## 5. Runtime / loading behaviour matrix

| Behaviour | Original | Repo | Gap |
|---|---|---|---|
| Plugin set loaded | Fallout3.esm + 5 DLC masters (GOTY default), masters/overrides resolved by load order; user .esp supported | `Fallout3.esm` only, hardcoded filename (viewer init.rs:38) | **All DLC content (213,222 records, 22.9% of the data) is unreachable.** No override semantics: even for Fallout3.esm alone, FormID resolution is single-file. |
| Archives mounted | All 16 BSAs (by INI archive list) | 5 hardcoded names: Meshes, Textures, Misc, Sound, Voices | MenuVoices (38,525 files) + all 10 DLC BSAs (46,757 files) never mounted → their meshes/textures/voices don't exist at runtime. |
| New game | Chargen (birth → G.O.A.T. → vault exit), SPECIAL/perks/tags via AVIF/CLAS/PERK/RACE | `newgame` mode drops into a cell (Vault101d **[STAGED]**) with a name/sex menu | The entire character-creation *data pipeline* is absent because its record types are unparsed. |
| World traversal | Seamless exterior streaming + door loads, persistent world state | Grid streaming skeleton; unload leaves stale physics/scripts (repo M2); door teleports work | Long-distance travel is not reliable; state persistence across unload is undefined. |
| Persistence | FO3SAVEGAME save/load, autosaves | Nothing | A "run" is a fresh viewer session every time. |
| Game clock / timescale | GMST-driven timescale, calendar, schedules keyed to it | Frame-dt simulation (dt clamp fixed **[STAGED]**); PACK schedules parsed | Schedule fidelity depends on clock semantics the repo only approximates. |

---

## 6. Method, confidence, and what was NOT measured

- **Function-cluster sizes are estimates.** With no PDB, only 6,828 of
  49,356 functions carry direct string/API evidence; 15,165 labels come
  from call-graph propagation (neighbourhood inference), and 20,466
  functions (41.47%) are honestly uncategorized — that remainder holds
  much of the ESM/BSA data layer, threading and CRT code. Subsystem
  percentages in §1 are therefore *floors with fuzzy edges*, not exact
  sizes. The record/format censuses (§3/§4), by contrast, are exact
  (exact-EOF walk; name-count-validated BSA parse; full NIF header scan).
- **Repo statuses are code-read, not run-verified.** "Implemented" means
  the code path exists and is data-driven as far as reading shows; no
  claim is made that any system was executed against real data in this
  pass beyond the repo's own tests (99 `#[test]`, mostly synthetic
  fixtures; the one real-data test self-skips without the game and
  covers one interior cell).
- **Not measured (follow-ups for step 6):**
  1. NIF block-type census over the real 17,172 NIFs (which unparsed
     types actually occur, and in which assets).
  2. SCDA opcode census over the real 2,320 SCPT records (which opcodes
     the data actually uses, ranked) and CTDA function-id census over
     all INFO/PACK/terminal conditions — turns §2's gaps into a
     prioritised work list.
  3. Subrecord-level coverage inside the 37 "typed" record parsers
     (unrecognised subrecords are skipped by design; how much data that
     drops per type is unmeasured).
  4. Behavioural spot-checks (run the viewer against measured cases) —
     step 5 is a static comparison by design.

---

## 7. Gap summary — ordered by port criticality

Ordered by "what blocks the game from being Fallout 3 at all" first.
Each item names the evidence; file paths are repo-relative.

### Tier 0 — the game cannot run as Fallout 3 without these

1. **Plugin/load-order layer: only Fallout3.esm loads.**
   (viewer `src/init.rs:36-38`; fo3_esm `master.rs` is single-file.)
   213,222 DLC records (22.9%) unreachable; no masters, no overrides, no
   .esp. Every other system sits on top of this layer.
2. **SCDA bytecode VM is 5 opcodes deep.**
   (`fo3_script/src/vm.rs:912` `execute_bytecode`.) The original runs
   compiled bytecode for all 2,320 SCPT records; the repo's real engine
   is a source-text interpreter for a format the original never
   executes at runtime, and its bytecode path silently stops at the
   first unknown opcode.
3. **CTDA conditions: ≈11 of ~150 functions, rest return `true`.**
   (`fo3_script/src/conditions.rs`.) Dialogue choices, AI packages,
   quest stages and terminal options are all gated by conditions that
   currently auto-pass — behaviour is wrong *silently and everywhere*.
   **[STAGED]** fixes 3 function IDs + voice-type, not the fallback.
4. **No save/load.**
   Zero code, vs. the original's 699-function FO3SAVEGAME system.
   Nothing persists: no quests, inventory, world state, or position
   survives a restart.
5. **No combat.**
   Zero firing/projectile/damage code (viewer), and the data stack is
   unparsed: PROJ 97, EXPL 182, IPCT 110, IPDS 46, CSTY 57, BPTD 46.
   WEAP/AMMO are parsed as inert data. The original's combat cluster is
   1,042 functions incl. V.A.T.S.
6. **Creatures do not exist.**
   CREA (906) + LVLC + RGDL unparsed; ACRE placed-creature refs (4,469)
   have no base-record resolution. Only NPC_/ACHR actors can appear.
7. **World streaming is not trustworthy yet.**
   (repo's own milestone M2: per-grid cell ownership, incomplete
   unload of physics/interactables/scripts, per-load cache resets.)
   The Capital Wasteland cannot be traversed end-to-end reliably.

### Tier 1 — the game runs, but it is not Fallout 3

8. **Pip-Boy absent** (UI cluster share of the original: part of 1,979
   functions). No Stats/Items/Data screens; inventory exists only as a
   VM HashMap + minimal viewer UI.
9. **Character system records unparsed**: RACE 30, AVIF 60, CLAS 55,
   PERK 115, EYES 12, HDPT 61, FACT 451, BPTD 46. No SPECIAL, skills,
   perks, factions, or data-driven chargen — the FaceGen geometry path
   (EGM/EGT) exists but its record stack does not.
10. **Magic/effects stack unparsed**: SPEL 207, MGEF 202, ENCH 139,
    EFSH 68 — chems' and enchantments' effects have no data path
    (ALCH items parse, their effects cannot resolve).
11. **Environment absent**: WTHR 45, CLMT 29, WATR 62 + PWAT 65,
    REGN 170, LGTM 24, IMGS 74 + IMAD 183 (image-space is faked by EDID
    substring matching), LSCR 171, GRAS 16, TREE 9 + .spt.
    No weather, no water, no regions, no real image-space/HDR look.
12. **Renderer feature gaps**: no particles (EFSH + NiParticleSystem),
    no shadow maps, no LOD (NiLODNode + .dlodsettings), no billboards,
    no in-NIF lights, no decals. The original's D3D9/HLSL image-space
    pipeline (HDR) has no counterpart.
13. **NIF semantics**: 47/~200 block types; constraints (ragdoll!)
    unparsed → RGDL data doubly dead; morph controllers unparsed.
14. **Archives mounted 5/16**: MenuVoices (38,525 files) + DLC BSAs
    (46,757 files) invisible at runtime even where parsers exist.
15. **AI package semantics**: priority/schedule/re-evaluation/combat
    behaviours incomplete (repo M3); NPC animation resolution carries
    documented hardcodes (docs/plan.md) that the repo's own rules ban.
16. **Dialogue fidelity**: .lip (58,750 files) unparsed → no lip-sync;
    VTYP records unparsed (voice-type *reference* is **[STAGED]** only);
    TACT talking activators unparsed.
17. **Music system**: MUSC 31 unparsed; loose-folder music is MP3,
    which the rodio build cannot decode; no radio. (Voice/SFX in .ogg
    are fine.)
18. **Minigames & interaction UIs**: lockpicking absent, terminal
    hacking word-game absent, barter absent, container UI minimal.
    NOTE records (1,063 — in-game readable notes) unparsed.

### Tier 2 — fidelity, robustness, and honesty gaps

19. **Bink via external ffmpeg** instead of in-process BinkW32 —
    deployment dependency + approximate timing.
20. **No INI/settings layer**; no gamepad (original imports XINPUT1_3).
21. **Single-threaded runtime** vs. the original's multithreaded
    streaming/Havok — behaviour under load differs. **[STAGED]** adds a
    preload thread only.
22. **Cameras**: CAMS 230 + CPTH 308 unparsed — cinematic/VATS cameras
    have no data path (folds into Tier 0 item 5 for VATS).
23. **Docs overstate the code** (step-6 input, not user-facing here):
    README test claims (67 badge / 44 text) match neither each other
    nor the 99 `#[test]` in the tree; "完全デシリアライズ/完全解析"
    claims vs. 37/91 record types and 47/~200 NIF blocks; roadmap
    marks Phase 10 both delivered and in-progress; knowledge/ gap
    lists are stale in the opposite direction (they call shipped
    systems missing). The only current self-assessment,
    `docs/development_milestones.md` (M0–M6), is **[STAGED]** —
    uncommitted.
24. **Repo hygiene**: 25+ files over the repo's own 400-line limit
    (worst 1,211); leftover `patch*.rs` files at the fo3_script crate
    root; committed run logs (`docs/scene.log`, `tests/e2e_run.log`);
    a parser (OTFT) for a record type that does not exist in FO3 data.

### Explicit non-gaps (verified, do not re-litigate in step 6)

- BSA v104 reading: complete for all 16 archives (all flags, compression
  toggle, embedded names). The gap is *mounting*, not reading.
- ESM low-level walking: complete and lossless for all record types,
  incl. zlib-compressed records. The gap is *typed semantics*, not parsing.
- NIF version targeting: 20.2.0.7 covers 20,738/20,744 files (99.97%).
- DDS textures, Ogg/Wav audio decoding, .fnt fonts, EGM/EGT FaceGen
  data: implemented.
- Winsock code in the original is telemetry remnant — correctly absent.
- No BSA *writing* is needed (the original doesn't write BSAs either).

---

*Inputs: `partA-ghidra.md`, `partA-data.md`, `partB-repo.md` in this
folder; raw exports in `exports/`; PC-side exports and scripts in
`A:\Project\openfo3-re\notes\` and `A:\Project\openfo3-re\staging\`.
`openfo3-newengine` (loose C# tree, no .git) exists on the PC but is not
the repository and is out of scope for this comparison.*
