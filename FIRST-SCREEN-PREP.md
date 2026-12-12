# OpenFallout3 — Owner Launch Recipe (fo3_viewer)

Prepared 2026-12-04 from the viewer sources (p10c-src copy of the merged tree's
viewer; the only post-merge delta is 10c's app/init.rs bind-group change —
startup flow, CLI, and input handling are unchanged). The owner launches and
plays himself; there is no screenshot lane.

**Tree to build/run in:** `A:\Project\openfo3-int4` (the integration-round-4
clone; `port/main` is checked out there and its debug `target\` is already
warm from the integration test run). The canonical `A:\Project\OpenFallout3`
also carries the merged `port/main` as a ref, but its checkout stays on
`port/staged-changeset` — to use that tree instead, run
`git checkout port/main` there first. No push anywhere; all local.

---

## 1. Build (release)

From a terminal (cmd or PowerShell), in the tree root:

```
cd A:\Project\openfo3-int4
C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
```

- Resulting exe: `A:\Project\openfo3-int4\target\release\fo3_viewer.exe`
- Use cargo.exe directly (mise shims fail in SSH session 0; in the owner's own
  desktop terminal plain `cargo` also works).
- No `[profile]` overrides exist in the workspace Cargo.toml — stock release
  profile (opt-level 3).
- Build time: **estimate only, not measured.** A cold release build of this
  workspace (wgpu 24 + rapier3d + 11 crates) on the Ryzen 7 2700 is a
  several-minute job (order of ~3–10 min cold). Incremental rebuilds after
  that are seconds-to-a-minute (the 10c lane's incremental test-profile
  builds finished in ~6 s).
- Faster first peek alternative: skip `--release`. The integration lane's
  `cargo test --workspace` already compiled the debug profile in this tree,
  so a debug `cargo run` starts with most artifacts cached. Debug runs
  noticeably slower at runtime (ESM parse, scene build) — release is the
  right choice for actually playing.

## 2. How to start it

**Double-clicking the exe does nothing useful** — with fewer than 3 args it
prints a usage text to a console and exits immediately. There is **no config
file and no environment variable** for the data path (verified: the only
`std::env` use in the viewer is `env::args`). The Data directory is a CLI
argument every launch. Either run from a terminal, or make a shortcut whose
target line includes the arguments.

Data dir (same path the tests hardcode):
`A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data`

The app itself discovers the load order inside that dir (Fallout3.esm + DLC
masters via `LoadOrder::discover`), reads the BSA list from
`Fallout.ini`/`Fallout_default.ini` `[Archive] SArchiveList` (Data dir or
game root; falls back to the stock 6-BSA list), and mounts each plugin's
` - Main.bsa` / ` - Sounds.bsa`. No further setup.

### Launch commands (pick one)

One-shot (build + run):

```
C:\Users\metal\.cargo\bin\cargo.exe run --release -p fo3_viewer -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" MegatonWorld
```

Or run the built exe directly with the same arguments after `--`:

```
A:\Project\openfo3-int4\target\release\fo3_viewer.exe world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" MegatonWorld
```

Modes (from `main.rs`):

| Mode | Args | What it does |
|---|---|---|
| `world` | `world <DataDir> <WorldEDID> [GridX] [GridY]` | Exterior worldspace + streaming |
| `cell` | `cell <DataDir> <CellEDID>` | One interior/exterior cell + neighbours (radius 1) |
| `newgame` | `newgame <DataDir>` | The real game flow: intro movie → Vault 101 chargen |
| (mesh) | `<DataDir> <RelativeNifPath>` | Single mesh viewer |
| `anim` / `actor` | … | Animation / actor-part previews (not for playing) |

**Recommended first look: `world … MegatonWorld`.** MegatonWorld is a small
standalone worldspace (≤25 valid cells), so the loader returns the *entire*
town at once — no grid choice needed and nothing streams in later.

For the open wasteland: `world "…\Data" Wasteland` (optional grid args;
without them it centres on the exterior cell with the most placed objects —
the resolved centre grid is printed to the console). The streamer then keeps
a 3×3-grid neighbourhood (radius 1) loaded around the player as he walks.

## 3. What the first screen will be

Startup sequence (all modes):

1. A 1280×720 windowed window titled **"OpenFallout3 Viewer - Loading game
   data"** opens first. Behind it, a background thread indexes all BSAs and
   parses the **entire load order** (932,168 records) into the master
   context. This preload is the slow part (see §6).
2. The same window then builds the GPU scene for the target (title changes
   to e.g. `OpenFallout3 - World: MegatonWorld`) and the first frame appears.
   Window stays 1280×720 windowed; there is no working fullscreen toggle
   (F11 is bound but unhandled — see §4).

Per mode:

- **`world MegatonWorld`** — First frame is **first-person, eye level
  (spawn +65 units), standing just inside Megaton's gate**: the loader finds
  the gate's teleport door, spawns 80 units from it toward the scene centre
  and aims the camera at the town centre. Expect the crater town around the
  undetonated bomb, terrain, buildings, placed lights, FOV 75°. This is the
  most reliable "game screen" of all the modes.
- **`world Wasteland`** (no grid) — First-person on the ground (raycast from
  above the scene centre finds the floor; spawn is floor +65) at the densest
  exterior cell, yaw 0 / pitch 0. Terrain and whatever settlement/objects
  surround that cell; exact framing varies by which cell wins the
  most-REFRs vote. Fine for a first look, less composed than Megaton.
- **`cell <EDID>`** — That cell plus neighbours. If the cell has a teleport
  door, spawn is just inside the door facing into the room; otherwise above
  the cell centre dropped onto the floor. Usage examples in the code:
  `Vault101a`, `Springvale`.
- **`newgame`** — **Not** a world view first: the intro movie
  `Video\Fallout INTRO Vsk.bik` plays fullscreen in the window (the current
  ffmpeg-substitute Bink route; world simulation is paused while it plays).
  **Esc or Space skips it.** After the movie, the screen fades from black
  (fade alpha starts at 1.0) in the **Vault 101 infirmary (cell Vault101d)**
  at the CG00 player-start marker (pos [-5275.9, -7148.2, 7542.5], yaw π),
  quest 0x0001F388 stage 0 running — i.e. the birth/chargen sequence, with
  chargen menus (name/race/sex) driven by keyboard; player controls are
  script-gated until chargen releases them, exactly as the original.

Camera facts (no config/args lever exists — code only): default view mode is
**first person** (PlayerCamera default), chase distance 150 units applies in
third person, FOV 75°. If a default view is bad, the in-app levers are F12
(free-orbit) and F7 (refocus) — there is no CLI/config way to set spawn cell
beyond the mode arguments above, and no way to preset camera position/angle.

## 4. Controls (read from input.rs / window_input.rs / app/handler.rs)

Bindings are the Fallout 3 PC defaults plus F-key debug functions. The
viewer also prints this guide to its console at startup (F1 reprints it).

### Movement & game

| Input | Action |
|---|---|
| W A S D / arrow keys | Move (forward / strafe / back) |
| Mouse move **with left or right button held** (drag) | Look around — there is **no pointer lock / mouse capture**; free mouse-look without a button does nothing |
| Mouse wheel | Zoom (third-person / POV distance; orbit zoom in F12 mode) |
| Space | Jump |
| Ctrl (L or R) | Sneak / crouch (eye level follows) |
| Shift (L or R) | Walk/run toggle (held = walk pace in this implementation) |
| E | Activate — talk, examine, **open doors (door teleport works)** |
| R | Ready weapon / reload |
| F or V | Toggle first-person ⇔ third-person |
| Tab | Pip-Boy; also closes UI / cancels in menus |
| T | Wait menu |
| 1–4 (or numpad) | Choose button in message dialogs (MESG) |
| Typing / menu keys | Chargen menus (name entry etc.) while they are active |

### Debug / viewer keys

| Key | Action |
|---|---|
| F1 | Print the control guide (to the console window) |
| F2 | Toggle Havok collision wireframe overlay |
| F3 | Toggle cell environment fog |
| F4 | Toggle viewer headlight |
| F7 | Reset camera — refocus orbit camera on scene centre and teleport the player to scene centre +64 |
| F12 | Toggle free-orbit camera (overview): left-drag rotate, right-drag pan, wheel zoom; F12 again returns to the player camera (and resets the player to the initial spawn point) |

**Bound but currently no-ops** (verified: bindings exist in InputManager but
the window input dispatcher has no handler for them — no references outside
input.rs): **F5 quicksave, F6 reload scripts, F8 mesh wireframe, F9
quickload, F11 fullscreen.** Don't rely on them.

### Quitting

- **Esc** while exploring exits the app. Exceptions: during a Bink movie Esc
  *skips the movie* instead; while a UI menu is active Esc/Tab closes the
  menu first (the menu handler consumes the key).
- Closing the window (×) also exits at any time.

### What does NOT exist

- No time-of-day key, no fast-travel key, no console/command line in-game.
  Cell travel = walk and press E on doors; exterior travel = walk (the
  streamer loads/unloads 3×3 grids around you automatically).

## 5. Load-time expectation (estimates, flagged)

No wall-clock measurement of a GUI launch exists yet; the figures below are
grounded in the phase-lane logs, not stopwatch timings of this exact path.

- **Preload (loading window):** BSA indexing + full parse of all 6 ESMs.
  This is the dominant wait — expect on the order of tens of seconds in
  release, longer in debug. The window is not hung while it shows "Loading
  game data"; there is no progress bar.
- **World region walk:** FIX1 is in the merged tree — the exterior region
  walk that used to take ~40 s (and minutes under contention) now measures
  **0.13–1.03 s** per walk.
- **Scene build after preload:** MegatonWorld (whole town, ≤25 cells) —
  seconds-scale. Wasteland 3×3 grids — heavier (NIF parse + texture upload
  for 9 grids) but the same order. First frame appears when the build
  finishes; there is no second loading screen.
- GPU requirement: an adapter with BC texture compression; the RTX 4060 is
  fine. Present mode is VSync (Fifo).

## 6. Downtown DC city-walk — verifying dynamic streaming across cell boundaries

Downtown DC is **not one worldspace**. Each district is its own small
worldspace (`DCWorld01`–`DCWorld18`) whose cells reuse the Wasteland grid
coordinates, and the streamer only streams **within** the launched
worldspace. So a downtown walk = pick one district, launch into it, and walk
its streets; crossing into the next district is a worldspace change (in the
original that's what the metro tunnels are for — see the end of this
section).

### Start-location levers (all code-free)

There is no console, no fast-travel, and no teleport key (see §4). The
start point is chosen entirely by the launch arguments:

1. **`world <DataDir> <WorldEDID> <GridX> <GridY>`** — exterior start at an
   exact grid. The loader takes the 3×3 grids (radius 1) around (GridX,
   GridY); if the worldspace has ≤25 valid cells in total it ignores the
   grid and loads the whole district. Spawn is street level by construction
   (raycast down from the loaded area's centre onto the ground, +65; if a
   teleport door is among the loaded REFRs, spawn is just inside that door
   facing the centre instead).
2. **`cell <DataDir> <CellEDID>`** — any single cell by editor ID, plus its
   neighbours (radius 1). Works for exterior cells too; the downtown cell
   EDIDs below are unique, so this lands in the right district.

### Which DCWorld number is which district (proven from real data)

Proven by chaining each district's exterior cells' XCLR region lists to the
audio regions Bethesda named after the worldspace they serve
(`AudioExtDCWorldNN` → DCWorldNN), cross-checked against the cells' grid
coordinates in the Phase-10b cell dump:

| Worldspace | District | Named cells (grid) |
|---|---|---|
| `DCWorld08` | **Pennsylvania Ave** | PennsylvaniaAveOrigin (17,−8), Middle (18,−8), MetroCenter (19,−8), North (17,−7), ToMetroCentral (19,−7), Whitehouse (14,−7) |
| `DCWorld10` | L'Enfant Plaza | LenfantPlazaOrigin (14,−11), West (15,−11), PlazaPark (16,−11), Tunnel (17,−11), South (19,−15) |
| `DCWorld11` | Georgetown | GeorgetownOrigin (12,−7), Cell01 (13,−7), Cell02 (13,−8), HotelPlaza (13,−9), Penn (14,−9), CarPark (14,−8), Shoppes (11,−6), Canal (11,−7) |
| `DCWorld12` | Seward Square | SewardSquareOrigin (25,−12), North (25,−11), South (25,−13), East (26,−12), SkyBridge (24,−12), RangerCompound (28,−12), AnacostiaCrossing (27,−14) |

**The Mall** — the longest single-district walk — is the one district whose
DCWorld number could **not** be verified from the VM-side records (its
cells carry an `AudioExtMallDemo` region instead of a numbered one). Its
cells, from the same dump: TheMallLincoln01/02/03 (10,−10)/(10,−11)/(10,−9)
at the Lincoln Memorial (west) end, TheMallMirelurkhole (13,−10),
TheMallMonument (15,−10) under the Washington Monument, MuseumAmerican-
Exterior (16,−9), **TheMallOrigin (17,−10)**, TheMallNtnlArchives (19,−8),
TheMallNoMansLand (20,−10), TheMallCapitol (22,−10) at the Capitol (east)
end. The repo's own README uses `DCWorld01` as its downtown-DC example, and
the viewer prints `ワールドスペース発見: "<EDID>" (FormID: …, 表示名: …)`
plus the resolved centre grid and loaded-cell count to the console on every
`world` launch — so one launch tells him whether he landed on the Mall
(centre ≈ (17,−10), Mall streets) or in a neighbouring district, and the
proven DCWorld08 start below is the guaranteed-downtown fallback.

### Recommended start: Pennsylvania Ave (proven)

```
A:\Project\openfo3-int4\target\release\fo3_viewer.exe world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" DCWorld08 17 -8
```

(or `cargo run --release -p fo3_viewer -- world "…\Data" DCWorld08 17 -8`;
equivalently `cell "…\Data" PennsylvaniaAveOrigin`.)

Start point: PennsylvaniaAveOrigin, grid (17,−8), street level on the
avenue. The district is small (6 named cells + unnamed fill), so the whole
district may load at once under the ≤25-cell rule; the streaming check
still works — walk to an edge and the streamer evaluates the 3×3 ring
around each new grid (watch the console for `[WorldStreamer]` load/unload
lines as boundaries are crossed).

**Walking route (each arrow crosses a cell boundary = one streaming
event):**

- **East** along the avenue: (17,−8) Origin → (18,−8) PennsylvaniaAveMiddle
  → (19,−8) PennsylvaniaAveMetroCenter. Two boundary crossings on one
  straight street.
- **North** from the east end: (19,−8) → (19,−7) PennsylvaniaAveToMetro-
  Central; or from the start: (17,−8) → (17,−7) PennsylvaniaAveNorth.
- **West**: (17,−8) → (16,−8) (unnamed) → (15,−8)/(15,−7) (unnamed) →
  (14,−7) PennsylvaniaAveWhitehouse — the White House end of the avenue.
- **South**: (17,−8) → (17,−9) (unnamed fill cells toward the Mall side of
  the district); the district thins out quickly southward — its named
  cells all sit in rows y=−8 and y=−7.

### The Mall walk (longest route, once its worldspace is confirmed)

`world "…\Data" <MallWorldEDID> 17 -10` (or `cell "…\Data" TheMallOrigin` —
this one needs no worldspace number at all and is the surest way in).
Walk **west** along the Mall: (17,−10) Origin → (16,−10) → (15,−10)
Monument → (14,−10) → (13,−10) Mirelurkhole → (12,−10) → (11,−10) →
(10,−10) Lincoln01, with the Lincoln row at (10,−9)/(10,−11). Or **east**:
(18,−10) → (19,−10) → (20,−10) NoMansLand → (21,−10) → (22,−10) Capitol.
That's ~12 boundary crossings end to end, flanked by the north row
((16,−9) Museum, (19,−8) National Archives) and south row ((12,−11)
ToMason, (13,−10) Mirelurkhole) streaming in and out as he moves.

### District-hopping and limits, plainly

- Districts are islands: at a district's edge there are simply no more
  cells in that worldspace (in-game the ruins wall them off). Running out
  of street is expected — it is not a streaming failure.
- The in-game way between districts also exists in the viewer: walk the
  metro tunnels and press **E** on the doors — door teleports work, and the
  Phase-5 D9 fix rebuilt the streamer/markers on door transitions,
  including worldspace changes. The per-district `world`/`cell` launches
  above are still the reliable route; consider the metro walk a bonus
  test of the door path.
- **F7** is the only "teleport" in the viewer, and it only returns him to
  the *current* scene's centre — useful if he gets lost mid-district,
  useless for changing district.

## 7. Blockers & honest caveats

1. **Args are mandatory** — see §2. A bare double-click flashes a console
   and exits. (A desktop shortcut with the full argument string in the
   target works fine.)
2. **`newgame` is a chargen sequence, not free roam** — intro movie first
   (skippable), then script-gated chargen in Vault 101. For "show me the
   game world", use `world MegatonWorld`.
3. **Mouse look is drag-look** (hold L/R button). Anyone expecting FPS-style
   pointer-lock look will think the mouse is broken until they drag.
4. **Known Phase-10c seams that will be visible:** skinned meshes receive
   but do not cast shadows; decals are collected but not yet projected onto
   geometry at runtime; strip particle systems render as camera-facing
   quads (ribbon approximation); viewer LOD fade uses radius-derived bands
   (REFR XLOD semantics unproven). Frame-level perceptual parity vs the
   original is Phase 12's RenderDoc gate — not claimed here.
5. **Pre-existing unarbitrated inconsistency (from the 10c status file):**
   the skinned shader and the static shader disagree on the directional
   light sign convention (`L = normalize(-dir)` vs `+dir`); one of them
   disagrees with the XCLL convention. If skinned characters look lit from
   the wrong side, that is this known seam, not a new bug.
6. The Bink route is the ffmpeg-substitute decoder (Phase 11 still owes the
   full .bik census + subtitle verification); the intro is the one video
   known to play.
