# P12-0 PROBES — COMPLETE (2026-12-04)

Work tree: A:\Project\openfo3-audit, branch port/audit-oversights @ fa42bbd + probe commit 4df7639
(Integration R4 tip; owner go-ahead 2026-12-04 12:50 JST for this clone).
All 10 probes executed. No shipped behaviour changed; the only code landed is the
P-D probe test (crates/fo3_bsa/tests/probe_mstt.rs, dev-dep on fo3_nif — test-only).
Data evidence from independent raw scans of Fallout3.esm (esm_scan2/3.py, staging),
i.e. not through the port's own parser.

## Verdict table

| Probe | Verdict | Deciding evidence (short) | New O# / severity / owner lane |
|---|---|---|---|
| P-A game clock | **NEW OVERSIGHT** | No writer of GameHour/GameDaysPassed exists except VM init seeds + script SetGlobal + tests (workspace-wide `globals.insert` enumeration); TimeScale GLOB (30.0) never read; VM seeds (8.0 / 1.0) don't even match the data GLOB initials (12.0 / 5.0); GameAction::Wait (T) is bound in input.rs:132 but consumed NOWHERE | **O18** — high (wrong behaviour, systemic: AI schedules, weather phases, sun frozen) — P12-16 (Wait input path cross-ref P12-12) |
| P-B IDLM placements | **NEW OVERSIGHT** | Data: 122 IDLM bases, **1,417 placements** on them (Fallout3.esm alone). Port: no IDLM parser; IDLM absent from `read_all_models_map` target list (reader.rs:424-427) so placements never extracted; ai.rs stores PACK INAM's marker ID in `current_idle_marker` and never resolves it to a position | **O19** — wrong behaviour (idle-marker packages can't send NPCs to markers) — P12-15 (parser/extraction) + consumer P12-16 |
| P-C NOTE reading | **NEW OVERSIGHT** | AddNote works (VM inventory), but: PipBoyState is referenced ONLY inside pipboy.rs (never instantiated by the app; Tab handler just prints "[Pip-Boy] メニュー" — window_input.rs:178-186); `notes` vec never populated; no TNAM/XNAM read path anywhere in the viewer; NOTE absent from models-map so placed notes can't resolve a model either | **O20** — wrong behaviour (note text/image/voice content unreachable in play) — P12-17 (+ models-map line P12-15) |
| P-D MSTT physics | **MATCH** | Registration is model-driven, not type-driven: every non-animated placed ref (MSTT included; MSTT is in the generic placeable list) flows cell.rs → physics_items → build_cell_physics → extract_collision_data → rigid_body_data_to_rapier, where mass > 0.0001 → Dynamic with the NIF's own mass/damping (adapter.rs:191-198). Probe test on real MSTT models from Fallout - Meshes.bsa: Milkbottle01 mass 20.0, ToyCar01 25.0, CoffeeMug01 10.0, GardenGnome 10.0 — all dynamic bodies (probe_mstt.rs, PASS). Data side: 238 MSTT bases / 18,408 placements in Fallout3.esm | — |
| P-E DEBR / impact | **NEW OVERSIGHT** | IPDS *is* parsed (master.impact_dataset_map) and carried onto PROJ/CREA structs, but has ZERO consumers (viewer never reads the map; fo3_combat has no debris code and is not imported by the R4 viewer at all); DEBR records have no parser (data: sets of DATA+MODT debris models, e.g. RobotGoreBits01; BPTD's debris field points at them) → no impact effects and no destruction debris ever spawn. (Decal sub-part stays with 12-E.6's named seam; O21 covers IPCT/IPDS effect spawning + DEBR sets) | **O21** — wrong behaviour (combat impact feedback + gore debris absent) — P12-16 (DEBR parser P12-15) |
| P-F ADDN | **NEW OVERSIGHT** | No ADDN parser (37 records in Fallout3.esm, 41 total: MPS* particle addons w/ MODL+DATA+DNAM); no addon-node block type in fo3_nif; no reference in fo3_render → weapon/projectile particle attachments (flamer addons etc.) never attach | **O22** — cosmetic — P12-14 |
| P-G RADS | **NEW OVERSIGHT** | Identified: Rad1–Rad5, DATA = (threshold u32, SPEL formID): 200→0x32DEF, 400→0x32D
...[truncated 3903 chars]