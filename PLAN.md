# OpenFallout3 — Step 6: The Plan to a 100% Port

**Goal (owner's definition): 100% complete match with the original
Fallout 3 = identical behaviour at source-code level** — the same
standard as the owner's Horizon/Sunrise ports, where the original
(Tinkers Java there; **the original binary + its real data here**) is
canon and every dispute is settled by evidence from the original, never
by the port's convenience.

Inputs: `COMPARISON.md` (step 5) and its parts; `PREP.md`;
`SETUP-CHECK.md`. This is a plan only — no code was modified and the
repo tree was not touched in producing it.

Baseline numbers the plan is sized against:

| | |
|---|---|
| Original code | 49,356 functions (36,884 real + 12,472 EH stubs), Ghidra project `fallout3` at `A:\Project\openfo3-re` |
| Original data | 932,174 records / 91 record signatures / 6 masters; 159,155 BSA files / 16 archives; 17,172 NIF + 3,572 KF (99.97% v20.2.0.7) |
| Repo | `A:\Project\OpenFallout3` @ `58cfc508`, 47,285 lines of Rust, 11 crates, 99 tests (mostly synthetic fixtures) |
| Repo coverage today | 37/91 record types typed, 2 generic, 52 absent; NIF 47/~200 block types; SCDA VM = 5 opcodes; CTDA ≈11/~150; save/load and combat = zero code |

Size key used throughout (calendar effort for one focused lane,
including RE + implementation + differential verification — deliberately
coarse): **S** = days · **M** = 1–3 weeks · **L** = 1–3 months ·
**XL** = a quarter or more. These are planning magnitudes, not promises.

---

## 1. The end state: what "100%" concretely means, and how each part is verified

"Identical behaviour at source-code level" does **not** mean identical
machine code, identical internal architecture, or bit-identical floats
in physics. It means: **for every observable behaviour of the original
— what it loads, what it computes, what it shows, what it saves — the
port produces the same result from the same inputs**, and where the
original's behaviour is data-driven, the port is driven by the same
data through equivalent semantics. Rust ownership replacing Gamebryo
allocators, wgpu replacing D3D9, and Rapier replacing Havok are
acceptable *implementations*; different *outcomes* are not.

The verification backbone is **differential testing against the
original and its real data**, in five layers, used by every phase:

- **V1 — Full-data parse equivalence.** The repo's typed parsers are run
  over **all 932,174 records** of all 6 masters; every parsed field is
  checked against ground truth (the lossless low-level walker already
  in the repo, cross-checked against xEdit dumps). Zero unexplained
  skipped subrecords at the end state.
- **V2 — Census-complete execution coverage.** For table-driven systems
  (SCDA opcodes, CTDA functions, NIF block types), a census over real
  data defines the true work list; the end state is 100% of what the
  data actually uses, implemented and differentially exercised — not
  100% of a guessed list.
- **V3 — Dynamic behavioural probes.** Where static RE is ambiguous
  (evaluation order, edge cases, timing), the original is observed
  running: Frida hooks and x32dbg breakpoints on the working copy in
  `A:\Project\openfo3-re\bin\`, ProcMon traces for file/load behaviour,
  RenderDoc captures for the D3D9 pipeline. The probe result is written
  down as a spec note *before* the port's behaviour is changed.
- **V4 — Save round-trips.** The port must (a) load save files produced
  by the original, and (b) produce save files the original loads,
  with field-level equivalence on sampled saves.
- **V5 — Scenario differentials.** Fixed, scripted scenarios (the
  Vault 101 opening sequence, one quest chain end-to-end, one combat
  encounter, one exterior traversal) executed in both engines with
  outcomes compared: quest stages, inventory, positions, damage,
  dialogue choices offered.

Per-subsystem end state:

| Subsystem | "100%" means | Verified by |
|---|---|---|
| Plugin / load order | Same plugin set, same override winner for every FormID, same final record graph as the original for any load order incl. user .esp | V1 over all 6 masters + synthetic override fixtures checked against xEdit's conflict view; ProcMon load traces (V3) |
| ESM record semantics | All 91 signatures typed; every subrecord in real data accounted for (parsed or proven unused-by-engine in RE) | V1 (932,174 records, zero unexplained skips) |
| BSA / VFS | All 16 archives mounted per the original's INI archive list; identical file resolution incl. loose-file override rules | File-resolution differential over all 159,155 entries |
| SCDA script VM | Every opcode used by real SCPT data executes with the original's semantics; no silent truncation, ever | V2 census = 100% coverage; per-opcode differential fixtures; V5 quest scenarios |
| Script functions (~380) | Each function the data calls behaves as the original's, incl. error/edge behaviour | Per-function fixtures; V3 probes for ambiguous ones |
| CTDA conditions (~150) | Every function id used in real data implemented with original semantics; the unimplemented→`true` fallback is **deleted** (unknown id = loud error) | V2 census; INFO/PACK selection differentials (V3/V5) |
| Quests / dialogue | Same INFO selection, same stage/objective progression, same result-script effects | V5; dialogue-tree walks over all 8,542 DIAL / 28,607 INFO |
| AI packages | Same package selection (priority, schedule, conditions), same re-evaluation triggers, same target resolution | V3 probes on live NPCs + V5; schedule sweeps over all 4,567 PACK |
| Save / load | Full FO3SAVEGAME read/write equivalence | V4 both directions |
| Combat / V.A.T.S. | Same hit/damage/critical math, projectile & explosion behaviour, AP costs, VATS targeting and cameras | V3 probes (damage outcomes under controlled stats) + V5 encounter |
| Creatures / actors | CREA/LVLC/RGDL resolved and spawned; ACRE refs (4,469) resolve; same actor assembly as NPC_ path | V1 + spawn census: every ACRE/ACHR in data instantiates |
| Character system | AVIF/CLAS/PERK/RACE/FACT drive SPECIAL, skills, perks, factions, chargen exactly as data says | Chargen scenario differential (V5); GMST/AVIF value fixtures |
| World streaming | End-to-end traversal of the Capital Wasteland with the original's load/unload semantics; no stale physics/scripts after unload | Traversal probes (V5) + soak runs crossing every exterior grid |
| NIF / animation | Every block type occurring in real data has semantics in the render/animation path; KF controllers behave per original | V2 census; NifSkope cross-checks; RenderDoc frame comparisons (V3) |
| Rendering | Same image for the same scene within perceptual tolerance: image-space/HDR pipeline, shadows, water, particles, LOD, billboards, decals | RenderDoc captures of the original vs port frames of identical scenes |
| Audio | Voice/SFX/music/radio behaviour per MUSC/ASPC/SOUN data; lip-sync from .lip drives mouth animation | .lip parse census (58,750 files); playback scenario checks |
| FaceGen | Same face from same morph/texture inputs (EGM/EGT/.tri), chargen sliders per RACE/HDPT/EYES data | Morph differentials on sampled NPC_ heads |
| UI / menus | Pip-Boy (Stats/Items/Data), main menu, lockpick, hacking, barter, container — driven by the game's own tile XML, same interactions | Menu-XML coverage check (99 files); interaction scenarios (V5) |
| Video | .bik playback in-process with original timing (see risk R4 — may end as a documented, owner-approved deviation) | Playback timing comparison |
| Settings | INI-driven configuration read like the original (`Fallout_default.ini` + user INI), GMST honoured everywhere the original honours it | INI fixture differentials |
| Input | Keyboard/mouse + XInput gamepad with original bindings/remapping behaviour | Input scenario checks |

Explicitly **out of the end state** (verified non-gaps from step 5, do
not re-litigate): BSA writing, Winsock telemetry remnants, GFWL/Steam
achievement shells, bit-exact Havok internals (behavioural equivalence
within tolerance is the standard — see risk R1).

---

## 2. Phases, in execution order

### Phase 0 — Measurement (do first; sizes everything else)

**Scope.** The four follow-up measurements step 5 flagged
(`COMPARISON.md` §6), plus the differential-test harness skeleton:

1. **NIF block-type census** over all 17,172 real NIFs (+ 3,572 KF):
   which of the ~200 block types actually occur, in which assets, how
   often. Turns "47/~200" into an exact work list.
2. **SCDA opcode census** over all 2,320 SCPT records: every opcode
   used, ranked by frequency, per-opcode operand shapes.
3. **CTDA function census** over all INFO/PACK/terminal conditions:
   every function id used, ranked.
4. **Subrecord coverage audit** inside the 37 typed parsers: per record
   type, which subrecords occur in real data vs. which the parser
   consumes — the dropped-data list.
5. **Harness skeleton**: a runnable differential runner (parse-all
   records; execute-all-SCPT dry harness; census reporters) that every
   later phase plugs into. Lives in `A:\Project\openfo3-re\staging\`
   until it matures into repo tests.

**RE inputs.** None from Ghidra — this is data-side work against the
real ESMs/BSAs (read via the repo's existing lossless walker) plus
xEdit as cross-check.
**Deliverable.** Four ranked census reports in
`~/workspace/openfallout3/census/` + the harness.
**Verification.** Census totals must reconcile exactly with step 5's
known counts (932,174 records; 2,320 SCPT; 17,172 NIF) — a census that
doesn't reconcile is wrong, not the data.
**Size: S–M.** The walker and BSA reader already exist and are proven;
the work is scripting and reconciliation, not new parsing. M rather
than S because the subrecord audit (4) touches 37 parsers' internals.

> Phase 0 has **no dependency on the staged-changeset decision**
> (§4): it reads game data and the repo, and writes only outside the
> repo tree. It can start immediately under any outcome.

### Phase 1 — Load order & data-layer completeness (Tier-0 #1, #14)

**Scope.** Closes comparison Tier-0 item 1 and Tier-1 item 14:
multi-master loading (Fallout3.esm + 5 DLC), master lists, override
resolution, .esp support, FormID namespacing per plugin; mount **all
16 BSAs** per the original's archive rules; INI-driven archive/plugin
lists (the INI reader itself lands here, minimal form — full settings
fidelity is Phase 11). Every other phase sits on this layer, which is
why it goes first among Tier-0.

**RE inputs.** The original's plugin-loading code is mostly in the
uncategorized function mass (only 7 direct-evidence functions) — RE
here is primarily **behavioural**: ProcMon traces of the original
loading the GOTY set, xEdit's documented override semantics as
cross-check, Ghidra targeted work on the `MASTERFILE:` string's
xref neighbourhood.
**Deliverable.** `fo3_esm` multi-file graph + `fo3_vfs` full mounting;
viewer loads the complete GOTY data set.
**Verification.** V1 over all 6 masters; FormID-resolution differential
vs xEdit on sampled conflicted records; all 213,222 DLC records
reachable; DLC cells load in the viewer.
**Size: L.** The reader is already lossless, but override semantics
touch every record consumer, and correctness is defined by the
original's edge cases (deleted refs, NAVM overrides, CELL/WRLD
persistence flags), each of which must be probed, not assumed.

### Phase 2 — SCDA bytecode VM (Tier-0 #2)

**Scope.** Replace the 5-opcode executor with the full VM the data
actually uses, in census order (Phase 0.2): opcode semantics, operand
decoding, script variables, references, the ~380 script functions on
the bytecode path. The silent-stop behaviour is removed — unknown
opcode becomes a loud, logged error (and, at end state, unreachable).
**Decision recorded here:** the repo's SCTX source interpreter is
*not* the runtime path (the original never executes SCTX); it may be
kept as a debugging aid, clearly quarantined, but no behaviour may
depend on it.

**RE inputs.** Ghidra scripting cluster (74 direct functions,
table-driven — the opcode dispatch table in the binary is the primary
source), plus the SCPT records themselves as the test corpus; Frida
probes on the original for opcodes whose decompilation is ambiguous.
**Deliverable.** `fo3_script` bytecode VM at census-complete coverage.
**Verification.** V2: every SCPT in all 6 masters executes end-to-end
with no unknown opcode; per-opcode fixtures; V5 quest scenarios as
they unlock.
**Size: L–XL.** ~380 functions' worth of semantics, but census ranking
means the long tail is rarely-executed opcodes; the VM core is M, the
function library is what stretches it.

### Phase 3 — CTDA conditions complete (Tier-0 #3)

**Scope.** All condition functions the data uses (Phase 0.3 census;
~150 ids exist, data uses a subset), correct function-id mapping
(the staged changeset already fixes 3 wrong ids — see §4), and
**deletion of the unimplemented→`true` fallback**. Runs **in parallel
with Phase 2** — conditions gate scripts as much as dialogue, and the
two workstreams share only the census.

**RE inputs.** Ghidra condition-function table (the `GetStage >> %0.2f`
-style format strings identify the family), xEdit condition docs as
cross-check, Frida probes for functions whose semantics involve live
game state.
**Deliverable.** `fo3_script/src/conditions.rs` census-complete, no
silent fallback.
**Verification.** V2 census = 100%; INFO-selection differential on
sampled dialogue trees (same topics offered under same state, both
engines).
**Size: M–L.** Each function is small; the cost is verifying semantics
against live state for the stateful ones.

### Phase 4 — Tier-0 data enablers: creatures + combat record families

**Scope.** Typed parsers + semantics for CREA (906), LVLC, RGDL,
ACRE base resolution (4,469 refs) and the combat data stack: PROJ,
EXPL, IPCT, IPDS, CSTY, BPTD. Pure data layer — the behaviour that
consumes it lands in Phases 6–7. Splitting data from behaviour keeps
both verifiable (V1 for data, V3/V5 for behaviour).

**RE inputs.** xEdit record definitions as structural cross-check;
Ghidra record-registration neighbourhoods for field semantics the
editor docs don't cover.
**Deliverable.** All Tier-0 record families typed; creature spawn
census passes (every ACRE resolves to a CREA/LVLC chain).
**Verification.** V1 over the affected signatures; spawn census.
**Size: M.** Record parsing is a solved pattern in this repo (37
precedents); semantics notes per family are the real work.

### Phase 5 — World streaming trustworthiness (Tier-0 #7)

**Scope.** The repo's own M2 defects: per-grid cell ownership,
complete unload (physics bodies, interactables, script state),
per-load cache resets. End state: walk the wasteland end-to-end;
state after unload/reload matches the original's persistence rules.

**RE inputs.** Ghidra world/cell cluster (1,479 functions,
`TESObjectCELL` evidence) for persistence semantics; ProcMon for the
original's streaming file access pattern.
**Deliverable.** Streaming fixes in the viewer; a scripted traversal
test (fixed route crossing many grids, state assertions at waypoints).
**Verification.** Traversal test green; soak run; comparison of which
state survives unload in both engines (V3/V5).
**Size: M–L.** The skeleton exists; correctness here is a swarm of
small ownership bugs, each cheap, collectively slow to flush out.
Can start **in parallel with Phases 2–4** (independent code paths).

### Phase 6 — Save / load (Tier-0 #4)

**Scope.** The FO3SAVEGAME system: format RE, per-form save/load,
ExtraDataList persistence, change flags, save metadata (the save
cluster is 699 functions — the largest single Tier-0 RE target).
Both directions (read original saves; write saves the original reads).

**RE inputs.** Ghidra save/load cluster (direct `FO3SAVEGAME`,
`ExtraDataList::SaveGame` string evidence — high confidence cluster);
real save files produced by the original on the PC as ground truth;
x32dbg/Frida to watch serialization of known state.
**Deliverable.** `fo3_save` (new crate or esm-adjacent module):
reader + writer; viewer save/load UI minimal (slots list — full menu
fidelity rides Phase 9).
**Verification.** V4 both directions on a battery of sampled saves
(opening, mid-quest, combat state, DLC content); field-level diff
reports.
**Size: L–XL.** Format RE is the long pole: hundreds of per-form
persistence paths, and the writer must satisfy the *original's*
loader, which is an unforgiving differential test.

### Phase 7 — Combat & V.A.T.S. (Tier-0 #5)

**Scope.** Firing, projectiles, explosions, impact data, damage model
(weapon/armor/skill/condition inputs), criticals, limb damage via
BPTD, combat styles (CSTY) for NPCs, and V.A.T.S. incl. CAMS/CPTH
camera data. Consumes Phase 4 data.

**RE inputs.** Ghidra combat cluster (1,042 functions, VATS ×189
strings — good evidence), damage-formula probes under x32dbg/Frida
(controlled stats, recorded outcomes).
**Deliverable.** Combat systems in the viewer + physics/projectile
integration; VATS mode end-to-end.
**Verification.** V3 damage-outcome differentials across a stat/weapon
matrix; V5 fixed encounter.
**Size: XL.** This is an entire game system with the deepest
interaction surface (AI, animation, physics, UI, cameras) — the
largest single behaviour phase in the plan.

### Phase 8 — AI package semantics & perception (Tier-1 #15, completes Tier-0 #6 behaviour)

**Scope.** PACK evaluation semantics: priority, schedules against the
real game clock, re-evaluation triggers, target resolution; combat
AI, flee (original evidence: `Ai\FleePackage.cpp`), perception;
removal of the documented NPC-specific animation hardcodes
(docs/plan.md) in favour of data-driven resolution.

**RE inputs.** Ghidra AI cluster (795 functions, source-path strings
anchor Bethesda's module layout); live NPC observation probes.
**Deliverable.** Package engine at data-driven parity; NPC daily
routines run on schedule in the viewer.
**Verification.** Schedule sweeps: for sampled NPCs, package chosen
per hour in port vs original; V5.
**Size: L.** Semantics are many small rules; the clock/schedule
interaction (Phase 1 GMST/timescale correctness) gates full fidelity.

### Phase 9 — Character system, chargen & Pip-Boy (Tier-1 #8, #9)

**Scope.** Record stack RACE/AVIF/CLAS/PERK/EYES/HDPT/FACT/VTYP typed
and wired: SPECIAL, derived stats, skills, perks, factions; the real
chargen pipeline (birth → G.O.A.T. → vault exit) replacing the
name/sex menu; Pip-Boy Stats/Items/Data driven by the game's tile
XML; main menu. FaceGen record-side wiring lands here (geometry path
already exists).

**RE inputs.** Ghidra UI cluster (1,979 functions) + FaceGen cluster
(493); the 99 menu XML files as the UI spec; RenderDoc for Pip-Boy
render behaviour (light, screen effects).
**Deliverable.** Chargen completable start-to-exit; Pip-Boy usable
for inventory/stats/map/quests/radio.
**Verification.** V5 chargen scenario; Pip-Boy screen-by-screen
interaction checklist against the original.
**Size: L.** Broad UI surface, but each screen is shallow; chargen's
script interplay depends on Phases 2–3 being done (they are, by here).

### Phase 10 — Magic/effects, environment & the image (Tier-1 #10, #11, #12)

**Scope.** Three parallel sub-lanes:
- **10a Effects stack**: SPEL/MGEF/ENCH/EFSH semantics (chems,
  enchantments, shader effects).
- **10b Environment**: WTHR/CLMT/WATR/PWAT/REGN/LGTM/GRAS/TREE+.spt —
  weather, water, regions, lighting templates, grass, SpeedTree
  behaviour.
- **10c Renderer features**: particles (NiParticleSystem family from
  the Phase 0 census), shadow maps, LOD (NiLODNode + .dlodsettings),
  billboards, in-NIF lights, decals, and the image-space pipeline
  (IMGS/IMAD real implementation replacing the EDID-substring fake)
  matched against the original's HLSL pipeline.

**RE inputs.** Ghidra D3D9 cluster (563) + the HLSL path strings in
the exe; **RenderDoc captures of the original** as the ground truth
for pipeline order and image-space passes; particles cluster (76
direct, rest in Gamebryo mass).
**Deliverable.** Environment simulation + renderer feature parity.
**Verification.** Frame differentials: identical scene, both engines,
perceptual comparison; weather/water scenario checks.
**Size: XL in aggregate** (each sub-lane L). Rendering parity is
judged perceptually, which makes "done" slower to prove than to reach.

### Phase 11 — Dialogue & media fidelity (Tier-1 #16, #17, #18 + Tier-2 #19, #20)

**Scope.** .lip parsing + lip-sync (58,750 files); VTYP/TACT
completion; MUSC music system + MP3 decoding + radio; NOTE records;
lockpicking, terminal hacking word-game, barter, container UI;
INI/settings full fidelity; gamepad (XInput).

**RE inputs.** Ghidra audio cluster (43 direct — undercount; lip-sync
evidence `%s.lip`), UI cluster for the minigames.
**Deliverable.** The listed systems at scenario parity.
**Verification.** Per-system scenario checks (V5-style); .lip census
parse over all files.
**Size: M–L in aggregate** (each item S–M; lip-sync timing is the
fiddliest).

### Phase 12 — The long tail (Tier-2 + the uncategorized mass)

**Scope, explicitly open-ended:**
- **Uncategorized-function sweep.** 20,466 functions (41.5%) carry no
  subsystem label. As Phases 1–11 complete, their call neighbourhoods
  resolve; the sweep re-runs clustering per phase and mines the
  remainder for any behaviour not yet owned by a phase (the ESM/BSA
  data layer and threading already know they hide there). Any *new*
  behaviour found becomes a named mini-phase, not a silent omission.
- **NIF/KF completion**: census tail (rare block types, morph/vis/path
  controllers, the 5 v20.0.0.4 KF files), bhk constraints incl.
  ragdoll — sized by Phase 0.1, likely L in aggregate.
- **FaceGen depth**: .tri, morph-controller fidelity.
- **Bink**: in-process decoding (see risk R4).
- **Threading behaviour**: streaming/Havok concurrency where it is
  observable (load hitches, physics ordering).
- **Docs honesty & repo hygiene** (Tier-2 #23, #24): README claims
  corrected to measured numbers, roadmap/milestones unified (the
  staged `development_milestones.md` is the base text), 400-line rule
  enforced (25+ files split, worst 1,211), `patch*.rs` leftovers and
  committed run logs removed, dead OTFT parser removed. **Size S** —
  cheap, and scheduled *early* (alongside Phase 1) because every
  later phase reads these docs.
- **Full-game completion run**: the final gate — a complete playthrough
  path (main quest line) executed in the port against the scenario
  checklist, with every divergence filed and fixed. This is the
  port's definition of done, applied last because it exercises
  everything.

**Size: XL, by definition** — this phase is where the unknown
unknowns live (see §5). It shrinks as earlier phases' censuses prove
out; it is not optional padding.

---

## 3. Working method

### 3.1 The per-subsystem loop (every phase, every system)

1. **Decompile** — targeted Ghidra work on the cluster that owns the
   behaviour (project `fallout3` is canon; exports/notes accumulate in
   `A:\Project\openfo3-re\notes\`).
2. **Spec note** — a short markdown note: what the original does,
   inputs/outputs, edge cases, probe results where dynamic checks
   were needed. *No implementation from a guess when the binary can
   be asked.*
3. **Implement** — in the repo, data-driven, no game-specific
   hardcodes (the repo's own AGENTS.md Rule 3, and the owner's
   standing rule from his other ports).
4. **Differential test** — plug into the Phase 0 harness; the relevant
   V1–V5 checks must pass before the item is called done. A claim
   covers only what was actually exercised.

### 3.2 Branch strategy (from `58cfc508`)

- `main` stays a pristine mirror of origin (it is already at
  `origin/main`; nothing is ever committed directly to it).
- One long-lived integration branch: `port/main`, created from the
  post-decision HEAD (see §4).
- One branch per phase: `port/p0-measurement` (scripts only, if they
  enter the repo at all), `port/p1-load-order`, `port/p2-scda-vm`,
  `port/p3-ctda`, … merged into `port/main` when the phase's
  differential checks pass. Phases running in parallel (2∥3, 5, 10a/b/c)
  branch from the same `port/main` point and merge in completion
  order; conflicts are expected to be rare because phases own
  distinct crates/subsystems by design.
- Small commits per loop iteration (decompile→spec→implement→test =
  one or a few commits), so any step can be bisected or reverted
  without unravelling a phase.
- The repo's own rules apply from the first commit: 400-line file
  limit, no hardcoded game data, tests included with the change.

### 3.3 Parallelism

- **Immediately parallel:** Phase 0's four censuses (independent
  scripts); Phase 2 ∥ Phase 3; Phase 5 alongside 2–4; Phase 10's
  three sub-lanes; docs-hygiene (Phase 12 item) alongside Phase 1.
- **Serial by dependency:** Phase 1 before anything that consumes
  records at scale; Phase 4 data before Phase 7 behaviour; Phase 6
  benefits from (but does not require) Phase 2/3 state correctness —
  saves of wrong state are still valid format tests.
- Ghidra decompile passes for *future* phases can run ahead of the
  implementation lane (spec notes are durable; RE is not wasted).

### 3.4 Machine split (owner's standing rules)

- **PC** (owner's Windows machine): Ghidra work, all dynamic probes
  (x32dbg/Frida/ProcMon/RenderDoc), running the original, running the
  port, builds and full test batteries. Heavy work runs one lane at a
  time; everything windowless; the owner is asleep overnight, so full
  PC capacity is authorized until he signals otherwise (gaming =
  light work only).
- **VM** (this agent machine): auxiliary only — census scripting over
  exported data, spec-note and doc writing, code editing, static
  checks, and scoped single-crate tests under the standing lock
  (`flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`,
  private target dir). No heavy/full builds on the VM.
- **Never:** Steam originals are never modified, analysed in place, or
  launched from their directory for RE — working copies in
  `A:\Project\openfo3-re\bin\` only. No registration-required tools
  (IDA Free / Binary Ninja excluded by owner decision; Cheat Engine
  deferred — no clean official binary route). scp/copy sources are
  explicit project paths only; key material is never touched.

### 3.5 Records

Each phase keeps a `STATUS.md`-style trail under
`~/workspace/openfallout3/` (as steps 1–6 did), spec notes live with
the RE workspace on the PC, and census/comparison documents stay the
single source of "what is done" — updated by measurement, never by
impression. Docs inside the repo are corrected to match (Phase 12
hygiene item, pulled forward).

---

## 4. The staged-changeset decision (owner decision pending — plan is startable under all three outcomes)

The tree at `A:\Project\OpenFallout3` carries a **staged, uncommitted
20-file changeset (+772/−113)**: NPC voice-type parsing, CTDA fixes
(GetIsVoiceType + two corrected function ids), script-variable
resolution, GPU skinning buffer fix, viewer preload + loading window,
SFX sink retention, the controller dt-clamp fix, and
`docs/development_milestones.md` — the repo's only current, honest
roadmap (M0–M6). Nothing in it has been touched by steps 1–6.

| Option | What it means | Cost / risk |
|---|---|---|
| **A. Commit it** (recommended) | One commit on a new branch (e.g. `port/staged-changeset`) straight from `58cfc508`, message describing it as the pre-port staged work; `port/main` branches from there | Preserves real fixes (the CTDA id corrections are *correctness* fixes Phase 3 would otherwise redo) and the milestones doc every phase references. Risk: it was never committed by its author, so it may contain half-finished intent — mitigated by committing it *as its own commit*, bisectable and revertible, and by running the repo's 99 tests + the 2 staged controller tests before Phase 1 builds on it |
| **B. Stash it** | `git stash` the index; work proceeds from clean `58cfc508` | Tree is clean and the work is recoverable, but it becomes invisible: Phase 3 would re-derive the CTDA fixes from scratch unless someone remembers the stash, and the milestones doc disappears from the working tree the plan keeps citing. Needs a written pointer (this plan + PREP.md) to be safe |
| **C. Discard it** | Drop the staged changes; tree returns to pristine `58cfc508` | Cleanest base, but destroys ~772 lines including verified-direction fixes and the only honest roadmap; the CTDA id errors (GetScriptVariable at the wrong id) would silently persist into Phase 3's starting point |

**Recommendation: A — commit it as its own commit on its own branch,
before Phase 1.** The changeset is coherent (one theme: voice/dialogue
correctness + viewer robustness + the roadmap doc), its fixes agree
with step 5's independent findings, and committing costs one test run;
both alternatives spend real rework or carry loss risk to save that
one run. If its test run fails, fall back to B (stash) and let Phase 3
cherry-pick from the stash deliberately.

**Startability:** Phase 0 does not touch the repo tree at all, and
Phases 1+ branch from "post-decision HEAD" — whichever of A/B/C the
owner picks, the plan's phase order and content are unchanged; only
the branch point moves (A: the new commit; B/C: `58cfc508`).

---

## 5. Risks and unknowns that could change the order

- **R1 — Havok behavioural equivalence.** The port uses Rapier; the
  original is Havok (2,292 functions). Physics outcomes (collision
  response, ragdoll, constraint solving) may diverge in ways players
  can feel even when data is identical. If Phase 7/12 probes show
  material divergence, a dedicated physics-parity phase (possibly
  constraint/ragdoll-first, since RGDL data is currently dead) gets
  pulled forward. Bit-exact physics is explicitly *not* the standard.
- **R2 — The uncategorized 41.5%.** 20,466 functions are unlabelled;
  step 5 already knows the ESM/BSA data layer, threading and CRT hide
  there, but a whole subsystem could too. Any phase that stalls on
  "the original must do this somewhere" triggers a targeted
  re-clustering; a big find reorders Phase 12 items forward.
- **R3 — Gamebryo streaming/RTTI model.** The port deliberately has no
  NiObject RTTI/refcount runtime. If NIF census + animation work shows
  behaviours that only make sense with the original's object model
  (controller interactions, extra-data semantics), a partial object
  model may need building — that would insert a new L phase before
  Phase 10c.
- **R4 — Bink is proprietary.** The original decodes via BinkW32
  in-process; there is no clean-room Bink decoder in the tree and
  writing one is a research project of its own. Current substitute
  (ffmpeg subprocess) may remain the end state *as a documented
  deviation requiring the owner's explicit sign-off*, or Bink becomes
  an XL research phase. Decide before Phase 11, not during it.
- **R5 — FaceGen internals.** EGM/EGT parse, but the morph *synthesis*
  semantics are a proprietary algorithm family (493-function cluster).
  If differentials show visible divergence, FaceGen becomes its own L
  phase instead of a Phase 9 rider.
- **R6 — Save-format depth.** 699 functions of persistence, including
  per-form change records, is the least-bounded RE target in the plan.
  If the format's long tail (mod-era change flags, co-save data)
  resists, Phase 6 splits: core round-trip first (still Tier-0
  complete for vanilla data), exotic change records to Phase 12.
- **R7 — Two exe versions exist.** The install carries v1.7.0.3
  (analysed, canon) and a v1.7.0.4 backup. All RE canon is 1.7.0.3;
  if the owner ever plays the 1.7.0.4 build, behavioural deltas are
  possible and out of scope until re-based.
- **R8 — The staged changeset's provenance.** Its author intent is
  unknown; if the owner says it was abandoned mid-thought, option B/C
  economics change (§4 recommendation assumes it is wanted work).
- **R9 — Test-corpus asymmetry.** The original cannot be scripted as
  easily as the port (probes are interactive tooling). Differential
  coverage will always be denser on data (V1/V2 — exact) than on live
  behaviour (V3/V5 — sampled). The plan accepts sampled behavioural
  proof + exact data proof as the 100% standard's evidence shape;
  pretending otherwise would be fake precision.
- **R10 — Scope of "the game".** GOTY (5 DLC) is the measured target.
  User mods/.esp *loading mechanics* are in scope (Phase 1); any
  specific third-party mod's content is not.

---

*Next step when execution (step 7) begins: the §4 decision (one owner
tap), then Phase 0 and the docs-hygiene item in parallel — both are
startable immediately, Phase 0 under any §4 outcome.*
