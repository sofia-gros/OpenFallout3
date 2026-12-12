# P12-17 — HUD lane (O8 + O26 + O25) — STATUS

Lane: `port/p12-hud` in `A:\Project\openfo3-p12-hud` (local clone of
port/main @ 710d30f). Local commits only, NO push. Started 2026-12-04.
GATE PRECONDITION lane (O8). Headless only — nothing launched on the
owner's desktop.

## Scope
- **O8** — in-game HUD (HP/AP bars, compass w/ marker+quest indicators,
  ammo counter, sneak indicator, message popups, hit/damage direction
  markers) bound to real game state. Data sources traced to the
  binary/data — no self-interpretation.
- **O26** — Pip-Boy world markers + fast-travel list from REFR
  map-marker data (world_markers never populated today).
- **O25** — MICN parser (2 records) + icon resolution in message UI.
- **O20 (Pip-Boy wiring part)** — instantiate PipBoyState in the
  viewer (Tab opens the actual Pip-Boy), populate notes via NOTE
  TNAM/XNAM read path. (NOTE models-map line is P12-15's.)

## Log

### 2026-12-04 — lane start
- Read OVERSIGHT-AUDIT O8/O25/O26, PROBES-STATUS P-C/P-J,
  PHASE12-PLAN §12-L O8/O25/O26 + lane table (P12-17: PC, deps
  P12-0 done, P12-16 shares Pip-Boy surface — coordinate file
  ownership; O10 radio page is P12-16's, NOT this lane).
- Clone A:\Project\openfo3-p12-hud @ 710d30f, branch port/p12-hud,
  clean. VM source snapshot: ~/workspace/openfallout3/p12hud-src/.

## Recon findings (all measured from real data / binary / f3_decomp)

**MICN (O25)** — full-population scan of all 6 ESMs: exactly 2 MICN
records, EDID + ICON only:
- 0x00060C28 MenuIconVaultBoyInPain → `Interface\Icons\Message Icons\glow_message_vaultboy_in_pain.dds`
- 0x00014C82 MenuIconEquipTypeBigGun → `TypeIcons\hot_keys_icon_bigguns.dds`
MESG has NO ICON subrecord (0/672); the message icon is **INAM**
(u32 MICN FormID, present in all 672 MESGs) — 4 MESGs reference
0x00060C28. MESG also carries **TNAM** (f32 display time, 157×).
The port's MesgRecord parses neither INAM nor TNAM (it looks for a
non-existent ICON string). Equip-type icons: binary has
BGSEquipType::GetEquipTypeIcon / GetMenuIconName (hotkey wheel);
the equip-type MICN is keyed by EDID suffix `MenuIconEquipType*`.

**Map markers (O26)** — 270 REFRs with XMRK across 6 ESMs, ALL on
base 0x00000010 (STAT "MapMarker", model Marker_Map.NIF, no MODB).
REFR carries FULL (name), TNAM (u16 type 1..14), FNAM (u8 initial
flags: 0x00 ×224, 0x01 ×38 visible, 0x03 ×7 visible+travel, 0x04 ×1).
Port's RefrRecord parses XMRK/TNAM but NOT FULL/FNAM → add both.

**Compass + discovery (binary-proven, f3_decomp FUN_0064bfd0 =
the original's compass update, plus exe .data reads)**:
- Landmark ticks: every marker of the current worldspace within
  **20000 units** (exe setting @0xF61C5C = 20000); icon =
  discovered ? `Interface\HUD\glow_hud_compass_landmark_discovered.dds`
  : `Interface\HUD\glow_hud_compass_landmark.dds`; hidden outside
  the compass angular window, alpha-faded past fadeStart.
- **Discovery**: dist² < radius², radius = marker base's model
  bound (FUN_004e73d0; ≈0 for Marker_Map.NIF) → fallback setting
  @0xF61C4C = **1000 units**. On discovery: marker becomes
  visible + discovered, HUD message queued: text =
  `"You have discovered" + " " + <name>`, **duration 2.0 s**,
  icon `Interface\Icons\Message Icons\glow_message_map.dds`,
  deduped vs the queue's last text; misc stat +1 (Locations
  Discovered) and a sound fire (sound slot unresolved from the
  file image — seam). GMST iXPRewardDiscoverMapMarker = 10.
- Objective ticks: active quests' displayed objectives → QSTA
  target refs (icon `glow_hud_compass_objective_marker.dds`);
  bearing CLAMPED to the window edge (landmarks hide instead).
  QSTA proven from data: follows QOBJ+NNAM, 8 bytes = target
  FormID + 4 raw tail bytes (tail kept uninterpreted).
  Port's QUST parse drops QSTA → add to QuestObjective.
- Custom marker tick: `glow_hud_compass_pc_marker.dds`, z = player z.
- Actor ticks: icon `glow_hud_tick_mark.dds`; range 1500 units
  interior / 1500×2.0 exterior (exe @0xF5E1F4 / @0xF5E2C0);
  cap 10 ticks (exe @0xF63408); hostile ticks flagged (red in the
  original + sets a "hostile present" flag).

**Player vitals source**: base AVs from Player base record 0x14
via fo3_esm::actor_values::npc_actor_values (the P9 derivation the
condition engine uses; Health AV idx 16, ActionPoints idx 12);
current-value overlays from the two script stores the engines
actually write: SCDA `vm.actor_values_by_index[0x14]` (fn
14/15/385/386) and SCTX `vm.locals["00000014.av.<name>"]`
(SetAV/ModAV/DamageAV in functions/stats.rs). Unifying those
stores is 12-F's named seam — the HUD reads both, SCDA first.

**Inventories**: the LIVE inventory is the VM's (`vm.add_item` —
pickups at action/interact.rs:154, AddItem/AddNote scripts).
Viewer PlayerInventory is fed from it at Pip-Boy open (adapter).

**Messages**: render.rs already draws vm.show_messages[0] as a
modal box and window_input dismisses via digit keys — but ONLY
for MESGs resolvable by EDID; non-box messages and hex-ID
messages can sit in the queue forever (soft-lock shape). This
lane partitions: box messages (MesgRecord::is_message_box) stay
in the modal flow; others move to a corner queue with duration
= TNAM or 2.0 s (the engine's proven transient duration).

**Sneak indicator**: port AI (ai.rs) has NO detection model at
all (grep: zero detection state). Indicator binds to
controller.key_sneak (exists) + a DetectionLevel input that
today can only be Hidden; CAUTION/DANGER/DETECTED levels await
an AI detection model — named seam, not fabricated.

**Ammo**: viewer has no equipped-weapon state and fo3_combat is
not imported (P-E). This lane adds the minimal state the HUD
binds to: EquippedWeaponState resolved from weapon_map (DNAM
ammo_id + DATA clip_size) + VM inventory reserve count; equip
action wired on the Pip-Boy Items page (the original's equip
surface). Firing/reload consumption stays combat's.

**Rendering paths**: bars/rects via HudRenderer::render_rect
(main pass, centre-origin px); text + textured quads via
fo3_render::TextBatch (UiTexture::Image(path) exists → MICN and
compass icons can draw as real DDS from the VFS).

## ▶ LIGHT-MODE RESUME (manager order, 2026-12-04 14:39 JST)
Owner is gaming: coding + differential investigation OK; **NO cargo
build/check/test, NO Ghidra, nothing on screen** — file reads /
transfers / git inspection / edits only. Build steps are recorded as
owed, not run.

- **Resume step 3 ANSWERED (checked 14:4x)**: the step-1 fo3_esm
  commit did **NOT** land. PC clone `git log` top is still 710d30f
  (Integration R5). The step-1 changes are present **uncommitted** in
  the working tree: master.rs, reader.rs, mesg.rs, records/mod.rs,
  quest.rs, refr.rs, types.rs, new micn.rs (+ a 1-line
  fo3_script/src/vm.rs touch). Commit is owed once builds are allowed
  (after re-verifying green — the earlier 75/75 run predates the
  outage; do not commit blind).
- **Resume step 1 DONE in VM snapshot**: lib.rs now re-exports
  `MesgRecord, MicnRecord, NoteContent, NoteKind, NoteRecord,
  QuestTarget` (records) + `pub use actor_values::ActorValueSet`.
  All verified to exist and to be re-exported from `records/mod.rs`.
  Transfer to PC in progress with the viewer files.
- **Resume step 2 DONE**: all 17 fo3_viewer files + the lib.rs fix
  transferred to the PC clone; **SHA-256 verified byte-identical**
  PC↔snapshot for all 18 (hash script:
  `A:\Project\openfo3-re\staging\p12hud_hash.ps1`).

### Manual compile-risk review (light mode, static only) — DONE
Full cross-reference sweep of every new/edited file against the
definitions it calls. Results per named risk spot:

1. **app/hud_render.rs — TWO provable defects found and FIXED**
   (fixed version re-transferred, hash-verified
   `0db3c7e5…`):
   - `use fo3_render::{TextBatch, UiTexture}` would not compile:
     `UiTexture` is exported neither at the `fo3_render` root nor
     from `ui/mod.rs`; the only public path is
     `fo3_render::ui::font::UiTexture`. Import fixed.
   - The `draw_bar` closure + `draw_hud_bars(&mut self,
     &mut RenderPass)` could never satisfy `render_rect`'s
     `&'rpass self` / `RenderPass<'rpass>` unification (the closure
     reintroduces unnameable lifetimes, and the method signature
     tied nothing). Fixed by mirroring the proven
     `render_crosshair` pattern exactly: method is now
     `draw_hud_bars<'rpass>(&'rpass self, &mut RenderPass<'rpass>)`
     and the closure became an associated fn
     `Self::draw_bar<'rpass>(hud: &'rpass HudRenderer, …)`.
     (hud_render.rs is CRLF — the splice was done byte-exact.)
   - Everything else in the file verified: TextBatch method
     signatures (add_text/add_rect/add_textured_rect/set_texture),
     `measure_text_width`, `UiRenderer::font()`, OrbitCamera
     `forward_vector()`, PipBoyState/PipStatsData field shapes.
2. **app/state.rs open_pipboy — CLEARED, no defect.** The flagged
   disjoint borrow is safe as written: the `refresh_items` closure
   captures only the local `catalog_ctx` clone (not `self`), and
   receiver/argument borrows are field-disjoint. All callees
   verified: refresh_items/refresh_quests/refresh_notes
   signatures, `EsmMasterContext: Clone`, vm.inventory /
   quest_manager / show_messages types, QuestRecord /
   QuestObjective / QuestTarget fields, `AV_INDEX_TABLE:
   &[(&str, u32)]` loop bindings, RadioManager stations /
   current_station_name, controller + character-controller +
   PlayerActor fields, PlayerInventory add_item/iter.
3. **hud_tests.rs — CLEARED statically.** Every API reference
   verified (initialize_master_context, find_cells_for_target
   3-tuple, execute_statement Result/Option<FormId>,
   equip_type_name Option<&str>, MicnRecord.edid, MesgRecord
   editor_id/buttons, WeapRecord clip_size u8, NoteRecord
   form_id/content, VFS read/all_file_paths, ViewerTarget::World,
   `#[cfg(test)] mod hud_tests` in main.rs). Its assertions are
   data-dependent — decidable only by the owed test run.
- Also swept clean: hud/state.rs, hud/markers.rs, pipboy.rs,
  window_input.rs (diff-verified vs base), ui/mod.rs,
  loader/mod.rs + cell.rs, app/mod.rs + init.rs (all 7 new
  ViewerState fields initialized), app/update.rs merge hooks,
  action/door.rs registry swap, app/render.rs call sites.

### ⏳ OWED when builds are allowed (exact commands, in order)
Run in `A:\Project\openfo3-p12-hud` with
`C:\Users\metal\.cargo\bin\cargo.exe` (mise shims fail in SSH):
1. `cargo test -p fo3_esm --lib` — re-verify step-1 green
   (expected 75/75) on the current tree (now incl. the lib.rs
   re-export fix), THEN commit the step-1 working-tree changes
   (fo3_esm files + micn.rs + the 1-line fo3_script vm.rs touch)
   as the "P12-17 data layer" commit. **Do not commit before this
   re-verification.**
2. `cargo check -p fo3_viewer` — fix any residual compile errors
   (static review says the known risks are already fixed; treat
   anything new as a surprise and record it here).
3. `cargo test -p fo3_viewer hud_tests` — the 7 real-data tests;
   the XML probe dumps to `A:\Project\openfo3-re\staging\p12hud\`.
4. From the probe output: check compass traits in
   hud_main_menu.xml; adjust COMPASS_HALF_ANGLE (60°, presentation
   choice) if the XML proves a different window.
5. `cargo test` (full workspace) green.
6. Commit the fo3_viewer work in logical steps on port/p12-hud.
   No push.

## ⛔ STAND-DOWN (manager order, 2026-12-04 14:28 JST)
Owner's PC is crashing under load — **no new PC-side cargo/build/test
processes until the manager lifts this.** This lane is idle-waiting.
Note: the PC tunnel has been DOWN since ~14:1x anyway (SSH timeout,
then "proxy closed connection" on every attempt) — no process of this
lane is running on the PC.

### Exactly where work stopped
All implementation code is WRITTEN (VM snapshot
`~/workspace/openfallout3/p12hud-src/crates/`) but the fo3_viewer part
has **never been compiled** (no Rust toolchain on the VM). A manual
review pass was in progress when the stand-down arrived; it found one
certain compile blocker, NOT yet fixed:

- **RESUME STEP 1 (certain compile fix)**: `crates/fo3_esm/src/lib.rs`
  root re-export list lacks `MesgRecord, MicnRecord, NoteRecord,
  NoteKind, NoteContent, QuestTarget` (records) and `ActorValueSet`
  (from `actor_values`). My viewer code references them as
  `fo3_esm::MesgRecord` etc. Fix: add them to the lib.rs
  `pub use records::{...}` list + a `pub use actor_values::ActorValueSet`
  (or qualify all use sites — re-export is cleaner and matches DialRecord
  precedent). Files referencing the root paths: hud/state.rs,
  hud/markers.rs (RefrRecord IS exported ✓), pipboy.rs (NoteRecord /
  NoteKind / NoteContent), app/state.rs (MesgRecord, ActorValueSet).

### What remains (in order, on resume)
1. lib.rs re-export fix (above).
2. Transfer ALL changed fo3_viewer files to the PC clone
   `A:\Project\openfo3-p12-hud` (list below) + the lib.rs fix.
3. **Verify step-1 commit state** on the PC: `git log --oneline -2` —
   the fo3_esm commit ("P12-17 data layer: ...") was in flight when the
   tunnel died; it may or may not have landed. Re-commit if absent.
   (fo3_esm files were already transferred + tested green BEFORE the
   commit attempt, so only the commit itself is in doubt.)
4. `cargo check -p fo3_viewer` → fix compile errors (expected risk
   spots, from the manual review: hud_render.rs draw_bar closure /
   RenderPass lifetime unification; app/state.rs disjoint-borrow in
   open_pipboy's refresh_items call; hud_tests.rs API mismatches).
5. Run the new tests: `cargo test -p fo3_viewer hud_tests` (7 tests:
   MICN census + INAM resolution, message partition, vitals reflection
   via setav/damageav + SCDA priority, equip ammo numbers (10mm Pistol
   loaded 12 / reserve 25), Megaton discovery fixture, Pip-Boy notes
   population, HUD XML probe → dumps to
   `A:\Project\openfo3-re\staging\p12hud\`).
6. Full workspace `cargo test` green; commit fo3_viewer work in steps.
7. From the XML probe output: check compass traits in
   hud_main_menu.xml; adjust COMPASS_HALF_ANGLE (currently 60°,
   presentation choice) if the XML proves a different window.
8. Final numbers → this file; lane complete report.

### Files written/changed (all in the VM snapshot, fo3_viewer UNCOMPILED)
- NEW: hud/state.rs (snapshot + MessageQueue + compass math + free fns
  resolve_mesg / partition_messages / av_current_from / vitals_from /
  build_equipped_state / player_derived_av), hud/markers.rs
  (MapMarkerRegistry, DISCOVERY_RADIUS=1000), app/hud_render.rs
  (bars / batch elements / Pip-Boy screens), hud_tests.rs (7 tests).
- EDITED: hud/mod.rs, pipboy.rs (PipNoteRow + note_rows + stats field +
  refresh_notes), ui/mod.rs (ViewerMode::PipBoy), loader/mod.rs +
  loader/cell.rs (map_markers_by_cell / ref_positions_by_cell),
  app/mod.rs (7 new ViewerState fields), app/init.rs (field init),
  app/state.rs (open/close Pip-Boy, equip, activate, update_hud glue),
  app/update.rs (update_hud call, streaming merge/unload hooks, quest
  notifications → queue), app/render.rs (bars + batch + Pip-Boy hooks),
  window_input.rs (Pip-Boy key branch + handler, Tab opens real Pip-Boy),
  action/door.rs (registry replacement with discovery inheritance),
  main.rs (mod hud_tests).

## Progress log
- Step 1 (fo3_esm) DONE + PC-verified: MICN parser +
  `read_all_menu_icons_map` + master `micn_map`; MESG INAM→icon_ref /
  TNAM→display_time; REFR FULL→marker_name / FNAM→marker_flags; QUST
  QSTA→QuestObjective.targets (QuestTarget{target_ref, tail[4]}).
  PC `cargo test -p fo3_esm --lib` = **75 passed / 0 failed** (incl. 2
  new MICN tests).
- Step 2–5 (fo3_viewer HUD + Pip-Boy wiring + MICN UI resolution):
  code complete in the VM snapshot, UNCOMPILED — see stand-down block.

## Implementation order
1. ✅ fo3_esm: MICN parser + micn_map; MESG INAM/TNAM; REFR
   FULL/FNAM; QUST QSTA targets.
2. HUD XML probe (menus\main\hud_main_menu.xml via VFS) for
   layout traits.
3. fo3_viewer: hud/state.rs (snapshot: vitals, ammo, compass,
   sneak, message queue), hud/markers.rs (registry + discovery),
   loader collection, ViewerState fields, update hooks
   (message partition, discovery), render (HUD + Pip-Boy),
   input (Tab open/close, Pip-Boy keys, equip, fast travel).
4. Pip-Boy: instantiate + refresh (items from VM inventory,
   quests, notes rows from note_map, markers from registry,
   radio station list display — tune() call itself is P12-16/O10).
5. Headless verification on real data + full workspace test.


---

# P12-17 seams (Wait UI + radio in-range) — 2026-12-04 evening, CODING ONLY

Implemented on top of the step-2 working tree above (same clone
`A:\Project\openfo3-p12-hud`, branch port/p12-hud, base 710d30f).
All files transferred to the PC clone and SHA-256 verified
(16/16 match, 2026-12-04). **Nothing compiled yet** — no cargo was
run (both project build slots were busy). No commits.

## Evidence (all from the original binary / f3_decomp / real data)

### Radio range model — pinned
- The radio data is the REFR subrecord **XRDO** (16 bytes:
  f32 radius, u32 range type, f32 static-% override, FormID position
  ref). Census: 29 across the 6 ESMs, 24 in Fallout3.esm, all on
  TACT-base REFRs. (XRDS is light data, ~10k occurrences on LIGH
  bases, zero on radio TACTs — not radio; left alone.)
- Range types (FUN_004a7ec0): 0=RADIUS, 1=EVERYWHERE, 2=WORLDSPACE,
  3=INTERIORS, 4=CELL.
- Coverage (FUN_004a7ec0): global registry of station refs; player
  worldspace via FUN_004e8880 (none for unassociated interiors).
  Disabled refs are skipped only when the player has a worldspace.
  RADIUS: anchor = XRDO position ref or self; anchor must be in an
  exterior cell (else excluded); exterior player → Euclidean
  distance to the anchor; interior player → FUN_005f4110 navmesh
  pathing distance through doors, covered iff distance < radius
  (strict). EVERYWHERE: always. WORLDSPACE: same worldspace, or an
  interior door-path reaching that worldspace crossing no other.
  INTERIORS: player has no worldspace; same cell or interior-only
  door path. CELL: same cell only.
- Signal power (FUN_006c3dd0): covered → 100 baseline; for RADIUS
  with radius > 0 and distance > 0: static_start = 1 − pct, where
  pct = per-ref XRDO override / 100 when XRDO+8 ≠ 0, else the INI
  value used directly as a fraction (asymmetric, as written in the
  original); ratio = distance / radius; if ratio > static_start:
  power = 100 − (u8)((ratio − static_start) / (1 − static_start)
  × 100). Not covered → lost, power 0.
- INI `fRadioStaticAtOuterRadiusPct` default = **0.1** (a fraction).
  Source: two independent saveini dumps (Fallout Wiki Gamebryo INI
  table; FNV tweak guide), consistent with the code's direct
  `1.0 − value` use. It is NOT in the shipped Fallout_default.ini.
  Reading the compiled-in default out of the exe failed (decomp
  address DAT_01079314 holds string data there). Per-ref overrides
  in data: GNR tower 40, FF signals 100, Alien 15, MamaDolce 50,
  FFEU07 30 (percent); MS16 external and MS18 have 0 → the INI
  default decides their falloff.
- Update cadence: INI `iRadioUpdateInterval` = 250 ms (shipped INI).
- Found/lost (FUN_006c3dd0 / FUN_006c1a30): a newly covered ref →
  sound UIRadioSignalFound + GMST `sRadioSignalFound`
  ("%s signal found.") with icon
  `Interface\Icons\Message Icons\glow_message_radio_tower.dds`,
  2.0 s. Tuned station losing coverage → UIRadioSignalLost +
  `sRadioSignalLost` ("%s signal lost."), station stopped and
  remembered (DAT_010791c8); on re-coverage it auto-resumes
  (SetRadioEnabled(true) + re-tune). Static loop volume =
  pow((100 − signal)/100, 0.75) (FUN_006c2180).
- Pip-Boy list (FUN_00664140): rows are per-REF from the known list
  (once found, listed forever); the tuned marker is ref identity;
  alpha = 255 if currently covered else dimmed. The port keeps one
  row per quest (existing Pip-Boy design); in_range = any associated
  ref covered.
- XRDO data points (Fallout3.esm): GNR tower 00022488 RADIUS 80000
  static 40; GNR interior 00099360 EVERYWHERE; Enclave 0002248E
  EVERYWHERE; Agatha 0008A6DB EVERYWHERE; FF signals 01–09 RADIUS
  4999–6400 static 100 with position refs; Vault101 PA ×2
  INTERIORS; MQ04RadioBroadcast INTERIORS; HD00HouseRadio ×2
  (INTERIORS + CELL); MS16 external RADIUS 9999 static 0; MS18
  RADIUS 7000 static 0; MuseumTech RADIUS 0. **Tenpenny TACT has no
  XRDO ref** → never a receivable Pip-Boy station in the original.
- Quest↔TACT association is NOT structurally derivable (proven by
  elimination: topic ANAM speakers are DJ NPCs; INFO CTDA GetIsID
  params are shared beacon TACTs across quests; TACT VNAM mostly
  None). Port association = (1) FULL-name equality (works for GNR,
  Enclave, MS18, Vault101 PA), (2) EDID Signal→Signals transform
  (FFRadioSignal08 ↔ FFRadioSignals08), (3) a documented exception
  table (5 pairs, each cited in code). Association only decides
  which quest row lights up; coverage math is the original's.

### Wait menu — pinned
- Class SleepWaitMenu, menu id 1012 (0x3f4), XML
  `Data\Menus\sleep_wait_menu.xml` (extracted from the game's
  Fallout - Misc.bsa; copy in the lane scratch). Slider
  SWM_Scrollbar: `_number_of_items=24`, step 1, jump 6,
  `_xdefault=1`, wheel scrolls (prefab: wheel up increases).
  Buttons: SWM_WaitButton (id 4, PC W / Xbox A), SWM_CancelButton
  (id 5, PC E / Xbox B, label = GMST sCancel). Meter/pointer art:
  `Interface\Wait\wait_meter.dds` / `wait_pointer.dds`.
- Open (FUN_00674aa0): replaces any existing menu 0x3f4, loads the
  XML, plays UIPopUpMessageGeneral, prompt =
  `"%s %s?"` with GMST sHowManyWait + verb (sWait/sSleep data
  values) → "How long would you like to wait?" / "...sleep?";
  Wait button label = verb capitalized.
- Confirm (FUN_006745a0 event 4): hours = slider value + 1 (1..24),
  stored on the player with the sleep flag; the menu enters the
  waiting state (does not close, does not advance the clock itself).
  Cancel (event 5): zeroes the player fields, closes.
- Countdown (FUN_00674990): every 1.0 real second one game hour
  elapses (FUN_0076c8f0), the slider is set to remaining − 1, the
  current-time text refreshes; when the player's waiting state
  clears, the cancel-path cleanup closes the menu. A cancel input
  during waiting also routes to the cancel handler.
- Current-time text (FUN_00674820): `"%s, %s, %d:%02d %s"` =
  Weekday, "Month D", 12-hour clock (0→12, ≥13→−12), minute,
  AM/PM (GMSTs sAMTime/sPMTime).
- Calendar seeds (Fallout3.esm GLOBs): GameYear 2277, GameMonth 7,
  GameDay 17, GameHour 12, GameDaysPassed 5, TimeScale 30.
  GameMonth read as 0-based (7 = August; 2277-08-17 is the vault
  escape date; weekday by Gregorian computation = Friday,
  cross-checked with `date`).
- Gate messages are GMSTs (names proven from the binary string
  table; values from ESM where present, else the binary's embedded
  defaults): sNoWaitInCombat / Trespass / UnderWater /
  HostilActorsNear (ESM spelling) / InAir / InCell / InRadiation /
  TakingHealthDamage / WhileAlarmSounding / InJail (sleep path),
  plus sleep variants sNoSleepCombat / Trespass /
  HostileActorsNear / InRadiation / TakingHealthDamage. Posted
  with the sad-vaultboy message icon.

## Code written (VM snapshot → PC clone, hash-verified)

fo3_esm:
- `types.rs`: SUB_XRDO constant.
- `records/refr.rs`: `RadioData` struct; RefrRecord gains `flags`
  (header flags; bit 11 = initially disabled) and
  `radio_data: Option<RadioData>`; XRDO parse arm (≥16 bytes).
  `from_record` is the only RefrRecord constructor in the tree.
- `records/mod.rs` + `lib.rs`: RadioData re-exports.
- `query.rs`: `CensusCell` / `CensusStationRef` (anchor resolved) /
  `CensusDoor` (dest cell resolved) / `RadioCensus` (Default) /
  `EsmReader::scan_radio_census()` / free fn
  `scan_radio_census_load_order(&LoadOrder)` (globalized ids,
  FormId-keyed override merge).

fo3_viewer (new modules):
- `radio_range.rs`: `RadioRangeModel::build(&RadioCensus,
  &EsmMasterContext, &RadioManager)`; `ref_coverage` implementing
  FUN_004a7ec0 per range type (interior RADIUS uses a door-graph
  Dijkstra distance — see undecided list); `signal_power`
  implementing FUN_006c3dd0; `station_signal` / `all_signals`
  (quest aggregation = max over covered refs); `associate_stations`
  (FULL match → Signal→Signals EDID transform → exception table);
  `RadioRangeTracker` + `RadioRangeEvent::{Found, Lost, Refound}`
  mirroring the known-list / lost-tuned / auto-resume semantics;
  `signal_found_message` / `signal_lost_message`;
  `sync_station_list_with_range` (same shape as the gatewire
  RadioControl sync and the old app/state.rs sync, with real
  in_range). Unit tests included.
- `wait_menu.rs`: `WaitClock` trait (same signatures as P12-19's
  GameClock: wait_hours / now) + `VmGlobalClock` adapter over the
  VM GLOB globals (same total-hours math and same read/write
  priority as GameClock; swap for GameClock at integration);
  `WaitMenuState` (Choosing { slider 0..=23, initial 1 } /
  Waiting { remaining, 1.0 s tick }); slider step/page/wheel ops;
  confirm → Waiting with remaining = slider + 1; tick advances one
  game hour per real second; text builders (prompt, confirm/cancel
  labels, hours text, current-time text); `CalendarAnchor` from
  the GLOB seeds; `WaitGate` evaluation (`WaitGateContext` —
  conditions the port cannot yet evaluate stay None = not
  blocking). Unit tests included (slider clamps, countdown across
  midnight, calendar weekday known dates, format strings).

Wiring (edits):
- `main.rs`: `mod radio_range; mod wait_menu;`
- `app/mod.rs`: PreloadedGameData gains `radio_census`;
  ViewerState gains `radio_range`, `radio_tracker`,
  `radio_signals: Vec<StationSignal>`, `radio_range_timer`,
  `wait_menu: Option<WaitMenuState>`, `calendar_anchor`.
- `app/handler.rs` + `app/init.rs`: the preload paths build the
  census via LoadOrder::discover + scan_radio_census_load_order;
  ViewerState::new_with_preloaded builds the RadioRangeModel next
  to the RadioManager.
- `app/state.rs`: the `in_range: true` Pip-Boy sync is replaced by
  `sync_station_list_with_range`; new `try_open_wait_menu(sleep)`
  (gate → denial message with the sad-vaultboy icon, else open)
  and `update_radio_range()` (location from the character
  controller position + current cell + streamer worldspace;
  tracker events → found/lost messages, Lost stops tuning,
  Refound re-tunes; Pip-Boy rows re-synced while open).
- `window_input.rs`: T (GameAction::Wait) arm opens the menu when
  player_controls.movement; while the menu is open, keys route to
  it (W/Enter confirm, E/Esc cancel, arrows ±1, PageUp/Down ±6)
  and the mouse wheel drives the slider instead of camera zoom.
- `app/update.rs`: per-frame wait-menu tick (through VmGlobalClock)
  and the 250 ms radio-range re-evaluation.
- `app/hud_render.rs` + `app/render.rs`: `draw_wait_menu_batch` —
  panel with prompt, current time, slider, hours, and the two
  button labels, in the existing TextBatch style. (Not the XML
  tile rendering; see undecided list.)

Static review done against the actual tree: HUD-clone RadioManager
has no `tuned_index()` (gatewire's does) — the sync resolves the
tuned row via `current_station_name()`; TactRecord has no Default
derive — tests construct it literally; RadioCensus derives
Default; ScriptVm globals/globals_by_id/edid_map access mirrors
GameClock's read/write priority.

## UNDECIDED (evidence does not decide — do not invent)

1. Wait-gate condition evaluation order, and the per-condition
   wiring for combat / trespass / enemies-nearby / radiation /
   health-damage / alarm / jail: the checks live in the player
   update (FUN_00788350) but the evaluation code and order were
   not recoverable from the decompilation (GMST globals are not
   identifiable in the reconstruction). The port evaluates only
   in-air (controller grounded state) today; the rest are
   WaitGateContext inputs defaulting to not-blocking.
2. Default slider value: implemented as 1 (2 hours) from the XML
   `<xdefault> 1 </xdefault>` on the scrollbar instance — the only
   evidence. Alternative reading: value 0 (1 hour). Flagged for
   the 12-GATE visual check against the original.
3. FUN_004e7e00 (exterior distance) is an empty stub in the
   decompilation; 3D Euclidean distance assumed.
4. RADIUS-from-interior distance: the original uses navmesh
   pathing length (FUN_005f4110); the port uses door-graph
   Dijkstra with straight-line segments. Approximation, flagged
   in code.
5. Quest-level signal power = max over the quest's covered refs
   (the original is per-ref; the port's Pip-Boy rows are
   per-quest). Aggregation choice, documented in code.
6. The quest↔TACT association layer is a port-side construction,
   not an original mechanism (the original's list is per-ref).
7. RadioManager discovery-model divergence (e.g. Tenpenny topics
   are playable if tuned in the port's model, while the original
   never lists Tenpenny) belongs to the radio owner (P12-16),
   NOT fixed in this lane.
8. Wait-menu rendering: the port draws a TextBatch panel with the
   XML's text content and structure; pixel-faithful XML tile
   rendering (wait_meter / wait_pointer art, exact trait layout)
   is not implemented — 12-GATE visual check item.
9. Sleep entry point: `try_open_wait_menu(true)` exists but no
   bed/furniture activation calls it yet (furniture activation is
   another lane's surface). The T-key path passes sleep=false.
10. Radio static-noise volume (pow((100−power)/100, 0.75)) is
    proven but not wired into playback volume in this lane —
    RadioManager/SoundEngine side (P12-16). The model exposes
    `StationSignal.power` for it.
11. First radio evaluation happens ≤250 ms after start
    (radio_signals starts empty → all rows out-of-range until the
    first throttle tick). Matches the original's interval-driven
    updates; noted in case a first-frame Pip-Boy open looks wrong.

## Owed build/test commands (append to the owed list above; run in order)

After steps 1–3 of the existing owed list (fo3_esm step-1 commit):

9. `cargo test -p fo3_esm --lib` — must stay green and now also
   cover the XRDO parse (refr) and census code paths compile.
10. Real-data census check (new test or example run): build
    `RadioCensus` from the real load order and assert the
    Fallout3.esm XRDO points above (GNR tower 00022488 RADIUS
    80000 static 40; 29 XRDO refs total across the 6 ESMs).
11. `cargo check -p fo3_viewer` → fix compile errors. Expected
    risk spots from the static review: wait_menu/radio_range
    test-module API drift (DialRecord/TactRecord literals),
    disjoint-borrow in update_radio_range, the
    `<VmGlobalClock as WaitClock>::now` call in hud_render.
12. `cargo test -p fo3_viewer radio_range` and
    `cargo test -p fo3_viewer wait_menu` — the new unit tests
    (coverage types, falloff 950/1000 → power 50, tracker
    found/lost/refound, slider clamps, countdown, calendar).
13. Full workspace `cargo test` green (with the existing owed
    items 5–6), then staged commits: fo3_esm XRDO/census first,
    then fo3_viewer radio_range, then wait_menu + wiring.
    No commits before the tests pass.
