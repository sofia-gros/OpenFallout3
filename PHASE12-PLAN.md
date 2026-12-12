# OpenFallout3 — Phase 12 Plan (long tail + final gate)

Scoping deliverable, 2026-12-04. Analysis only — no code was changed.
Every item below is sized from a named record (status file, census, or
export), not from the brief's list taken on faith. Items the records
showed to be already closed are listed as closed, with the evidence.

> **Amendment 2026-12-04 (oversight audit).** OVERSIGHT-AUDIT.md
> (owner-ordered after the marker miss) confirmed 17 oversights
> (O1–O17) that no 12-A…12-K item owned, plus 10 probe items
> (P-A…P-J). They are folded in additively as **§12-L** below:
> new lanes **P12-0** and **P12-14…P12-18** in the lane-split
> table (**19 implementation lanes + the gate**), and **O8/O9/O10
> added as explicit preconditions in 12-GATE**. No existing item
> was renumbered or rewritten.
>
> **Amendment #2 2026-12-04 (P12-0 probes complete).** The probe
> micro-lane ran all 10 probes (PROBES-STATUS.md): **1 MATCH**
> (P-D MSTT physics — model-driven registration already treats
> moveable statics as dynamic bodies) and **9 probes confirming
> 10 new oversights, O18–O27**, appended to §12-L below in probe
> order. **O18 (game clock) is added as a fourth 12-GATE
> precondition** (reasoning in 12-GATE). No new lanes were
> needed — every O18–O27 item maps onto an existing lane
> (P12-3/14/15/16/17) — so the lane count is unchanged:
> **19 implementation lanes + the gate**. O23–O27 verified
> against the probes lane completion report (manager-held),
> 2026-12-04.
>
> **Amendment #3 2026-12-04 (owner definition correction —
> supersedes the residue framing).** The owner corrected the
> completion definition (2026-12-04 18:53–18:55 JST): 100% is
> the Horizon/Sunrise standard — the **full function inventory
> at difference zero**. Every function of the original binary
> is in scope: gameplay-reachable or not, nothing is discarded,
> there is no reachability scoping of the function layer, no
> measured-residue category, and no identity-only classification
> as a final state. "Match" means the function's **insides**
> match the original's source — same computation, branches,
> constants and order — not merely the same outputs on tested
> inputs. This amendment supersedes, wherever they appear
> below: 12-A step 5's residue-sampling completion form and
> its "measured bound" (rewritten in place), 12-A step 4's
> observability test for what counts as work (rewritten in
> place), the 12-A deliverable's closure-by-label semantics
> (rewritten in place), and any reading of the P12-1 triage
> verdicts (VERIFIED-owned / NOT-IN-PLAY) as terminal states —
> the triage is a **starting map only**: verdict (i) reads as
> *implemented, body not yet verified*; verdict (ii) reads as
> *not yet read*; verdict (iii) reads as *divergence open*.
> The working ledger for the function pass is
> `FUNCTION-INVENTORY.md` / `FUNCTION-INVENTORY.tsv` (one row
> per function of the binary, with per-row state). 12-GATE
> gains a fifth precondition accordingly (see 12-GATE). The
> lane split, the O-items and the sequencing are unchanged.

**Base for all Phase 12 lanes:** `port/main` after **integration
round 5** (merges 11a `8002e43`, 11b `3cda9db`, 11c (in flight),
crashfix `38ccf84`+`0ab7899`, zfight texel-snapping fix). No Phase 12
implementation lane branches before round 5 lands; the sweep's
analysis pass (12-A, read-only) can start immediately.

**Size key.** PLAN.md's key (S = days, M = 1–3 wk, L = 1–3 mo,
XL = quarter+) was written pre-execution. Observed velocity in
Phases 1–11 ran far ahead of it (PLAN-"L" phases completed inside a
day of continuous lane work). Sizes below therefore give the PLAN
letter **and** a lane-session estimate (one lane running continuously,
PC-side unless stated) so the manager can schedule honestly. The two
genuinely unbounded items (the 12-A function body-match pass,
12-GATE divergences) are flagged as such rather than given
fake precision.

---

## 12-A — Uncategorized-function sweep (20,466 functions, 41.47%)

**Evidence.** `partA-ghidra.md` §method + `exports/func_clusters.tsv`
+ `exports/functions.tsv` + `exports/call_edges.tsv` (measured on the
VM from those exports during this scoping):

| Slice of the 20,466 | Count | Reading |
|---|---:|---|
| Thunks | 320 | Inherit the callee's label mechanically |
| Body ≤ 16 B | 3,953 | Accessors / stubs / CRT glue |
| Body 17–200 B | 14,456 | Small utilities — the bulk |
| Body > 200 B | 2,057 | Real logic; where hidden subsystems live |
| Called directly by ≥1 categorized fn | 4,226 | Boundary set — label by caller context |
| Never called by categorized code | 16,240 | Self-contained islands (whole subsystems) |

Total uncategorized body = 2.26 MB of code. Known residents (per
partA §method): most of the **ESM/BSA data layer** (only 7 + 30
functions carry direct evidence), **threading** (only 5 direct hits;
322 `LeaveCriticalSection` call sites sit in `func_refs.tsv`), and
CRT/library code.

**Approach (designed, in order).**
1. *Mechanical reduction* (scripted, VM): thunks inherit callee
   labels; ≤16 B functions are labelled by their callers' majority
   subsystem or dismissed as accessors. Expected yield: ~4,300
   functions leave the unknown set without human RE.
2. *Island clustering* (scripted, VM): connected components of the
   call graph restricted to uncategorized functions, seeded from the
   4,226 boundary functions and from string-xref anchors. Each island
   gets: size, boundary neighbours' subsystems, string/API evidence,
   and a hypothesis (owned-by-phase-N / CRT-library / new behaviour).
3. *Library identification* (PC, Ghidra batch): run Ghidra's
   FunctionID analyzer over the project to strip CRT/compiler-library
   functions in bulk before any human looks at the residue.
4. *Triage for ownership and order* (corrected by amendment #3):
   every island is work — the triage no longer decides *whether*
   a function counts, only *who owns it and in what order* it is
   body-matched. Cross-check each island against the port to name
   its owner phase and its port counterpart (or record that no
   counterpart exists yet — that is a divergence to file, not a
   dismissal). Islands with plausible observable behaviour still
   become **named mini-phases** (PLAN.md's rule: never a silent
   omission). A phase's differential evidence marks a function
   *implemented, body not yet verified* — it never closes it.
5. *Function body-match pass* (replaces residue sampling,
   amendment #3): every function in the inventory is read in the
   original's source (f3_decomp, cross-checked in Ghidra; the
   binary is canon) and compared against its port counterpart's
   body — computation, branches, constants, order. Sampling may
   still be used to *order* the work; it is not a completion
   form, and no extrapolated bound substitutes for a read
   function. The pass is done when the inventory
   (`FUNCTION-INVENTORY.tsv`) reconciles with zero rows in any
   state other than body-matched (divergences found en route are
   filed, fixed, and the row re-verified).

**Deliverable.** An island catalogue (markdown + updated
`func_clusters.tsv` overlay) assigning every one of the 20,466 an
owner phase and a port counterpart (or a filed no-counterpart
divergence) — a starting map for the step-5 body-match pass, not
a closure. Plus the function inventory ledger itself
(`FUNCTION-INVENTORY.md` / `.tsv`), covering all 49,356
functions of the binary, triage set and phase-owned set alike.

**Size.** Steps 1–3: **S** (scripted; one lane-session). Step 4:
**M** — the catalogue converts the unknown set into a priced
list. Step 5 (the body-match pass): **unbounded, honestly** —
49,356 functions to read and match; it is the long pole of
Phase 12 and is reported by inventory state counts as it moves,
never by a sampled estimate. The mini-phases step 4 spawns are
*not* sized here — that is the point of the sweep.

**Dependencies.** None on round 5 for steps 1–3 (pure
binary-side analysis). Steps 4–5 compare against port bodies, so
they want the post-round-5 tree. **Runs first among Phase 12 lanes**
(PLAN risk R2: a big find reorders everything after it).

**Verification.** The catalogue reconciles to exactly 20,466;
the inventory reconciles to exactly 49,356 with a per-state
count; the sweep is verified complete only when the step-5 pass
reports zero rows not body-matched (see 12-GATE precondition 5).

**Machine.** VM for graph scripting (exports are local); PC for the
Ghidra FunctionID batch (scoped batch job, not interactive).

---

## 12-B — Animation / NIF completion tail

**Evidence.** `phase0/census-nif.md` (full-corpus census) +
PHASE10C-STATUS.md named seams. 10c typed 99/154 occurring block
types and 49,510 blocks byte-exact; the tail is concentrated in the
**interpolator family**, which is why NPCs can still stand in bind
pose: the blocks parse (or are preserved raw) but are not evaluated
by the render/animation path.

| Family | Blocks (NIF + KF) | State |
|---|---:|---|
| NiTransformInterpolator | 10,684 + 96,566 | dispatch arm exists; evaluation untyped in path |
| NiBSplineCompTransformInterpolator | 0 + 73,930 | same |
| NiTransformData | (10c count 61,559) | same |
| NiFloatInterpolator / NiBoolInterpolator | 6,571 + 2,854 | untyped at census |
| NiBlend{Bool,Float,Point3}Interpolator | 5,891 | typed by 10c for particle birth-rate only; general evaluation open |
| NiBoolTimelineInterpolator | 1,146 | untyped |
| NiPoint3Interpolator | 899 + 121 | untyped |
| NiBSpline{Transform,CompPoint3,CompFloat}Interpolator | 246 (KF) | untyped |
| NiVisController | 2,849 | untyped — visibility animation |
| bhkBlendController | 753 | untyped |
| NiGeomMorpherController / NiMorphData | 42 + 42 | untyped → feeds 12-C |
| NiPathInterpolator | 42 | untyped |
| BSTreadTransfInterpolator | 5 (KF) | untyped |
| BSSegmentedTriShape | 1,374 | renders at bind pose; **skinning unimplemented** |
| KF files at v20.0.0.4 | 5 of 3,572 | parser targets 20.2.0.7 only |

Also in the 10c tail: NiAmbientLight collected but not folded into
scene ambient (14 blocks); shader-property variants (Water 26, Sky 6,
TallGrass 14, Tile 46, Lighting30 4).

**Scope.** Type and *evaluate* the interpolator family in the
animation path (transform/float/bool/point3/BSpline + blend
interpolators + NiVisController), BSSegmentedTriShape skinning,
bhkBlendController, the 5 legacy KF files, NiAmbientLight folding.
End state: animated objects and NPCs play their controllers; no
occurring block type in real data is semantically inert.

**Size.** **L** by PLAN key; ~3–5 lane-sessions. Basis: ~15 block
families but one shared evaluation architecture (the KF interp +
blending engine already exists per COMPARISON §4); the volume is
per-family data-layout proof against the corpus (the 10c pattern:
layout proven by exact size equations over all blocks).

**Dependencies.** Post-round-5 tree. Morph controllers (42+42) are
the input to 12-C — sequence 12-B's morph part before 12-C's
differentials, or hand 12-C the parsed layouts as its first step.

**Verification.** Per-family corpus proof (byte-exact parse over
every occurring block, as 10c did); controller-evaluation fixtures
(sampled KF sequences: port pose at time t vs the sequence's key
data); in-game spot check that previously static NPCs/objects
animate (in-game pass, shared with 12-E scheduling).

**Machine.** PC (builds, corpus harnesses, full tests).

---

## 12-C — FaceGen depth + lip→face-morph application

**Evidence.** COMPARISON §4 (.tri: 49 files, unparsed; EGM/EGT
parse), PHASE9-STATUS.md (record side wired: RACE FaceGen sets
FGGS/FGGA/FGTS parsed), PHASE11A-STATUS.md seam 6 (SoundEngine
exposes `current_lip_frame()`; **no production consumer** — applying
phoneme weights to face morphs is explicitly Phase 12), PLAN risk R5
(morph *synthesis* semantics are a proprietary algorithm family —
493-function cluster — and may diverge visibly).

**Scope.** (1) .tri parse + use; (2) morph-synthesis differentials:
sampled NPC_ heads, port face vs original face from the same
EGM/EGT/.tri + RACE inputs; fix divergences in the synthesis path;
(3) wire .lip frames → face morphs in the viewer so dialogue
lip-sync is visible, driven by 11a's `current_lip_frame()` and
12-B's morph-controller evaluation; (4) chargen slider → face
differentials on sampled slider settings.

**Size.** **M**; ~2–3 lane-sessions, with R5 as the stated risk: if
synthesis differentials diverge structurally, this grows toward L
and reports back before growing silently.

**Dependencies.** Post-round-5 tree; 12-B morph layouts (or its own
first step does them — 42+42 blocks only, cheap). Lip wiring needs
11a (in round 5).

**Verification.** Morph differentials on sampled heads (vertex-level
comparison within tolerance, reported numerically); lip-sync
scenario check (a spoken line's phoneme frames produce the matching
mouth poses — frame-sampled comparison against the .lip data
itself); chargen slider fixtures.

**Machine.** PC.

---

## 12-D — Save-format tail (semantics, not framing)

**Evidence.** SAVE-VERIFY-STATUS.md (V4(a) closed: 10/10 real saves
parse and rewrite byte-identically; grammar proven on 1,848/1,848
QUST payloads) + PHASE6-STATUS.md tail list. Framing is done; what
remains is *meaning* for the parts currently preserved verbatim:

- QUST payload f32 section (flags &0x4) and pairs section
  (&0x20000000; keys look like stage indices); stage byte2 / log-entry
  bytes; script tail 8-byte blob.
- Global-data payloads (types 0..11 + 1000) — where GLOB values and
  other global state live (PHASE6: GLOB is not in the change-record
  table).
- Non-QUST change payloads: per-form BLOK payloads beyond QUST/SCPT
  (REFR/ACHR/CELL/actor/process data — the bulk of the original's
  699-function save surface), ExtraDataList per-type payloads
  (~14 types have save code), created/moved-ref initial-data blocks.
- The ×4 count-field mechanism: empirically exact everywhere and
  used as an integrity check, **not yet explained from the binary**.
- File-entry scan header variant (FUN_006dbd30) — matters only for
  a save-browser UI path.
- Engine-side state mapping: the viewer now *has* inventory, actor
  values, cell/world state, weather/time, Pip-Boy state (Phases
  7–11) that Phase 6 could not capture; the tail maps that state
  into the format where the format has a proven slot for it.

**Approach.** Ghidra-first per payload family (producer/consumer
function pairs, as the save-verify lane did for QUST), then extend
fo3_save, then differential: parse → interpret → re-serialize →
byte-identical on the 10 real saves, plus synthetic state fixtures
for families the 10 saves don't exercise.

**Size.** **L** by PLAN key; ~3–4 lane-sessions. Basis: QUST — the
hardest grammar — fell in one lane-session once producer-traced;
the remaining families are more numerous but individually smaller;
the ×4 mechanism is one targeted decompile question.

**Dependencies.** Post-round-5 tree (engine state to map exists
there). Independent of 12-B/C/E.

**Verification.** Byte-identical round-trip retained on all 10 real
saves after each family lands; per-family spec notes citing the
producer/consumer VAs (the save-verify standard).

**Owner-gated, NOT a lane task:** **V4(b)** — a port-written save
loading in the original game. Requires launching the original with
a port-written save; per SAVE-VERIFY-STATUS.md this is the owner's
call and has never been done without him. Listed here so the gate
definition (12-GATE) can reference it; no lane is dispatched on it.

**Machine.** PC (Ghidra + builds/tests); VM can host the
real-save differential scripting over exported fixtures.

---

## 12-E — Renderer arbitration pass (in-game differentials)

**Evidence.** PHASE10C-STATUS.md "RenderDoc / perceptual
differentials — NOT done" + its named seams; CRASHFIX-STATUS.md
(DX12 seam); ZFIGHT-STATUS.md (main depth-buffer note). This is the
pass that converts documented hypotheses into arbitrated facts,
using the original driven to fixed scenes vs the port on the same
scenes.

Items, each with its current state:
1. **RenderDoc frame differentials** — route proven available
   (renderdoccmd 1.47 on the PC; working-copy exe in
   `A:\Project\openfo3-re\bin\`). Capture the original at fixed 3D
   scenes; compare port frames perceptually + pass-by-pass.
2. **IMGS/IMAD field identities** — DNAM identities follow the GECK
   dialog order as a *documented hypothesis*; IMAD DNAM tail and
   IAD-slot ↔ IMGS-field correspondence likewise. Arbitration = the
   captures + targeted in-game IMOD triggers; a remap is a one-line
   accessor change per field if the pass rules otherwise.
3. **XLOD semantics** — 1,255 REFR XLOD values are unit vectors
   (879 distinct, mostly (0,0,1)); viewer LOD fade currently uses
   radius-derived bands as a documented approximation. Arbitrate
   from captures/behaviour; implement the proven semantics
   (distant-LOD *_lod.nif rendering, 1,010 files, belongs with
   this).
4. **Skinned-shader light-direction sign** — pre-existing
   inconsistency (skinned uses −dir, static uses +dir vs the XCLL
   convention); the in-game pass arbitrates which is right.
5. **Skinned shadow casters** — skinned meshes receive but do not
   cast (vertex-format seam in the depth pass).
6. **Decal projection** — placement data collected (21 records /
   427 points); runtime projection onto geometry was deferred "to
   the Phase-7 impact-data pass" and Phase 7 did not land it
   (verified: no decal hits in PHASE7-STATUS/SPEC). Still open.
7. **DX12 descriptor-heap exhaustion** — wgpu DX12 exhausts the
   shader-visible sampler heap on large scenes (thousands of
   per-mesh sampler bind groups; proven deterministic failure in
   CRASHFIX). Fix = bind-group sharing per texture in the render
   layer. Vulkan is the main line (multi-platform requirement);
   this item makes DX12 a working fallback instead of opt-in-only.
   **No DX12-only assumptions may enter the render layer.**
8. **Main depth precision** (ZFIGHT note) — near 1 / far 100,000
   standard Z on Depth32Float; quantum ~0.01 u at conversational
   range, so only ~1 cm-coplanar surfaces can fight. Not the
   owner's bug (that was shadow swimming, fixed); tightening the
   range changes every frame, so it is decided *here*, with
   differential evidence, not ad hoc.
9. **.spt / SpeedTree behaviour** — TREE record side is modelled
   (10b); .spt internals (10 files) and wind/LOD behaviour are
   unimplemented; trees currently render as static NIFs.

**Size.** **L** in aggregate; ~3–5 lane-sessions, splittable:
items 1–4 + 8 are one arbitration lane (capture-driven); item 7 is
an independent render-layer lane; items 5, 6, 9 are small
implementation lanes (S each) gated on the arbitration results
where relevant.

**Dependencies.** Post-round-5 tree. Desktop time on the owner's
PC (original + port driven to fixed scenes) — must be scheduled
around the owner's own playtesting; captures are windowless where
the tooling allows, per standing rules.

**Verification.** Per item: the capture/fixture that arbitrated it,
cited in the status record; frame differentials reported with the
comparison metric, not "looks right".

**Machine.** PC exclusively (RenderDoc, original, builds).

---

## 12-F — Formula & seam closing (Ghidra arbitration of the small print)

A bundle of independent, individually small items — each is a
decompile-or-probe question with a definite answer in the binary.
They parallelize freely as separate micro-lanes. Grouped by source:

**From 10a (effects):**
- `classify()` layer/sign rule is a data-correlated model, not an
  exe proof — arbitrate against the original's ActiveEffect code.
- Special archetypes counted as seams, not implemented: script (1),
  Paralysis (24), CureAddiction (31), RestoreHealthStimpak (34).
  Implement + fixture-verify each.

**From 10b (environment):**
- CLMT TNAM modelled as 10-minute units (strong data evidence, not
  binary-confirmed) — confirm in the clock code; moon-phase unit
  likewise.
- RDSD chance normalization ÷10⁷ measured from data — binary
  confirm.
- WATR DNAM head [f32;4] identities (values match wind/wave
  patterns) — confirm or leave as named hypothesis with the
  differential consequence stated. (WTHR INAM is proven unused —
  closed, no work.)

**From 11a (dialogue):**
- **Speech-challenge exact formula** — core GMST terms exist only
  as exe strings; runtime uses a documented threshold approximation.
  Decompile the dialogue-menu code (function not yet identified —
  finding it is part of the item).
- Failure-line selection rule (TCLF modelling) — arbitrate.
- .lip generic[14..16] scale constants are runtime-initialized BSS
  (VAs 0x0106eac8/ead4/eae0, no static bytes, no .text writers) —
  pinnable only by a V3 probe reading them from the running
  original; do that probe or close as documented-raw.
- INFO DATA bytes 1–3 semantics (preserved raw; byte2 ≥0x80
  correlates with DNAM) — correlate-or-decompile; small.

**From 11a runtime wiring (needs viewer state, not just RE):**
- KNAM perk gating: lines gated on a PERK are offered
  unconditionally because the VM has no player-perk store — wire
  the store (Phase 9 PERK system exists) and gate.
- Player AV store not populated by the chargen path → speech chance
  falls back to neutral 50 — populate from chargen output.
- SayOnce persistence on the player dialogue path (SoundEngine path
  has it; player path tracks only within one conversation).

**From 11c (minigames/settings) — triage of seams S1–S9:**
- Close by decompile: S3 (leveled-terminal RNG raw range,
  FUN_006f4cd0), S5 (bracket-trick choice in the click handler),
  S6 (barter branch direction + which actor's AV), S7 (script-event
  hook FUN_00543420 in price composition — model it or prove its
  effect is unreachable in vanilla data).
- Close by measurement/fixture: S1 (tile-space geometry — arbitrate
  against lockpick_menu.xml template tiles), S2 (pick-health drain
  divisor — caller-context trace), S4 (hacking minimax recursion —
  differential fixtures over likeness partitions).
- Document-and-close: S8 (gamepad table reconstructed — verify
  against the original's bindings behaviour in the input pass,
  12-K), S9 (GMSTs with no consumer found by full xref search —
  already proven non-behaviour; keep exposed in settings).

**From Phase 8 (AI):**
- (specific-time, duration=0) schedule edge (36 records — modelled,
  unproven); day-of-week special values 7–10 mapping; PKW3 field
  semantics; package procedure internals (once-per-day flags,
  interrupt/repath timing, door lock/unlock side effects of PKDT
  flags). Each is a probe/decompile question; live-NPC V3 probes
  are the verification for the behavioural ones.

**From 11b (media), small:**
- Exterior music context: during exterior streaming the current
  cell isn't retained, so music uses the context default outdoors
  (only 7/616 XCMO cells affected, 6 already the default) — retain
  the cell record in the app; S.
- PlayBink numeric script params ignored by the VM queue — all
  observed call sites are modal-to-completion; close by census of
  PlayBink call sites in real SCDA (harness exists) rather than by
  assumption.

**Size.** Aggregate **M**; each micro-item S (hours). The speech
formula and classify() proof are the two largest (decompile hunts).

**Dependencies.** Post-round-5 tree. Independent of 12-B/C/E except
where items touch the same files (dialogue runtime: 11a wiring
items serialize with 12-C's lip wiring on the viewer side).

**Verification.** Per item: the decompile/probe citation that
arbitrated it + the fixture that proves the port now matches;
items closed as "documented" state the measured consequence of the
approximation (the 11c standard).

**Machine.** PC (Ghidra, probes, builds). Fixture scripting can run
on the VM against exported data.

---

## 12-G — AV derivation TPLT-inheritance residual

**Evidence.** PHASE9-STATUS.md: derivation mode residual = 0 at all
13 skill positions, but exact-match is partial — auto-calc NPCs:
untagged exact 88.9%, tagged exact 38.0% (best closed form);
no-TPLT untagged 92.0% vs with-TPLT 87.7%. The residuals are
one-level-step deviations attributed to **GECK template-inheritance
authoring** — i.e. an NPC's stored DNAM was computed from its
template's (TPLT) stats at authoring time, and the port's
derivation doesn't yet resolve the TPLT chain. Also open from
Phase 9: AV indices 58–61 + 72 honestly unresolved (the AV name
table correlation resolved 43 indices by vote; these five resisted).

**Scope.** Resolve TPLT chains in AV/skill derivation (derive from
the template's effective SPECIAL/class/level where the original's
authoring did), re-measure the full population fit; pin indices
58–61/72 via targeted SCDA↔SCTX correlation or exe evidence.

**Size.** **S–M**; 1–2 lane-sessions. Basis: the measurement
harness and population already exist (Phase 9); the work is one
inheritance rule + re-measurement, plus a bounded index hunt.

**Dependencies.** Post-round-5 tree (Phase 9 code is in port/main
since round 3 — this item could technically start pre-round-5, but
keep the single base for bookkeeping).

**Verification.** Population re-measurement with the Phase 9
harness: exact-match rates reported per class (auto-calc ×
tagged/untagged × TPLT/no-TPLT); success = residual explained
(either exact → ~100% on auto-calc, or the remaining deviation
class named with counts, as Phase 9 did for the −10 authoring
artifact).

**Machine.** VM for the population scripting over exported data;
PC for the repo change + test battery.

---

## 12-H — Threading behaviour of the original

**Evidence.** COMPARISON §1: original is multithreaded (Havok MT,
streaming; 322 LeaveCriticalSection call sites; only 5 functions
carry direct threading evidence — the rest hides in 12-A's mass).
Port: single-threaded loop + one preload thread. PLAN Phase 12
names the observable surface: **load hitches, physics ordering**.

**Scope.** Characterize, don't rewrite: (1) which original threads
exist and what they own (from 12-A islands + import surface);
(2) which behaviours are *observable* — streaming hitch profile,
physics step ordering vs render, save/load blocking; (3) targeted
port changes only where an observable behaviour differs (e.g.
streaming hitch pattern during cell transitions), each with a
before/after measurement. Non-observable threading stays
documented as an implementation difference (PLAN §1 explicitly
allows different implementations for identical outcomes).

**Size.** **M**, mostly analysis; implementation contingent on
findings. Explicitly *not* sized as "make the port multithreaded".

**Dependencies.** 12-A island results for the threading cluster;
post-round-5 tree for any port change.

**Verification.** Per claimed observable: the probe/measurement on
the original (ProcMon/Frida/timing) + the port measurement on the
same scenario.

**Machine.** PC (probes on the original); VM for analysis write-up.

---

## 12-I — Docs honesty & repo hygiene

**Evidence.** COMPARISON Tier-2 #23/#24 (baseline @ 58cfc508):
README test claims inconsistent (67 badge / 44 text / 99 actual);
"complete parse" claims vs measured coverage; roadmap contradictions;
25+ files over the repo's own 400-line limit (worst 1,211);
`patch*.rs` leftovers at the fo3_script crate root; committed run
logs (`docs/scene.log`, `tests/e2e_run.log`); dead OTFT parser (a
record type that occurs 0 times in FO3 data). PLAN scheduled this
"early, alongside Phase 1" at size S — **it never ran** (verified:
no hygiene record in any phase/integration status), and every
number above is now stale because Phases 1–11 changed the tree.

**Scope.** Re-measure first (test count, file-length census,
leftover-file census, README/roadmap claims vs the post-round-5
reality), then correct: docs rewritten to measured numbers, files
split to the 400-line rule, leftovers and committed logs removed,
OTFT parser removed (or its removal explicitly decided), roadmap
unified on `docs/development_milestones.md`.

**Size.** **S** for docs + removals; the file-splitting is the
variable part — priced by the re-measurement census (count of
files still over 400 lines on the post-round-5 tree).

**Dependencies.** Post-round-5 tree (numbers must describe the
final tree; running it earlier re-stales them). Serialize against
other lanes' merges — do it in a quiet window or as the last
implementation lane before the gate.

**Verification.** The census scripts re-run clean: 0 files over
the limit (or named exceptions), README numbers equal to measured
counts, full workspace test green after splits/removals.

**Machine.** VM for editing/census scripting; PC for the final
full test battery.

---

## 12-J — Residual data-layer drops (V1 zero-unexplained end state)

**Evidence.** INTEGRATION4-STATUS (CELL residual drops 1,813 at
round 4, itemized as Phase 11 material) + PHASE11B-STATUS (after
11b: remaining CELL drops = XEZN/XOWN/XCET/XCMT/XRNK/IMPF, 561
occurrences — encounter zone / ownership family). PLAN §1 end
state for the data layer: **zero unexplained skipped subrecords**
over all 932,168 records.

**Scope.** Type the remaining CELL subrecord family (XEZN
encounter zone, XOWN/XRNK ownership, XCET, XCMT, IMPF) + any
residue the round-5 harness census shows; wire encounter-zone /
ownership semantics where a consumer exists (ownership already
feeds container crime flags per 11c's model).

**Size.** **S**; basis: 6 subrecord types, 561 occurrences, and the
parser pattern is solved (every previous family closed 0/0 the
same way).

**Dependencies.** Post-round-5 harness census (the round-5
integration produces the exact residual list — this lane consumes
that list, so it starts the moment round 5's verification lands).

**Verification.** Harness esm census over all 6 ESMs: 0 parse
errors, 0 dropped subrecords for every signature — the V1 end
state, reported as the full table.

**Machine.** PC (harness + tests); VM editing under the flock rule
is acceptable for the parser writing itself.

---

## 12-K — Camera & input parity (owner instruction, 2026-12-04)

**Evidence.** Owner instruction recorded in MEMORY.md
(2026-12-04): the port's camera and controls must match the
original 100% — viewer-convenience controls (the current
mouse-**drag** look, no pointer lock) are **not acceptable**;
the original's camera behaviour and default key bindings are in
scope. The current debug keys (F1 help / F2 collision wireframe /
F3 fog / F4 headlight / F7 refocus / F12 free-orbit) may remain
**as additions**. Supporting records: PHASE11C-STATUS item 5
(XInput via XINPUT1_3.DLL, mapping layer implemented; seam S8 =
code→physical table reconstructed, to be verified here) and
COMPARISON §1 (original input = DirectInput + XInput; camera
values partially GMST-driven).

**Scope.** (1) Mouse look per the original (pointer-locked,
original sensitivity/axes behaviour incl. INI/GMST-driven values);
(2) first-person / third-person cameras per the original (POV
toggle behaviour, third-person camera geometry, VATS cameras ride
Phase 7's CAMS/CPTH data); (3) default keyboard/mouse/gamepad
bindings per the original, incl. remapping behaviour; (4) remove
or quarantine every viewer-convenience deviation (drag look,
wheel POV zoom if not original, F7 refocus teleport) — debug keys
stay only where they don't displace an original binding.
(5) Verify 11c's gamepad table against the original's behaviour.

**Size.** **M**; ~2 lane-sessions. Basis: input plumbing exists
(11c gamepad layer, viewer controller); the work is behavioural
fidelity (camera math + bindings census from the original), not
new infrastructure.

**Dependencies.** Post-round-5 tree. **Must land before 12-GATE**
— the gate is played with original controls; a gate passed on
drag-look proves the wrong game feel and would need re-playing.

**Verification.** Binding census: port default bindings vs the
original's (from the exe's binding tables / INI defaults),
presented as a diff table with 0 unexplained rows; camera
behaviour fixtures (mouse delta → view delta; third-person
offset) measured against the original's INI/GMST values; in-game
confirmation pass (shared desktop scheduling with 12-E).

**Machine.** PC.

---

## Closed items (verified, NOT Phase 12 work)

- **Bink** — PLAN risk R4 anticipated an XL research phase or an
  owner-approved deviation. Phase 11b settled it with evidence:
  all 35 videos census'd and decode-verified through the existing
  ffmpeg route (frames == header counts, audio within 0.043 s);
  the original has **no movie subtitles** (proven from the .bik
  structure + exe imports + string evidence), so the port already
  matches. Remaining action is documentary only (state the ffmpeg
  route as the shipped route in the docs pass, 12-I). No lane.
- **ZFIGHT depth item** — the owner's flicker was shadow swimming;
  fixed by texel snapping in the zfight lane (round 5). The main
  depth-buffer question survives only as 12-E item 8.
- **Save header semantics / QUST grammar** — closed by the
  save-verify lane (V4(a)); only the *payload semantics* tail
  (12-D) remains.

---

## 12-L — Oversight items (from OVERSIGHT-AUDIT, 2026-12-04)

Added by the 2026-12-04 amendment (see note at top). The audit
generalized the marker miss — *a whole class of objects whose
in-game treatment was never decided or verified* — over the whole
game and confirmed 17 oversights no 12-A…12-K item owned. Each
entry: what it is, the evidence pointer into OVERSIGHT-AUDIT.md,
a size (PLAN letter + lane-session estimate, per this plan's
convention; basis = the audit's severity + fix shape), its
dependencies, and its verification method. Lane assignments are
in the lane-split table below (P12-14…P12-18; O8/O9/O10 are also
12-GATE preconditions).

### Confirmed oversights

**O1 — PGRE placed projectiles never spawn.** 410 PGRE records
(live placed mines/grenades, e.g. Minefield) have no parser
anywhere; the cell loader extracts REFR/ACHR/ACRE only, so placed
mines do not exist in the port's world. *Evidence:*
OVERSIGHT-AUDIT.md §1 O1. *Size:* **S–M**, ~1 lane-session —
the REFR-family parser pattern is solved and PROJ/EXPL data is
already typed (P4/P7); the work is the typed parse + extraction
alongside ACRE + spawning as armed projectiles. *Dependencies:*
lane P12-15; spawn path shared with O2/O3 (P12-16 consumer side).
*Verification:* census — 410/410 PGRE extracted over all 6 ESMs;
Minefield fixture: placed mines present, armed, and triggered by
proximity as the original's PROJ/EXPL data specifies.

**O2 — LVLN leveled NPC lists unresolvable.** 186 LVLN records
have no parser (LVLC/LVLI do); any ACHR whose base is an LVLN
cannot resolve to an NPC, so those actors are missing or wrong.
The ACHR→LVLN population is unmeasured. *Evidence:*
OVERSIGHT-AUDIT.md §1 O2. *Size:* **S–M**, ~1 lane-session —
`lvln.rs` mirrors the proven `lvlc.rs`; plus the ACHR-base census
(the P4 acre-probe pattern) as the lane's first step.
*Dependencies:* lane P12-15; actor spawn is P8's path.
*Verification:* ACHR bases censused by target signature over the
full population; every LVLN-based ACHR resolves through the
leveled list (resolution differential over all such ACHR).

**O3 — Encounter zones (ECZN/XEZN) have no consumer.** ECZN
(150) is unparsed and XEZN cell links sit in the dropped CELL
family; 12-J types the drops but wires semantics only "where a
consumer exists" — none does, so encounter-zone level clamping
is never applied to leveled spawns. *Evidence:*
OVERSIGHT-AUDIT.md §1 O3. *Size:* **S–M**, ~1 lane-session —
parser is the solved pattern; the consumer is one rule applied
at spawn. *Dependencies:* 12-J's XEZN typing (P12-11) and the
O1/O2 spawn paths (P12-15) must exist first; consumer lands in
P12-16. *Verification:* spawn fixtures — leveled spawns inside
XEZN-linked cells clamp to the zone's levels per the original's
ECZN data, compared against unlinked-cell spawns.

**O4 — CAMS/CPTH camera data was never produced.** CAMS (230)
+ CPTH (308) have no parser. 12-K's scope text assumed "VATS
cameras ride Phase 7's CAMS/CPTH data" — Phase 7 consumed only
WEAP-DNAM VATS fields, so that data does not exist and VATS /
cinematic camera shots have no data path. *Evidence:*
OVERSIGHT-AUDIT.md §1 O4. *Size:* **M**, ~1–2 lane-sessions —
two parsers (solved pattern) plus the VATS-camera consumer,
which is camera work, not data work. *Dependencies:* **12-K /
P12-12** (the running playercam lane owns camera parity; this
item supplies its missing input) — parsers in P12-18, consumer
sequenced with P12-12's VATS work, before the gate.
*Verification:* parser census 230/230 CAMS + 308/308 CPTH, 0/0;
VATS fixture: a VATS shot follows the CAMS/CPTH path the data
specifies.

**O5 — LSCR load screens absent.** 171 LSCR records, no parser,
no status mention. The original shows load screens (art, model,
tips) on door/interior transitions; the port transitions bare.
Also observable timing: load screens are part of how the
original presents streaming cost. *Evidence:*
OVERSIGHT-AUDIT.md §1 O5. *Size:* **M**, ~1–2 lane-sessions —
parser (solved pattern) + a transition screen in the viewer.
*Dependencies:* lane P12-16; coordinate with **12-H / P12-10**
(threading lane in flight) on transition timing so the screen's
presentation matches the original's streaming behaviour.
*Verification:* census 171/171 parsed; door-transition fixture:
the transition presents the LSCR screen the original's data
selects (in-game pass, shared scheduling with 12-E).

**O6 — ANIO animated objects resolve to nothing.** 182 ANIO
records; ANIO is absent from the models-map target list, so
ANIO-based references get no model entry (invisible) and their
idle animations have no path. *Evidence:* OVERSIGHT-AUDIT.md
§1 O6. *Size:* **S–M**, ~1 lane-session — placeable resolution
is small; idle evaluation rides 12-B's engine rather than
building a second one. *Dependencies:* lane P12-16 for
resolution; **12-B / P12-2** for idle evaluation.
*Verification:* census — every ANIO-based reference resolves to
a model entry; in-game spot check that ANIO objects play their
idles (shared in-game pass with 12-B).

**O7 — SCOL static collections lose their parts.** 255 SCOL
records are treated as single-MODL placeables; SCOL semantics
are part assembly (ONAM part list + per-part placements), and
no ONAM handling exists for SCOL — collections whose geometry
comes from parts render wrong or not at all. *Evidence:*
OVERSIGHT-AUDIT.md §1 O7. *Size:* **M**, ~1–2 lane-sessions —
the parser must expand parts into the scene build the way the
original flattens collections; integration with the streaming
build is the bulk. *Dependencies:* lane P12-15; scene build is
P5's architecture. *Verification:* per-SCOL census — every ONAM
part of all 255 collections placed with its transform; render
fixtures on part-built collections vs the original's flattening
(12-E capture route arbitrates disputes).

**O8 — The in-game HUD was never owned by any phase.** The
only always-on HUD element in the port is the crosshair
(dialogue subtitles arrived with 11a). The original's
HUDMainMenu surface — HP/AP bars, compass with marker/quest
indicators, ammo counter, sneak indicator, hit/damage direction
markers, discovery and message popups — has no counterpart
system, and the 12-GATE checklist presupposes playable
readability. *Evidence:* OVERSIGHT-AUDIT.md §1 O8. *Size:*
**L** in aggregate, ~3–4 lane-sessions — a whole surface, but
every data input already exists (P9 actor values, P7 ammo/state,
map-marker data); the work is the HUD tile-XML system + wiring
many small elements. *Dependencies:* lane P12-17; probes
**P-I** (MICN menu icons) and **P-J** (NAVI / map-marker
provenance) feed it, so P12-0 runs first; **GATE
PRECONDITION** (see 12-GATE). *Verification:* HUD element
census — every HUDMainMenu element class either implemented
over its data source or named as absent-with-evidence;
in-game capture arbitration against the original (12-E route).

**O9 — Save/load is unreachable in play. (blocks play)**
F5/F9 bindings exist but are verified no-ops (the window input
dispatcher has no handler). fo3_save is proven at the format
layer (V4(a)) and 12-D owns format semantics, but no viewer
path writes or loads a game inside a session — while 12-GATE
requires mid-run saves. The wiring is owned by nobody.
*Evidence:* OVERSIGHT-AUDIT.md §1 O9. *Size:* **M**, ~1–2
lane-sessions — the format layer is proven; the work is viewer
wiring (quicksave/quickload + a load path at startup/menu) over
fo3_save + the state mapping. *Dependencies:* lane P12-16;
**12-D / P12-4** for the engine-state mapping it persists;
**GATE PRECONDITION** (see 12-GATE). *Verification:* in-session
fixture — quicksave mid-scene, move/change state, quickload,
state compares equal; a save written in play loads from the
startup path; gate checklist item 2 exercised end-to-end.

**O10 — Radio cannot be switched on in play.** 11b's
RadioManager is complete but has no UI caller ("No UI control
calls it yet" — PHASE11B-STATUS); there is no Pip-Boy radio
page, so the player can never tune a station, while the
12-GATE checklist requires exactly that. *Evidence:*
OVERSIGHT-AUDIT.md §1 O10. *Size:* **S**, well under one
lane-session — a Pip-Boy radio page calling the existing
`tune()` API. *Dependencies:* lane P12-16; shares the Pip-Boy
UI surface with **O8 / P12-17** (coordinate file ownership);
**GATE PRECONDITION** (see 12-GATE). *Verification:* tune a
station in play; the station keeps playing and is tracked
across a cell transition (the gate checklist scenario, run as
a fixture first).

**O11 — Sky and weather are never rendered.** WTHR/CLMT are
fully typed (10b, incl. `pick_weather`/`phase_at`) but the
visual side was deferred to 10c's frame differentials, 10c
built no sky system, and 12-E's list omits sky/weather. Direct
evidence: the crashfix stage-2 DCWorld08 screenshot and the
owner's Megaton screenshot both show a flat grey void where
the original shows its sky. No sky dome, cloud layers, sun/
stars/moon, precipitation, or lightning exists in the port.
*Evidence:* OVERSIGHT-AUDIT.md §1 O11. *Size:* **M–L**,
~2–3 lane-sessions — data layer done; a sky/weather render
system (dome, CLMT cloud layers, celestial, precipitation)
plus arbitration. *Dependencies:* lane P12-14; arbitration
captures shared with **12-E / P12-5**. *Verification:*
fixed-scene captures vs the original at matched time/weather
states (12-E route), reported with the comparison metric;
weather-phase fixtures over 10b's `phase_at`.

**O12 — Water surfaces are never rendered.** CELL XCLW water
height + XCWT → WATR visuals + PWAT are all parsed (10b), but
no renderer record claims a water surface; rivers and the
Potomac present without water. (Audit evidence is
records-absence; one shoreline capture confirms.) *Evidence:*
OVERSIGHT-AUDIT.md §1 O12. *Size:* **M**, ~1–2 lane-sessions —
water-plane rendering from cell water height + WATR visual
data in the streaming build. *Dependencies:* lane P12-14;
arbitration alongside **12-E / P12-5**. *Verification:* the
shoreline fixed-scene capture (audit's named probe, now a
fixture); census — every CELL with XCLW renders a surface at
its height with its WATR data.

**O13 — Grass / ground cover is never generated.** GRAS is
typed and LTEX GNAM grass lists are consumed at parse level
(10b), but nothing instantiates grass in the render/streaming
path. FO3 exteriors are grass-covered; the owner's urban
playtest areas (DC, Megaton) would not reveal the absence —
the classic blind-spot shape. *Evidence:* OVERSIGHT-AUDIT.md
§1 O13. *Size:* **M**, ~1–2 lane-sessions — generation from
LAND textures × GRAS density inside the streaming build (the
SpeedTree-side .spt work stays 12-E item 9). *Dependencies:*
lane P12-14. *Verification:* exterior-cell fixtures — grass
instances generated per the cell's LTEX/GNAM lists with counts
reported; capture comparison on a grassland cell.

**O14 — Ambient sound has no playback system.** Parsed as data
but never played: placed SOUN emitters (REFR→SOUN), REGN RDSD
region entries (10b), ASPC interior presets incl. the ambient
SOUN (11b). The viewer's SoundEngine is dialogue/script-driven;
interiors and exteriors play in silence where the original has
machine hum, wind, and region ambience. *Evidence:*
OVERSIGHT-AUDIT.md §1 O14. *Size:* **M**, ~1–2 lane-sessions —
an ambient system in the viewer's audio layer (placed emitters
+ region selection + ASPC preset/reverb application) over data
that is already parsed. *Dependencies:* lane P12-16; 11b's
audio layer is the base. *Verification:* cell-load fixtures —
the expected ambient set per cell (emitters in range, RDSD
selection, ASPC preset) enumerated from data and compared
against what the system starts; interior/exterior/region
transition cases.

**O15 — Destructible objects are inert at runtime.** DEST/
DSTD/DSTF data is parsed (P4, 11a) — health stages, damaged
models, on-death effects — but no runtime consumption exists:
no per-ref health, no stage swaps, no destruction explosion.
Cars can never burn or explode in the port. *Evidence:*
OVERSIGHT-AUDIT.md §1 O15. *Size:* **M**, ~2 lane-sessions —
destructible state in the world layer (health per placed ref,
stage model swaps, EXPL trigger on death); the data is typed,
the runtime is new. *Dependencies:* lane P12-16; EXPL data
from P7/10a. *Verification:* fixture — damage a car-class ref
through its stages to the death explosion, stage swaps
compared against DSTD/DMDL data; census of DEST-carrying refs
covered by the state system.

**O16 — EFSH effect shaders are data-only.** EFSH (68) was
typed by 10a as data ("resolve as data only"); no render
consumption exists. Stealth-field shimmer, glow/energy
overlays and similar effects have no visual path. *Evidence:*
OVERSIGHT-AUDIT.md §1 O16 (severity cosmetic→wrong behaviour).
*Size:* **S**, under one lane-session — EFSH application in
the render path; small enough to ride the renderer-surface
lane once named. *Dependencies:* lane P12-14; rides
**12-B / 12-E** fixtures where effects attach to actors.
*Verification:* effect fixtures (stealth field and one glow
class) — capture comparison against the original via the
12-E route.

**O17 — FLST form lists have no parser.** 306 FLST records;
the only fo3_esm reference is a doc comment. Form lists feed
repair lists, leveled-style selections and script list
functions; every consumer that reaches for an FLST finds
nothing. *Evidence:* OVERSIGHT-AUDIT.md §1 O17. *Size:*
**S–M**, ~1 lane-session — the parser is a simple LNAM list;
the work is wiring the known consumers (repair, script list
functions, CREA leveled factions). *Dependencies:* lane
P12-15; script consumers are P2's VM surface.
*Verification:* census 306/306 parsed; consumer fixtures —
repair list and one script list function resolve through an
FLST to the original's members.

**O18–O27 — probe-confirmed oversights (amendment #2,
2026-12-04).** The P12-0 probes (§ below) decided all 10 audit
probes: P-D returned MATCH (recorded in the probe entry); the
other nine each confirmed oversights, numbered O18–O27 in
probe order. Evidence for each: PROBES-STATUS.md verdict table
+ OVERSIGHT-AUDIT.md §2 probe definitions.

**O18 — The game clock never advances.** No writer of
GameHour/GameDaysPassed exists anywhere except VM init seeds,
script SetGlobal, and tests (workspace-wide `globals.insert`
enumeration); the TimeScale GLOB (30.0) is never read; the VM
seeds (8.0 / 1.0) do not even match the data GLOB initials
(12.0 / 5.0); and GameAction::Wait (T) is bound in input but
consumed nowhere. AI schedules, weather phases, and sun
position are frozen for the whole run. *Evidence:*
PROBES-STATUS.md P-A; OVERSIGHT-AUDIT.md §2 P-A. *Size:*
**M**, ~1–2 lane-sessions — one clock producer in the viewer
update (advance GameHour/GameDaysPassed by dt × TimeScale),
seed correction to the data initials, and a Wait consumer;
systemic reach, small surface. *Dependencies:* lane P12-16;
the Wait input path cross-references **12-K / P12-12**;
**GATE PRECONDITION** (see 12-GATE). *Verification:* headless
session — GameHour/GameDaysPassed advance at the TimeScale
rate from the data initials; Wait advances the clock by the
original's rule; a schedule fixture (a time-keyed PACK) fires
at its hour, and a 10b weather phase boundary is crossed in
play.

**O19 — IDLM idle-marker placements never extracted.** 122
IDLM bases carry **1,417 placements** (Fallout3.esm alone),
but IDLM has no parser and is absent from the models-map
target list, so placements are never extracted; ai.rs stores
PACK INAM's marker ID in `current_idle_marker` and never
resolves it to a position — idle-marker packages cannot send
NPCs anywhere. *Evidence:* PROBES-STATUS.md P-B;
OVERSIGHT-AUDIT.md §2 P-B. *Size:* **S–M**, ~1 lane-session —
parser + loader extraction are the solved pattern; the
consumer is one resolution step in the AI path.
*Dependencies:* parser/extraction in lane P12-15; consumer in
**P12-16**; the render/collision side of markers stays
playercam's census. *Verification:* census — 1,417/1,417
IDLM placements extracted (Fallout3.esm; all-ESM count
reported); fixture — an NPC on an idle-marker package walks
to its marker's position.

**O20 — NOTE content is unreachable in play.** AddNote works
at the VM/inventory level, but PipBoyState is referenced only
inside pipboy.rs and never instantiated by the app (the Tab
handler prints a stub line); the `notes` vec is never
populated; no TNAM/XNAM read path exists in the viewer; and
NOTE is absent from the models-map, so placed notes cannot
resolve a model either. Note text/image/voice content cannot
be read in play. *Evidence:* PROBES-STATUS.md P-C;
OVERSIGHT-AUDIT.md §2 P-C. *Size:* **M**, ~1–2 lane-sessions
— instantiate the Pip-Boy data surface in the app, populate
notes from inventory, wire the TNAM (text) / XNAM (image) /
voice read paths. *Dependencies:* lane P12-17 (the Pip-Boy
surface rides the HUD lane); the NOTE models-map line is
**P12-15**. *Verification:* fixture — pick up each NOTE class
(text / image / voice) and read it in the Pip-Boy: content
matches the record's TNAM/XNAM/voice data; placed notes
resolve models in the world census.

**O21 — Impact data and destruction debris never spawn.**
IPDS is parsed (impact_dataset_map) and carried onto
PROJ/CREA structs but has **zero consumers** — the viewer
never reads the map, and fo3_combat has no debris code and
is not imported by the viewer at all. DEBR records (debris
model sets, e.g. RobotGoreBits01, referenced from BPTD) have
no parser. No impact effects and no destruction/gore debris
ever appear. (The decal sub-part stays with 12-E item 6's
named seam; O21 covers IPCT/IPDS effect spawning + DEBR
sets.) *Evidence:* PROBES-STATUS.md P-E; OVERSIGHT-AUDIT.md
§2 P-E. *Size:* **M**, ~1–2 lane-sessions — DEBR parser
(solved pattern) plus impact/debris consumers, including
wiring fo3_combat into the viewer. *Dependencies:* lane
P12-16; DEBR parser in **P12-15**; destruction-state side
interacts with **O15** (same lane). *Verification:* impact
fixtures per material class — the IPDS-specified effect
spawns on hit; a robot-class kill spawns its DEBR set;
census of DEBR sets parsed 0 dropped.

**O22 — ADDN addon nodes never attach.** No ADDN parser (37
records in Fallout3.esm, 41 total — MPS* particle addons
with MODL+DATA+DNAM), no addon-node block type in fo3_nif,
and no reference in fo3_render: weapon/projectile particle
attachments (flamer addons etc.) never attach. *Evidence:*
PROBES-STATUS.md P-F; OVERSIGHT-AUDIT.md §2 P-F. *Size:*
**S**, under one lane-session — parser + one NIF block type
+ the render attach, all on proven patterns. *Dependencies:*
lane P12-14. *Verification:* census 41/41 ADDN parsed;
flamer-class fixture — the addon's particles attach and
follow the weapon/projectile node (capture via the 12-E
route). Severity is cosmetic.

**O23 — RADS radiation-stage spells never applied.** RADS
Rad1–Rad5 form a tier table — accumulated-radiation
threshold → SPEL formID: 200 (Rad1), 400 (Rad2), 600 (Rad3),
800 (Rad4), 1000 (Rad5). The record is unparsed, and nothing
in the port evaluates the player's rad tier to apply the
spells, so the radiation-stage effects never fire.
*Evidence:* PROBES-STATUS.md P-G; OVERSIGHT-AUDIT.md §2 P-G.
*Size:* **S**, ~1 lane-session — five records; the parser is
the solved pattern and the consumer is a threshold check on
the radiation actor value. *Dependencies:* lane P12-16.
*Verification:* radiation fixtures at each threshold
boundary — crossing 200/400/600/800/1000 applies exactly
the SPEL the RADS row names, and dropping back removes it.
Severity is low (radiation feedback absent).

**O24 — DOBJ default-object table unparsed; engine defaults
unproven.** The DefaultObjectManager table (21 FormID
slots) is unparsed, has zero port consumers, and none of
its slot values appear as hardcodes anywhere in the port —
so the engine's default fallbacks that read it in the
original are unproven: any default the engine sources from
DOBJ (the FaceGen/chargen default forms are the known
consumer class) can silently diverge. *Evidence:*
PROBES-STATUS.md P-H;
OVERSIGHT-AUDIT.md §2 P-H. *Size:* **S–M**, ~1 lane-session
— one record to parse; the work is the consumer audit (xref
the table's consumers in the binary vs the VM's defaults).
*Dependencies:* lane P12-3 (FaceGen owns the principal
consumer class); VM default handling cross-references
**P12-6 / 12-F**. *Verification:* every DOBJ entry mapped to
its consumer(s) with the port's corresponding default shown
equal, or the divergence filed as a named fix inside this
item. Severity is low/latent.

**O25 — MICN menu icons unparsed.** MICN (2 records — the
message icon and the equip-type icon) has no parser, and
there is zero icon resolution in the viewer UI, so the
Pip-Boy icons the original sources from MICN never resolve.
*Evidence:*
PROBES-STATUS.md P-I; OVERSIGHT-AUDIT.md §2 P-I. *Size:*
**S**, well under one lane-session. *Dependencies:* lane
P12-17 (feeds O8, as the audit's probe specified).
*Verification:* icon-resolution audit — every Pip-Boy icon
the original takes from MICN resolves to the same asset in
the port. Severity is cosmetic.

**O26 — Pip-Boy world markers never populate.** The
viewer's `world_markers` is never populated by anything,
and its owning state machine is unwired — so the Pip-Boy
map and the fast-travel list are always empty. The source
should be REFR map-marker data. *Evidence:*
PROBES-STATUS.md P-J; OVERSIGHT-AUDIT.md §2 P-J. *Size:*
**S**, ~1 lane-session — populate from the map-marker REFRs
and wire the owning state machine. *Dependencies:* lane
P12-17 (feeds O8). *Verification:* map fixture — markers
appear on the Pip-Boy map and in the fast-travel list under
the original's conditions (discovery/known states match).
Severity is wrong behaviour.

**O27 — NAVI cross-cell navigation index unparsed.** NAVI
itself (7,198 NVMI + 7,198 NVCI cross-cell door links) is
unparsed; the viewer's NavGraph is per-cell only, so
cross-cell AI travel has no index. *Evidence:*
PROBES-STATUS.md P-J; OVERSIGHT-AUDIT.md §2 P-J. *Size:*
**S–M**, ~1 lane-session — parser plus the cross-cell index
over the per-cell graphs. *Dependencies:* lane P12-16.
*Verification:* census — all NVMI/NVCI parsed; a cross-cell
travel fixture resolves a door-linked path between cells
through the index. Severity is wrong behaviour, latent.

### Probe micro-lane (P12-0) — verdicts before the wave finalizes

The audit's §2 probes (P-A…P-J) are probable oversights that
one specified probe each decides. They run as **one micro-lane,
P12-0 Probes, scheduled FIRST** in the lane split: a probe that
confirms an oversight adds a named O-item (numbered from O18)
before the implementation wave finalizes, instead of ambushing
the gate. Items: **P-A** game clock/timescale in the viewer;
**P-B** IDLM idle-marker placements (the AI-target side of the
marker class; render/collision side is playercam's census);
**P-C** NOTE reading in play; **P-D** MSTT moveable-static
physics; **P-E** DEBR debris sets; **P-F** ADDN addon nodes;
**P-G** RADS identification (5 records, never even identified);
**P-H** DOBJ default-object table; **P-I** MICN menu icons
(feeds O8); **P-J** NAVI / map-marker provenance (feeds O8).
*Size:* **S** aggregate — each probe is the audit's specified
one-shot (a headless session, a census, or a code-path audit);
P-G is capped at a one-hour RE identification. *Verification:*
per probe, a written verdict (MATCH / new O-item / NOT-IN-PLAY)
citing the probe's evidence, appended to the audit's §2 list.

**Verdicts (P12-0 COMPLETE, 2026-12-04 — probe list fully
decided, 10/10; PROBES-STATUS.md).** **P-D MSTT physics —
MATCH:** registration is model-driven, not type-driven —
every non-animated placed ref (MSTT included) flows cell.rs
→ physics_items → build_cell_physics →
extract_collision_data → rigid_body_data_to_rapier, where
mass > 0.0001 becomes a Dynamic body with the NIF's own
mass/damping; the probe test on real MSTT models from
Fallout - Meshes.bsa (Milkbottle01 mass 20.0, ToyCar01 25.0,
CoffeeMug01 10.0, GardenGnome 10.0 — all dynamic) PASSes, so
no O-item arises. The other nine probes each confirmed new
oversights — **P-A → O18, P-B → O19, P-C → O20, P-E → O21,
P-F → O22, P-G → O23, P-H → O24, P-I → O25, P-J → O26 +
O27** — entered above as §12-L O18–O27 (amendment #2). No
probe returned NOT-IN-PLAY.

---

## Lane split & ordering

All lanes branch `port/p12-*` from post-round-5 `port/main`,
local commits only, no pushes (standing rule). PC = owner's
Windows PC (heavy builds/tests, Ghidra, probes, RenderDoc,
in-game); VM = auxiliary (scripting over exports, editing, static
checks, scoped tests under the flock rule).

| Lane | Items | Machine | Parallel with | Serial constraint |
|---|---|---|---|---|
| **P12-0 Probes** | 12-L probes P-A…P-J | PC probes + VM analysis | — (runs FIRST) | Verdicts can add O-items (from O18) before the wave finalizes; P-I/P-J feed P12-17 |
| **P12-1 Sweep** | 12-A steps 1–5 | VM analysis + PC Ghidra batch | everything | Starts NOW (read-only); step 4 wants post-R5 tree |
| **P12-2 Animation** | 12-B | PC | P12-1, 3–8 | Morph layouts precede P12-3 differentials |
| **P12-3 FaceGen** | 12-C | PC | P12-2 (after morph layouts), 4–8 | Lip wiring serializes with P12-6's dialogue-runtime items (same viewer files) |
| **P12-4 Save tail** | 12-D | PC (Ghidra) + VM (differentials) | all except gate | — |
| **P12-5 Arbitration** | 12-E items 1–4, 8 | PC + desktop | P12-7 | Desktop scheduling vs owner's playtest; before gate |
| **P12-6 Seam closing** | 12-F (micro-lanes) | PC Ghidra; VM fixtures | all | Speech formula is the long pole; start early |
| **P12-7 DX12 bind groups** | 12-E item 7 | PC | P12-5 | Render-layer files shared with P12-5 — merge in completion order, expect union conflicts like round 4 |
| **P12-8 Small render** | 12-E items 5, 6, 9 | PC | P12-5/7 | Item 6 (decals) after item 1 captures if projection semantics need them |
| **P12-9 AV residual** | 12-G | VM scripting + PC tests | all | — |
| **P12-10 Threading** | 12-H | PC probes + VM write-up | after P12-1 islands | Depends on P12-1 output for its map |
| **P12-11 Data residue** | 12-J | PC harness; VM editing OK | all | Consumes round-5 census; can start at R5 verification |
| **P12-12 Input/camera** | 12-K | PC | P12-5 (shared in-game pass) | **Before the gate** |
| **P12-13 Hygiene** | 12-I | VM + PC final battery | — | Quiet window / last implementation lane (numbers must describe the final tree) |
| **P12-14 Renderer surface** | 12-L: O11 sky/weather, O12 water, O13 grass, O16 EFSH | PC | P12-5 (shared captures) | Arbitration captures shared with P12-5; before gate |
| **P12-15 Data parsers** | 12-L: O1 PGRE, O2 LVLN, O17 FLST, O7 SCOL | PC harness; VM editing OK | P12-16 (its spawn consumers) | Consumes round-5 census like P12-11; O2's ACHR-base census is its first step |
| **P12-16 Runtime systems** | 12-L: O9 save/load wiring, O10 radio page, O14 ambient sound, O15 destructibles, O3 encounter zones, O5 load screens, O6 ANIO resolution | PC | P12-15, P12-4, P12-11, P12-17 | **O9/O10 are gate preconditions**; O3 after O1/O2 spawn paths + P12-11's XEZN; O6 idle evaluation rides P12-2; O10 shares the Pip-Boy UI surface with P12-17 |
| **P12-17 HUD** | 12-L: O8 | PC | P12-0 (P-I/P-J verdicts), P12-16 | **Gate precondition**; before gate |
| **P12-18 VATS camera data** | 12-L: O4 CAMS/CPTH | PC | P12-12 | Parsers must land before/with P12-12's VATS-camera work |
| **P12-GATE** | below | PC + owner | — | **Last. Depends on all lanes above.** |

**Lane count after the 2026-12-04 amendment: 19 implementation
lanes (P12-0…P12-18) + P12-GATE.**

PC heavy-work rule applies across lanes: builds/full test
batteries on the PC run one lane at a time (standing rule);
analysis, scripting and editing lanes parallelize freely.

---

## 12-GATE — Final gate: full main-quest playthrough (definition)

The port's definition of done (PLAN Phase 12), executed last.
Under amendment #3 (owner, 2026-12-04), "done" is the
Horizon/Sunrise standard: the **full function inventory at
difference zero — bodies included** — in addition to the
differential layers and the playthrough below. "Played through"
means **all** of the following, on the
post-Phase-12 integrated tree, with original camera/controls
(12-K landed):

**Gate preconditions (amendment, 2026-12-04 — OVERSIGHT-AUDIT
O8/O9/O10).** The gate **cannot start** until all three land:
- **O9 — in-play save/load wiring.** Checklist item 2 requires
  saves written mid-run and reloaded; today F5/F9 are verified
  no-ops in the viewer, so on the current build the gate is
  literally un-runnable.
- **O8 — the in-game HUD.** The checklist presupposes a playable,
  readable run (HP/AP, compass, ammo, popups); no lane built the
  HUD, and a gate played without it does not exercise the game
  the original presents.
- **O10 — radio switch-on path.** Checklist item 2 requires
  Pip-Boy radio use and tracking a station across a cell
  transition; 11b's RadioManager has no UI caller, so the item
  cannot be performed until the Pip-Boy radio page lands.

**Amendment #2 (2026-12-04) adds a fourth precondition:**
- **O18 — the game clock.** The gate run is played in real
  time across in-game days, and its checklist families are
  time-keyed: AI packages run on schedules (Phase 8 PACK
  schedule data), weather phases key off time of day (10b's
  `phase_at`), and celestial state follows the hour (O11's
  verification is at matched time/weather states). Today the
  clock never advances — GameHour/GameDaysPassed have no
  producer, the TimeScale GLOB is never read, the VM seeds
  (8.0 / 1.0) do not even match the data initials (12.0 /
  5.0), and the Wait control (T) is bound but consumed
  nowhere, which also breaks the gate's "original controls"
  premise. A gate run on a frozen clock cannot exercise the
  schedule, weather-phase, or day/night checklist items at
  all — they would pass vacuously — so, like O8/O9/O10, O18
  must land before the gate starts, not surface inside it as
  a divergence.

**Amendment #3 (2026-12-04) adds a fifth precondition:**
- **Function inventory at zero difference.** The function
  body-match pass (12-A step 5) must be complete:
  `FUNCTION-INVENTORY.tsv` reconciles to all 49,356 functions
  of the binary with every row in the body-matched state —
  each function's insides (computation, branches, constants,
  order) read in the original's source (f3_decomp / Ghidra;
  the binary is canon) and matched against the port. No row
  may remain merely classified by identity or reachability,
  no measured-residue bound substitutes, and no function is
  out of scope for being unreachable in gameplay. A gate run
  on an unmatched function layer would pass over code nobody
  has read — the failure mode this amendment exists to close —
  so, like O8/O9/O10/O18, the pass must land before the gate
  starts.

1. **Main quest line start-to-finish in the port**: chargen
   (birth → G.O.A.T. → Vault 101 exit) through the full main
   quest chain to the vanilla ending, including the Broken Steel
   continuation to its end (GOTY is the measured target). Every
   quest stage transition must be produced by the game's own
   scripts/conditions running in the port's VM — no console
   stage-setting (the port has no console; advancement by
   SetStage from outside the run invalidates the gate for that
   quest).
2. **Coverage checklist per quest**: dialogue trees entered and
   exited per the INFO selection the original would produce;
   combat encounters resolved; VATS used at least once per major
   encounter class; saves written mid-run and reloaded (port →
   port), including at least one save written before a DLC-area
   transition and loaded after; Pip-Boy used for inventory,
   stats, map, quests, radio; at least one lockpick, one terminal
   hack, one barter, one container interaction per the systems'
   Phase 11 implementations; exterior traversal crossing
   multiple worldspace districts incl. a metro door transition;
   one radio station tracked across a cell transition.
3. **Divergence handling**: every divergence from expected
   original behaviour is filed as a named item with evidence,
   fixed, and the affected quest segment **re-played**. The gate
   is passed only by a run whose divergence list is empty at
   completion — not by a run that merely reached the ending.
4. **V5 scenario suite re-run** on the same tree (chargen
   differential, fixed combat encounter, exterior traversal,
   dialogue-tree walks) as the sampled-behaviour complement to
   the single full run.
5. **Data-layer end state re-confirmed** on the gate tree: V1
   census 0/0 across all signatures (12-J's table), SCDA/CTDA/
   PACK harness differentials green (the round-4 battery,
   re-run), full workspace tests green.

**Explicitly outside the gate** (named so they can't be mistaken
for gate failures or gate passes): V4(b) — port-written save
loading in the original game — remains the owner's call (12-D);
the post-100% enhancement layer (speed/stability tuning, max-LOD
extension, Android) is a separate programme the owner defined
after parity, not part of this gate.

**Size.** The run itself is hours of play; the honest unknown is
the divergence count it surfaces. Budget the gate as a lane of
its own with a fix-and-replay loop, and report divergence counts
as they move — the gate is done when a full run completes with
the list empty, however many loops that takes.
