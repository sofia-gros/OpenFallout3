# Phase 12 Plan Amendment — Status (2026-12-04)

Document work only (VM-side; no git, no builds, no PC). Source:
OVERSIGHT-AUDIT.md (17 confirmed oversights O1–O17, 10 probes
P-A…P-J). Target amended: PHASE12-PLAN.md, additively — a dated
amendment note at the top, a new §12-L, gate preconditions, and
lane-table rows. No 12-A…12-K content renumbered or rewritten.

## What was added

- **§12-L — Oversight items**: one entry per O1–O17 with what it
  is, the evidence pointer into OVERSIGHT-AUDIT.md §1, a size
  (PLAN letter + lane-session estimate; basis = audit severity
  + fix shape), dependencies, and verification method. Plus the
  P-A…P-J probes as a single micro-lane entry whose verdicts can
  add O-items (numbered from O18) before the wave finalizes.
- **Sizes in brief**: O8 HUD is the largest (L, ~3–4 sessions);
  O11 sky/weather M–L (~2–3); O4/O5/O7/O9/O12/O13/O14 M
  (~1–2 each, O15 ~2); O1/O2/O3/O6/O17 S–M (~1 each); O10 and
  O16 S (under one session each).

## Gate preconditions (added to 12-GATE)

The gate **cannot start** until these land:
- **O9 — in-play save/load wiring** (F5/F9 are verified no-ops;
  the gate checklist requires mid-run saves — without this the
  gate is literally un-runnable).
- **O8 — the in-game HUD** (the checklist presupposes a playable,
  readable run).
- **O10 — radio switch-on path** (the checklist requires Pip-Boy
  radio use and tracking a station across a cell transition;
  RadioManager has no UI caller today).

## New lanes (table updated)

- **P12-0 Probes** — P-A…P-J, scheduled **first**.
- **P12-14 Renderer surface** — O11 sky/weather, O12 water,
  O13 grass, O16 EFSH.
- **P12-15 Data parsers** — O1 PGRE, O2 LVLN, O17 FLST, O7 SCOL.
- **P12-16 Runtime systems** — O9, O10, O14 ambient sound,
  O15 destructibles, O3 encounter zones, O5 load screens,
  O6 ANIO resolution.
- **P12-17 HUD** — O8.
- **P12-18 VATS camera data** — O4 CAMS/CPTH (sequenced with
  P12-12, whose 12-K text wrongly assumed this data existed).

**Total after amendment: 19 implementation lanes (P12-0…P12-18)
+ P12-GATE** (was 13 + gate).

## Judgment: which O-items are NOT gate blockers, and why

Only O8/O9/O10 are *start* preconditions. The other fourteen
(O1–O7, O11–O17) should **not** block the gate from starting:
the gate's own design is a fix-and-replay loop whose divergence
list must end empty, so a missing PGRE spawn, an unrendered
water plane, or an inert destructible surfaces as a filed
divergence, gets fixed, and its segment is re-played — the
loop absorbs them. By contrast, without O9/O10/O8 the gate
cannot even *perform* its checklist (no saves to write, no
radio to tune, no HUD to read the run by), so those three are
preconditions rather than divergences. Weakest claims of all:
**O16** (EFSH — cosmetic→wrong behaviour, smallest surface)
and **O5** (load screens — presentational; transitions function
without them); **O13** (grass) is invisible along most of the
urban main-quest path. Caveat: "not a start blocker" is not
"optional" — the plan still makes the gate depend on all lanes,
and none of the fourteen can remain open in a *passing* gate,
whose divergence list must end empty.

---

# Amendment #2 (2026-12-04) — P12-0 probe verdicts folded in

Document work only (VM-side; no git, no builds, no PC).
Source: PROBES-STATUS.md (P12-0 probes lane COMPLETE — all 10
probes executed on the audit clone under the owner's
2026-12-04 12:50 JST go-ahead). Target amended:
PHASE12-PLAN.md, additively — a dated amendment note #2 at
the top, O18–O27 appended to §12-L, the P-D MATCH recorded in
the probe entry, and a fourth gate precondition in 12-GATE.
No existing content renumbered or rewritten.

## Probe outcome: 10/10 decided — 1 MATCH, 9 confirmations

- **P-D MSTT physics — MATCH** (no O-item). Registration is
  model-driven: MSTT refs already become Dynamic bodies with
  the NIF's own mass/damping (probe test on real MSTT models
  PASS). Recorded in §12-L's probe entry.
- The other nine probes confirmed **10 new oversights,
  O18–O27** (P-J produced two), appended to §12-L in probe
  order. **Total O-count is now 27** (O1–O17 + O18–O27). No
  probe returned NOT-IN-PLAY.

## Items added (§12-L O18–O27)

- **O18 — game clock never advances** (P-A). No GameHour/
  GameDaysPassed producer; TimeScale GLOB (30.0) never read;
  VM seeds (8.0/1.0) mismatch the data initials (12.0/5.0);
  Wait (T) bound but consumed nowhere. **M**, ~1–2 sessions.
  Lane P12-16 (Wait path cross-ref P12-12). **Gate
  precondition — see below.**
- **O19 — IDLM placements never extracted** (P-B). 122
  bases / 1,417 placements (Fallout3.esm); PACK INAM marker
  IDs never resolve to positions. **S–M**, ~1. Parser/
  extraction P12-15, consumer P12-16.
- **O20 — NOTE content unreachable in play** (P-C).
  PipBoyState never instantiated; notes vec never populated;
  no TNAM/XNAM read path; NOTE absent from models-map.
  **M**, ~1–2. Lane P12-17 (+ models-map line P12-15).
- **O21 — impact data + DEBR debris never spawn** (P-E).
  IPDS parsed with zero consumers; DEBR unparsed; fo3_combat
  not imported by the viewer. **M**, ~1–2. Lane P12-16
  (DEBR parser P12-15).
- **O22 — ADDN addon nodes never attach** (P-F). 41
  records; no parser, no NIF block, no render reference.
  **S**, <1. Lane P12-14. Cosmetic.
- **O23 — RADS radiation-stage spells never applied** (P-G).
  Rad1–Rad5 form a tier table (rads threshold 200/400/600/
  800/1000 → SPEL formID); unparsed, and nothing evaluates
  player rad tiers to apply the spells. **S**, ~1. Lane
  P12-16. Severity low (radiation feedback absent).
- **O24 — DOBJ default-object table unparsed** (P-H).
  DefaultObjectManager table (21 FormID slots); zero port
  consumers, and none of its slot values appear as hardcodes
  — engine default fallbacks unproven. **S–M**, ~1. Lane
  P12-3. Severity low/latent.
- **O25 — MICN menu icons unparsed** (P-I). 2 records
  (message icon, equip-type icon); no parser, zero icon
  resolution in the viewer UI. **S**, <1. Lane P12-17.
  Cosmetic; feeds O8.
- **O26 — Pip-Boy world markers never populate** (P-J).
  `world_markers` is never populated by anything and its
  owning state machine is unwired → map + fast-travel list
  always empty (source should be REFR map-marker data).
  **S**, ~1. Lane P12-17. Wrong behaviour.
- **O27 — NAVI cross-cell navigation index unparsed**
  (P-J). NAVI itself (7,198 NVMI + 7,198 NVCI cross-cell
  door links) is unparsed; the viewer's NavGraph is per-cell
  only, so cross-cell AI travel has no index. **S–M**, ~1.
  Lane P12-16. Wrong behaviour, latent.

## O18 gate decision: ADDED as fourth precondition

The probes lane's recommendation holds. The gate run is
played across in-game days and its checklist families are
time-keyed — AI package schedules, weather phases (10b
`phase_at`), celestial state (O11 verifies at matched
time/weather) — so a frozen clock makes those items
unexercisable: they would pass vacuously, which is worse
than a divergence. The frozen clock also leaves the Wait
control (an original control) dead, breaking the gate's
"original controls" premise independently. O18 therefore
joins O8/O9/O10 as a **start** precondition in 12-GATE, with
the reasoning recorded there. The other nine new items
(O19–O27) are not start blockers, by the amendment #1
judgment's logic: the gate's fix-and-replay loop absorbs
them as filed divergences, and the gate cannot *pass* with
any of them open.

## Lane count: UNCHANGED — 19 implementation lanes + gate

All five owner lanes named in the probes report were
verified against the lane-split table and **all exist**:
P12-3 (FaceGen — O24), P12-14 (Renderer surface — O22),
P12-15 (Data parsers — O19/O20/O21/O23 parser side),
P12-16 (Runtime systems — O18, O19/O21/O23 consumers, O27),
P12-17 (HUD — O20, O25, O26). No mapping was missing,
so per the amendment rule the lane-split table was not
modified; assignments live in the §12-L entries' dependency
lines and in amendment note #2 at the top of the plan.

## Correction (2026-12-04)

O23–O27 verified against the probes lane completion report
(manager-held), 2026-12-04. Amendment #2 was originally
written from a truncated PROBES-STATUS.md (the file on disk
ends mid-P-G); against the completion report, the O26/O27
contents were swapped (O26 is now the Pip-Boy world-marker
item, O27 the NAVI cross-cell index), O27's owner is
corrected from P12-17 to P12-16, and O23 now carries the
full Rad1–Rad5 tier table. The earlier provenance caveat is
closed by this correction.

