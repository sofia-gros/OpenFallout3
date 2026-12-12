# OpenFallout3 — OVERSIGHT AUDIT (2026-12-04)

Owner order (12:38 JST): 「他にも見落としが無いか絶対に探してきて」 — hunt
ALL other oversights of the marker kind. The marker miss had a precise
shape: **a whole class of objects whose in-game treatment was never
decided or verified** — phases proved data loads and parses, not how
each class behaves in play (rendered? collides? audible? interactive?
animated?). This audit generalizes that shape over the whole game.

**Method.** Class inventory taken from the DATA (Phase 0/1 censuses,
COMPARISON.md §3/§4), never from memory. Per class: original treatment
(binary/record evidence) vs port treatment today (phase records +
code corroboration). Audit base = port/main @ fa42bbd + phase-branch
STATUS records (11a/11b/11c/crashfix/zfight are round-5 inputs).
Markers + collision census are owned by the playercam lane — consumed
here, not redone.

**Evidence note.** Code corroboration was done on VM-side source
snapshots (playercam-work/esm-src ≈ fa42bbd fo3_esm; p11b-src viewer
extracts; physics-src). A dedicated PC audit clone was created but an
execution-risk flag on that clone operation barred git/build inside
it, so no PC builds/probes were run from it; where a verdict rests on
records-absence it is labelled as such, and the deciding probe is
specified. No fixes were implemented (audit only).

Verdict key: **MATCH** (treatment verified) · **OVERSIGHT** (port
treats it wrong or not at all, and no plan item owns it) ·
**NAMED SEAM** (already recorded with an owner — cited, not
duplicated) · **NOT-IN-PLAY** (editor-only / unused in shipped data,
proven) · **PROBE** (probable oversight; one specified probe decides).

---

## 1. OVERSIGHTS — confirmed (evidence in hand, unowned by any plan)

Severity: **blocks play** / **wrong behaviour** / **cosmetic**.

### O1 — PGRE placed projectiles never spawn · wrong behaviour
410 PGRE records (live placed mines/grenades — e.g. Minefield).
No parser anywhere: zero hits for `PGRE` in the fo3_esm source and
zero mentions in every phase/integration status. The cell loader
extracts REFR/ACHR/ACRE; PGRE placements are skipped entirely, so
placed mines simply do not exist in the port's world.
*Fix shape:* PGRE typed parse + cell extraction alongside ACRE +
spawn as armed projectiles (PROJ/EXPL data already typed, P4/P7).

### O2 — LVLN leveled NPC lists unresolvable · wrong behaviour
186 LVLN records. LVLC (creatures) and LVLI (items) have parsers;
LVLN has none (no lvln.rs, zero status mentions). Any ACHR whose
base is an LVLN cannot resolve to an NPC — those actors are missing
or wrong. ACHR→LVLN population is unmeasured (probe: census ACHR
bases by target signature, the P4 acre-probe pattern).
*Fix shape:* lvln.rs mirroring lvlc.rs + resolution in actor spawn.

### O3 — Encounter zones (ECZN/XEZN) have no consumer · wrong behaviour
ECZN 150 records unparsed; XEZN cell links are among the 561 dropped
CELL subrecords. Typing the drops is owned by 12-J — but 12-J wires
semantics only "where a consumer exists", and **no consumer exists**:
nothing applies encounter-zone level clamping to leveled spawns.
*Fix shape:* ECZN parser + XEZN link + spawn-level consumer
(depends on O2/O1 spawn paths existing).

### O4 — CAMS/CPTH camera data was never produced · wrong behaviour
CAMS 230 + CPTH 308 records: no parser (zero hits in fo3_esm).
PHASE12-PLAN 12-K says "VATS cameras ride Phase 7's CAMS/CPTH
data" — that data does not exist; Phase 7 consumed only WEAP-DNAM
VATS fields. VATS and cinematic camera shots have no data path.
*Fix shape:* CAMS/CPTH parsers + VATS-camera consumer (with 12-K).

### O5 — LSCR load screens absent · wrong behaviour
171 LSCR records, no parser, no status mention. Door/interior
transitions in the original show load screens (art, model, tips);
the port transitions bare. Also observable-timing: load screens are
part of how the original presents streaming cost (cf. 12-H).
*Fix shape:* LSCR parse + transition screen in the viewer.

### O6 — ANIO animated objects resolve to nothing · wrong behaviour
182 ANIO records. ANIO is absent from the models-map target list
(reader.rs `read_all_models_map`: STAT/SCOL/DOOR/ACTI/FURN/CONT/
MSTT/TERM/LIGH/MISC/BOOK/ALCH/KEYM/WEAP/AMMO/ARMO only), so
ANIO-based references get no model entry — invisible — and their
idle animations have no path at all.
*Fix shape:* ANIO in placeable resolution + idle evaluation (12-B).

### O7 — SCOL static collections lose their parts · wrong behaviour
255 SCOL records are treated as single-MODL placeables. SCOL
semantics = part assembly (ONAM part list + per-part placements);
there is no SCOL ONAM handling anywhere in fo3_esm (all ONAM hits
are ARMO/RACE/WTHR). Collections whose geometry comes from parts
render wrong or not at all.
*Fix shape:* SCOL parser expanding parts into the scene build,
as the original flattens collections.

### O8 — The in-game HUD was never owned by any phase · wrong behaviour
No phase, and no PHASE12-PLAN item, owns the HUD. Per
FIRST-SCREEN-PREP's complete behaviour inventory, the only
always-on HUD element in the port is the crosshair (dialogue
subtitles arrived with 11a). The original's HUDMainMenu surface —
HP/AP bars, compass with marker/quest indicators, ammo counter,
sneak/stealth indicator, hit/damage direction markers, discovery
and message popups — has no counterpart system. The 12-GATE
checklist presupposes playable readability but no lane builds it.
*Fix shape:* HUD lane driven by the original's HUD tile XML over
data the port already computes (P9 actor values, P7 ammo/state,
map-marker data).

### O9 — Save/load is unreachable in play · **blocks play**
F5 quicksave / F9 quickload bindings exist but are **verified
no-ops** (FIRST-SCREEN-PREP: "bindings exist in InputManager but
the window input dispatcher has no handler"). fo3_save is proven
at the format layer (V4(a): 10/10 real saves round-trip), and
12-D owns format *semantics* — but no viewer path writes or loads
a game inside a session, and 12-GATE *requires* mid-run saves.
The wiring is owned by nobody.
*Fix shape:* viewer save/load wiring (quicksave/quickload + a
load path at startup/menu) over fo3_save + 12-D state mapping.

### O10 — Radio cannot be switched on in play · wrong behaviour
11b's RadioManager is complete, but PHASE11B-STATUS states "No
UI control calls it yet" — there is no Pip-Boy radio page, so the
player can never tune a station. 12-GATE's checklist requires
Pip-Boy radio use and tracking a station across a cell transition;
no lane owns the wiring.
*Fix shape:* small — Pip-Boy radio page calling the existing
`tune()` API.

### O11 — Sky and weather are never rendered · wrong behaviour
WTHR/CLMT are fully typed (10b: cloud layers, sun, phases,
precipitation data), and 10b explicitly deferred the visual side
("Visual match of weather/water/sky is NOT verified here — that
is Phase 10c's frame differentials"). 10c's record contains no
sky system, and 12-E's arbitration list does not include sky or
weather. Direct visual evidence: the crashfix stage-2 screenshot
of DCWorld08 (stage2_screen2.png) shows a **flat grey void** where
the original shows its sky; the owner's Megaton screenshot shows
the same flat background. No sky dome, cloud layers, sun/stars/
moon, precipitation, or lightning exists in the port.
*Fix shape:* sky/weather render lane on 10b's data layer
(CLMT pick_weather/phase_at already implemented) + 12-E-style
capture arbitration.

### O12 — Water surfaces are never rendered · wrong behaviour
CELL XCLW water height + XCWT → WATR visuals + PWAT are all
parsed (10b), but no renderer record claims a water surface:
10c's feature list has none, and "Water" appears only as a legacy
shader-property variant class. Rivers and the Potomac present
without water. (Records-absence evidence; a shoreline fixed-scene
capture — the 12-E route — confirms in one shot.)
*Fix shape:* water-plane rendering from cell water height + WATR
visual data in the streaming build; arbitration alongside 12-E.

### O13 — Grass / ground cover is never generated · wrong behaviour
GRAS records are typed and LTEX GNAM grass lists are "consumed"
at parse level (10b), but no record shows grass instantiation in
the render/streaming path. FO3 exteriors are grass-covered; the
owner's urban playtest areas (DC, Megaton) would not reveal the
absence — the classic blind-spot shape.
*Fix shape:* grass generation from LAND textures × GRAS density
in the streaming build (SpeedTree-side .spt is separately 12-E.9).

### O14 — Ambient sound has no playback system · wrong behaviour
The audible axis of the marker lesson. Parsed as data but never
played: placed SOUN emitters (REFR→SOUN), REGN RDSD region sound
entries (10b), ASPC interior acoustic presets incl. the ambient
SOUN (11b). The viewer's SoundEngine is dialogue/script-driven;
no record shows ambient beds starting on cell load. Interiors
and exteriors play in silence where the original has machine
hum, wind, and region ambience.
*Fix shape:* ambient system in the viewer audio layer (placed
emitters + region selection + ASPC preset/reverb application).

### O15 — Destructible objects are inert at runtime · wrong behaviour
DEST/DSTD/DSTF data is parsed (P4 shared destructible.rs; 11a
TACT) — health stages, DMDL damaged models, on-death effects.
No record anywhere shows runtime consumption: no per-ref health,
no stage model swaps, no destruction explosion. FO3's cars are
the famous case: in the port they can never burn or explode.
*Fix shape:* destructible state in the world layer (health per
placed ref, stage swaps, EXPL trigger on death) — data is typed.

### O16 — EFSH effect shaders are data-only · cosmetic→wrong behaviour
EFSH (68) typed by 10a as data ("effect sounds/shaders resolve
as data only"); no render consumption appears in 10c or 11
records. Stealth-field shimmer, glow/energy overlays and similar
full-screen/actor effects have no visual path.
*Fix shape:* EFSH application in the render path; small, can
ride 12-B/12-E once named.

### O17 — FLST form lists have no parser · wrong behaviour
306 FLST records; the only fo3_esm reference is a doc comment
(CREA LNAM → FLST). Form lists feed repair lists, leveled-style
selections and script list functions; with no parser, every
consumer that reaches for an FLST finds nothing.
*Fix shape:* FLST parser (LNAM list) + wire the known consumers
(repair, script list functions, CREA leveled factions).

---

## 2. PROBE items — probable oversights, one probe decides each

- **P-A Game clock / timescale in the viewer.** P8 reads
  GameHour/GameDaysPassed from VM globals; 10b climate phases key
  off time of day. But the viewer snapshots (11b app update/mod)
  contain no GameHour/timescale handling, and no status records
  the viewer advancing game time at the original's GMST timescale
  during play (only the Wait key exists). If time is frozen at
  spawn, schedules, weather phases and sun position are frozen
  with it. *Probe:* headless session — read the VM globals before
  and after a fixed frame count; and grep the post-round-5 viewer
  for the clock producer.
- **P-B IDLM idle-marker placements.** PACK INAM resolution is
  proven (P8: idle markers 103/103, "recorded on actor state for
  the render layer"), but IDLM records have no parser and no
  record shows the cell loader extracting IDLM placements — the
  resolved marker may have no position to go to. (Render/collision
  side of markers = playercam's census; this is the AI-target
  side.) *Probe:* count IDLM in cell groups + check the loader's
  extraction list against it.
- **P-C NOTE reading in play.** NOTE is typed incl. voice notes
  (11b); whether activating a note in the viewer presents its
  text/image is unproven (Pip-Boy data/logic exists; its rendering
  feel was out of P9 scope). *Probe:* viewer code path from item
  activation for NOTE bases.
- **P-D MSTT moveable statics' physics.** MSTT (472) resolves as
  a generic placeable model, but physics registration for streamed
  cells covers non-animated items generically (P5 D11) and no
  record distinguishes moveable-static dynamics (the original
  treats MSTT as dynamic props). *Probe:* physics registration
  audit for MSTT-based refs in one cell.
- **P-E DEBR debris sets (46).** IPCT/IPDS are typed (P4);
  impact-debris spawning is unproven and sits next to the known
  decal gap (12-E.6). *Probe:* impact path audit in the combat/
  viewer layer.
- **P-F ADDN addon nodes (41).** Weapon/projectile particle
  addon nodes; muzzle-flash attachment unproven. Cosmetic.
  *Probe:* PROJ/WEAP render path audit.
- **P-G RADS (5 records) — never even identified.** No lane has
  ever stated what RADS is or whether it is observable. Tiny
  population, but "unexamined" is exactly the failure shape.
  *Probe:* one-hour RE identification + treatment decision.
- **P-H DOBJ default objects (1).** The default-object table is
  unparsed; engine/script defaults that read it are unproven.
  *Probe:* xref the table's consumers in the binary vs the VM's
  default handling.
- **P-I MICN menu icons (2).** Unparsed; likely cosmetic via the
  UI icon path. *Probe:* Pip-Boy icon resolution audit (with O8).
- **P-J NAVI (6).** World-map navigation data unparsed; the
  port's Pip-Boy map markers' data source is unproven (REFR
  map-marker records vs NAVI). *Probe:* map-marker provenance
  audit (with O8).

---

## 3. NAMED SEAMS — already owned (cited, not duplicated)

Everything in PHASE12-PLAN.md: 12-A uncategorized sweep (in
flight), 12-B animation interpolator family + BSSegmentedTriShape
skinning + NiVisController, 12-C FaceGen/.tri/lip→morph, 12-D
save payload semantics (V4(b) = owner's call, outside the gate),
12-E renderer arbitration (RenderDoc differentials, IMGS/IMAD
identities, XLOD semantics + *_lod.nif rendering, skinned light
sign, skinned shadow casters, decal projection, DX12 descriptor
heap, main depth precision, .spt/SpeedTree), 12-F seam closing
(classify() proof, special archetypes 1/24/31/34, CLMT TNAM unit,
RDSD normalization, WATR DNAM identities, speech-challenge
formula, TCLF rule, .lip scale constants, INFO DATA bytes 1–3,
KNAM perk gating, player AV store population, SayOnce
persistence, 11c S1–S9, Phase 8 schedule/procedure edges,
exterior-music cell retention, PlayBink numeric params), 12-G
AV TPLT residual + indices 58–61/72, 12-H threading (lane in
flight), 12-I docs hygiene, 12-J residual CELL subrecords
(XEZN/XOWN/XRNK/XCET/XCMT/IMPF typing), 12-K camera/input
(playercam lane in flight — incl. markers and the full collision
census from the owner's 12:35–12:37 instructions).
Plus: zfight main-depth note (= 12-E.8), crashfix DX12 seam
(= 12-E.7), 11c seam S10 (viewer prompt bands wrong vs binary —
flagged by 11c for the integration phase, do not lose it),
Phase 5 residuals (init-path REFR script attachment for world
cells; door transitions not re-running AI/script setup at the
destination — both recorded as pre-existing in PHASE5-STATUS),
Phase 2 script seam-call groups (per-reference inventories,
linked-ref state etc. — recorded, dispatched as explicit seams,
6,491 calls in the sandbox run; they close as the world layer
grows, but no single lane owns the burn-down).

## 4. MATCH — treatment verified (sample of the load-bearing ones)

- **Data layer**: all 91 signatures walk losslessly; typed parse
  0 errors over 932,168 records (round-4 census); drops confined
  to the 12-J family (561 CELL subrecords).
- **Scripts/conditions/packages**: SCDA differential PASS
  (9,992 scripts, 38,703 statements, UNKNOWN 0); CTDA 130/130
  functions, 65,688 conditions, →true fallback deleted; PACK
  evaluation + schedules (P8 reference resolution 0 missing).
- **Combat/AI/character cores**: P7 resolution core (golden
  differential, 299 weapons), P8 packages, P9 NPC_/AV/Pip-Boy
  data+logic, P10a effect resolution (798/806; 8 dangling are the
  data's own), P10b environment data, P10c renderer features
  (particles, billboards, in-NIF lights, shadows, HDR IMGS/IMAD,
  LOD fade), P11a dialogue/voice/.lip data, P11b media + music/
  radio logic, P11c minigame/INI/gamepad logic.
- **World**: streaming ownership/unload integrity (P5 D1–D13,
  cycle tests to baseline), load order + merged index (P1),
  door teleports, save format V4(a) (10/10 real saves
  byte-identical round-trip).
- **Bink**: ffmpeg route decode-verified 35/35; original has no
  movie subtitles (proven) — port matches.

## 5. NOT-IN-PLAY — proven, no work

- OTFT parser: record type occurs 0 times in FO3 data (dead
  code; removal owned by 12-I).
- WTHR INAM: proven unused by the original (10b).
- REGN RDGS: 0 occurrences in data (parsed anyway).
- NiLODNode: 0 blocks in FO3 data (LOD = BSFadeNode + distant
  system, 10c).
- Original's Winsock code: telemetry remnant, correctly absent.

## 6. COVERAGE COUNTS — where the blind spots are measured

| Layer | Exercised | Total | Note |
|---|---|---|---|
| Record parse (census) | 932,168 | 932,168 | 0 parse errors; drops = 561 (12-J) |
| Script differential | 9,992 SCPT | 9,992 | full population |
| Condition differential | 65,688 | 65,688 | full population |
| Package harness | 4,567 PACK | 4,567 | full population |
| ACRE resolution | 4,468 (+1 nameless) | 4,469 | full population |
| Record types with NO typed parser | — | **14 of 91** | PGRE, LVLN, ECZN, LSCR, NAVI, ANIO, DEBR, RADS, ADDN, CAMS, CPTH, DOBJ, MICN, IDLM (+ SCOL/MSTT generic-only) |
| NIF block types typed | 99 | 154 occurring | tail = 12-B |
| Worldspaces entered by running viewer | **3** | 68 | streaming-test worldspace + DCWorld08 + MegatonWorld (owner) |
| Interior cells loaded in automated tests | **1** (Vault101d) | subset of 51,106 CELL | + a handful of DC metro interiors in owner play |
| Exterior streaming cycles | 2 grids, 3 cycles | — | P5; refcount-exact |
| In-game (desktop) verification | owner's sessions today | — | DC walk, Megaton, metro; everything else headless |

The pattern to notice: **data-layer coverage is total; in-play
coverage is three worldspaces and one test interior.** Every
oversight above lives in the gap between those two rows — the
same gap the marker class fell through.

## 7. Viewer-improvisation sweep (beyond playercam's drag-look)

- **Gravity constant**: physics world gravity is a hardcoded
  (0,0,−700) in the port's Rapier world (physics-src world.rs:47);
  no status records its provenance against the original's Havok
  setup. Player grounding is playercam's; the constant's
  arbitration is unowned — candidate for 12-E-style proof.
- **Spawn placement**: the `world` command spawns from CLI grid
  arguments +64-unit camera conventions (F7 refocus teleports to
  scene centre +64) — viewer conveniences with no original
  counterpart; the original's spawn is save/chargen-driven.
  Mostly harmless for a viewer, but it is why "spawn fall" class
  bugs (Megaton) had no original-side spec to check against.
  Playercam owns the fix side.
- **F3 fog toggle / F4 headlight / F2 wireframe**: debug additions
  (owner-approved to keep); noted so the gate's "original
  controls" claim stays honest — 12-K owns the binding census.
- **No other magic-number systems found** in the records: movement
  speeds, camera values and GMST-driven numbers are consistently
  cited to GMST/INI/binary sources in the phase records (P7/P8/
  P11c pattern). The improvisation risk concentrates in the
  viewer shell (spawn, clock — see P-A, debug keys), not in the
  modelled systems.

---

*Audit closes here. Recommended manager actions: file O1–O17 as
named items (O9, O8, O11, O1, O2 are the ones that can still
ambush the gate), schedule the §2 probes as one micro-lane, and
add O8/O9/O10 to the gate's precondition list so the gate cannot
be attempted on a build that cannot save, cannot play radio, and
has no HUD.*
