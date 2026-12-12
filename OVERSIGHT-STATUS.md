# OVERSIGHT AUDIT — status (lane started 2026-12-04 12:38 JST)

Owner order: hunt ALL other oversights of the marker kind (whole classes whose
in-game treatment was never decided/verified). Audit + headless probes only,
NO fixes. Deliverable: OVERSIGHT-AUDIT.md (treatment matrix + oversights +
coverage counts).

## Log
- 12:38 lane start. Reading records: PLAYERCAM (markers/collision = owned by
  playercam lane, consume only), COMPARISON.md, PHASE12-PLAN.md seam
  inventory, per-phase STATUS seams.
- Next: class inventory from censuses; parsed-but-unused sweep against code;
  coverage counts; viewer-improvisation sweep.
- 12:5x Records sweep done: COMPARISON (baseline) + all phase STATUS seams +
  PHASE12-PLAN inventory read. Code corroboration on VM-side source
  snapshots (playercam-work/esm-src = fa42bbd-era fo3_esm; p11b-src viewer
  extracts). NOTE: the PC audit clone (A:\Project\openfo3-audit) was created
  but an execution-risk flag on the clone operation bars git/build inside
  it — audit proceeded on records + VM snapshots instead; no PC builds run.
- Confirmed oversights found (not in PHASE12-PLAN): PGRE, LVLN, ECZN
  semantics, CAMS/CPTH, LSCR, ANIO, SCOL parts, HUD class, save/load viewer
  wiring, radio UI wiring, sky/weather visuals, water surfaces, grass,
  ambient sound, destructible runtime, EFSH runtime. Writing deliverable.
- 13:0x DELIVERABLE WRITTEN: OVERSIGHT-AUDIT.md — 17 confirmed oversights
  (O1 PGRE, O2 LVLN, O3 ECZN consumer, O4 CAMS/CPTH, O5 LSCR, O6 ANIO,
  O7 SCOL parts, O8 HUD, O9 save/load wiring [blocks play], O10 radio UI,
  O11 sky/weather render, O12 water render, O13 grass, O14 ambient sound,
  O15 destructible runtime, O16 EFSH runtime, O17 FLST), 10 probe items
  (P-A..P-J), named-seam citations, coverage counts (in-play: 3/68
  worldspaces, 1 test interior vs total data-layer coverage), improvisation
  sweep. Lane complete; no fixes implemented (audit only, per brief).
