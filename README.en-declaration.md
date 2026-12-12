# OpenFallout3

<p align="center">
  <img src="docs/5.png" alt="OpenFallout3 Character & NPC Assembly" width="850">
</p>

<p align="center">
  <strong>An open-source re-implementation of the Fallout 3 (Gamebryo 2.6) engine from scratch in Rust (in development)</strong>
</p>

<p align="center">
  <a href="README.md">日本語</a> | <strong>English</strong>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.80%2B-orange.svg?logo=rust" alt="Rust 1.80+"></a>
  <a href="https://wgpu.rs/"><img src="https://img.shields.io/badge/Graphics-wgpu%20(Vulkan%2FDX12%2FMetal)-blue.svg?logo=webgpu" alt="wgpu"></a>
  <a href="https://rapier.rs/"><img src="https://img.shields.io/badge/Physics-Rapier3D-red.svg" alt="Rapier3D"></a>
  <a href="AGENTS.md"><img src="https://img.shields.io/badge/Architecture-Gamebryo%202.6-success.svg" alt="Gamebryo 2.6"></a>
  <img src="https://img.shields.io/badge/Tests-3028%20Passing-brightgreen.svg" alt="Tests: 3028 Passing">
</p>

---

## Overview

**OpenFallout3** is an open-source project aiming to faithfully reimplement, from scratch in Rust, the foundation engine (Gamebryo 2.6) of Bethesda Softworks' landmark RPG *Fallout 3*, so that the game can be played comfortably, robustly, and at high frame rates on modern PCs.

Following precedents such as OpenMW, the reimplementation project for *Morrowind*, it reads the original binary formats directly — the master file `Fallout3.esm`, archives `*.bsa`, meshes `*.nif`, and keyframe animations `*.kf` — and builds rendering, skeletal skinning, rigid attachments, leveled item resolution, Havok collision-data conversion and physics, and a real-time character controller on top of the modern low-level graphics API (wgpu). Loading the complete load order, including the base game and all DLC, and rendering and walking the world are working. Game systems such as the script VM, combat/VATS, AI, and save/load are being implemented and verified as parts, and work continues on integrating them into a game, and on improving and verifying the accuracy of the engine's overall behavior.

## Project Status

**This project is a work in progress. It is not a finished game.** Where things stand:

- A first full implementation pass covering the whole engine and the game systems has been written. The project is now verifying those parts one by one and integrating them into a single tree.
- The currently runnable build is the viewer: the full load order (the base game and all DLC) loads, the world renders and can be walked, and existing save files load and round-trip.
- Quest and dialogue flow in actual play, the HUD, the in-game clock, door lock/key handling, and the original game camera are not yet wired into the runnable build.

No release date for a finished version is set. Progress is reported in this repository's update history.

---

## Key Features & Architecture

### 1. Asset & Binary Parsers (`crates/fo3_*`)
- **fo3_esm**: Direct streaming scan of `Fallout3.esm`, with deserialization for `CELL`, `REFR`, `LAND`, `STAT`, `DOOR`, `LIGHT`, `NPC_`, `ARMO`, `HAIR`, and `LVLI` records (data loading layer; see the Roadmap for the implementation status of the systems that handle the loaded data).
- **Complete Load Order Support**: Resolution of the plugin load order, including the base game `Fallout3.esm` and all DLC (Operation: Anchorage / The Pitt / Broken Steel / Point Lookout / Mothership Zeta), and parsing of all record types.
- **Recursive Leveled Item (LVLI) Engine**: Breadth-First Search (BFS) resolver that recursively unfolds nested leveled lists (weapons, armors, ammo) down to concrete equipment items.
- **fo3_bsa**: High-speed hash index lookup and real-time zlib streaming decompression for Bethesda Archive v104 format.
- **fo3_vfs**: Virtual File System merging multiple BSA archives with loose files, transparently handling cross-platform case-sensitivity and separator differences.
- **fo3_nif**: Binary block parser for Gamebryo 2.6 NIF (`v20.2.0.7`, `User Version 11`, `User Version 2 34`), faithfully reproducing `NiNode`, `BSFadeNode`, `NiTriShape`, `NiTriStrips`, `NiAlphaProperty`, `bhkRigidBody`, `bhkPackedNiTriStripsShape`, `NiSkinInstance`, and `BSDismemberSkinInstance`.

<p align="center">
  <img src="docs/1.png" alt="Capital Wasteland World Space" width="750">
</p>

### 2. GPU Rendering Engine (`crates/fo3_render`, `crates/fo3_viewer`)
- **wgpu (Vulkan / DirectX 12 / Metal)**: High-performance, modern low-level graphics pipeline.
- **Material & Shader Pipeline**: Sampling of diffuse maps, normal maps (with tangent / bitangent basis computation), and glow maps.
- **Landscape Multi-Texturing**: Terrain splatting combining cell-based base textures (BTXT) and elevation/slope-based blend layers (ATXT) via alpha compositing.
- **Gamebryo Rendering Sequence**: Strict separation of opaque passes (depth write enabled) and camera-distance-sorted transparent passes (alpha blend / alpha test).
- **Environment & Lighting**: Reconstructs directional light (sunlight), cell ambient light, environmental fog, and placed point light sources (`LIGHT` records).
- **Shadow Mapping & Weather / Image-Space Effects**: 2048-texel PCF shadow maps, and reproduction of sky, fog, and color tone via weather (`WTHR`) and image-space adjustments (`IMGS` / `IMAD`).

<p align="center">
  <img src="docs/2.png" alt="Megaton Interior Cell Walkthrough" width="750">
</p>

### 3. Physics & Character Controller (`crates/fo3_physics`)
- **Havok Collision Translation**: Maps NIF Havok physics blocks (Box, Sphere, Capsule, ConvexHull, TriMesh) and ESM `LAND` height grids into the physics engine.
- **Rigid Body Collisions & Debug Wireframes**: Handling of complex compound shapes and merged multi-mesh bodies. Physics wireframe rendering for debugging can be toggled in real time.
- **Kinematic Character Controller (KCC)**: Gravity, slope climbing, automatic stair stepping, ground detection, and sliding collision movement.
- **Hybrid Camera**: One-key toggle between an orbit camera for looking around and a first-person walkthrough mode.

<p align="center">
  <img src="docs/3.png" alt="Havok Collision Wireframes" width="750">
</p>

### 4. Actor, Skinning, Animation & Equipment System (`crates/fo3_render`, `crates/fo3_esm`)
- **NiSkinData / BSDismemberSkinInstance Skinning**: Vertex weight deformation over the skeletal bone hierarchy, bind-pose inverse matrix computation, and initial culling of dismemberment gore caps.
- **Gamebryo KF Keyframe Playback**: Bone pose evaluation supporting `NiTransformInterpolator` (linear / Slerp interpolation) and B-Spline interpolation (Cox-de Boor basis).
- **Bone Transform Overrides (`BoneTransformOverride`)**: Preserves the translation of joints that have no movement keys, mathematically maintaining accurate joint lengths and spans of the wrists and finger joints (approx. 9.8 units).
- **Multi-Part Actor Assembly**:
  - **Head**: Race-specific head meshes, with eyeballs (left/right) and mouth interior (upper/lower teeth, tongue) rigidly following (`Bip01 Head`).
  - **Armor & Clothing**: Automatic slot detection for torso clothing, hats, helmets, and gloves. Hair is hidden under helmets, and the cropped hairstyle (`Hat` shape) is exclusively culled when a hat is worn.
  - **Hands**: Glove NIFs are loaded with priority when gloves are equipped; gender-specific bare-hand meshes are assigned automatically.
  - **Weapon Mounting**: Automatic attachment of rifles, pistols, batons, and other weapons to the `"Weapon"` bone under the right hand (position: X=49, Y=1.8, Z=81).
  - **Hair Tinting**: Accurate hair color reproduction using `HCLR` color definitions and a natural fallback palette.

<p align="center">
  <img src="docs/4.png" alt="Exterior Exploration and Terrain Physics" width="750">
</p>

---

## Major Updates & Changelog

| Date | Milestone & Changes | Core Components |
| :--- | :--- | :--- |
| **2026-12-07** | **First Full Implementation Pass Complete — Verification & Integration Phase**<br>・A first implementation pass covering the whole engine and game systems has been written<br>・The parts are now being verified one by one and integrated into a single tree (this is not yet a consistently playable finished state) | All crates |
| **2026-12-05** | **Game System Parts Implemented & Verified: Combat, VATS, AI, Character (Game System Parts: Combat, VATS, AI, Character)**<br>・**Combat & VATS**: Damage calculation based on weapon/ammo data, hit and critical determination, and VATS probability calculation, implemented as parts and passed differential verification (integration into live gameplay, such as targeting, is in progress)<br>・**AI Packages**: Processing of `PACK` packages (travel, wait, follow, combat behavior) and pathfinding (`NAVM` navmesh), implemented and verified as parts (integration that drives NPCs in live gameplay is in progress)<br>・**Character & Pip-Boy**: Character generation, stats/Perk/inventory management, and the Pip-Boy screens, implemented as parts (display and operation in live gameplay are in progress) | `fo3_esm`<br>`fo3_script`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-12-04** | **Save Data & Media**<br>・**Save Data Read/Write**: Round-trip processing that loads real save data and writes it back byte-identically (wiring into in-game save/load operations is in progress)<br>・**Dialogue Voice & Lip Sync**: Loading and parsing of `INFO` dialogue voice data and `.lip` lip-sync data (dialogue playback in live gameplay is in progress)<br>・**Movies**: Decode verification of all 35 Bink movies (via an external decoder; in-engine playback is in progress) | `fo3_esm`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-12-04** | **Environment, Weather & Rendering Enhancements (Environment, Weather & Rendering)**<br>・**Weather Presentation**: Sky, clouds, fog, and precipitation rendering based on `WTHR` weather definitions (transitions over time await the in-game clock implementation)<br>・**Image-Space Effects**: Screen effects such as depth of field and color correction via `IMGS` / `IMAD`<br>・**Shadow Mapping**: Dynamic shadows with 2048-texel PCF shadow maps | `fo3_render`<br>`fo3_viewer` |
| **2026-12-03** | **Data Foundation: Complete Load Order & Scripting Foundation (Data Foundation: Load Order & Scripting)**<br>・**Complete Load Order**: Plugin resolution for the base game + all DLC, and parsing of all record types, completed<br>・**Script VM**: An engine that interprets and executes in-game script bytecode, implemented as a part (passed differential verification across all scripts; wiring into live gameplay is in progress). Condition (`CTDA`) evaluation engine (supported functions are being implemented and verified)<br>・**Effects System (parts)**: Implementation and verification of effect application and balance calculation based on magic effect (`MGEF`) archetypes | `fo3_esm`<br>`fo3_bsa`<br>`fo3_script` |
| **2026-09-13** | **Phase 10: Event-Driven Scripting & Quest Progression (Event-Driven Scripting & Quest Engine)**<br>・**Object Script & Event Block Binding**: Resolving `SCRI` subrecords across `REFR`, `DOOR`, `CONT`, `ACTI`; dispatching `Begin OnActivate` / `OnAdd` / `OnEquip` / `GameMode` blocks (implemented as parts)<br>・**Event Dispatcher & Activation Suppression**: Prioritized `OnActivate` execution and deferred opening/closing via in-script `Activate()`, implemented as parts (wiring into live player interaction is in progress)<br>・**VM Opcode & Control Flow Extension**: Parsing `If` / `ElseIf` / `Else` / `EndIf`, variable assignment, object reference-qualified commands (`Ref.Command`), `SetStage` / `GetStage`<br>・**Megaton Test Case**: Script stage progression for the "Moriarty's Saloon" scenario, implemented as parts and unit-verified (quest progression involving dialogue, terminal use, and cabinet unlocking does not run in the current playable build) | `fo3_esm`<br>`fo3_script`<br>`fo3_viewer` |
| **2026-09-13** | **Phase 9: Script VM & Dialogue 2D UI Renderer (Script VM & Dialogue UI)**<br>・**Font & 2D UI Renderer (`crates/fo3_render/ui`)**: Parser for the game's `.fnt` font format (following OpenMW `fontloader.cpp`), fallback bitmap font, frontmost 2D overlay render pipeline<br>・**ESM Script, Dialogue, & Terminal Parser (`crates/fo3_esm`)**: `SCPT` (bytecode/source/local variables), `GLOB`, `DIAL` / `INFO` (24-byte `CTDA` condition expressions / Result Script), `TERM` (menu items, body text, Result Script)<br>・**Script VM Engine (`crates/fo3_script`)**: Condition evaluation engine, local/global variable storage, quest stage progression, inventory checks/grants, unlock state management, Result Script execution<br>・**Dialogue & Terminal UI (parts) (`crates/fo3_viewer/ui`)**: `dialog_menu.xml` / `terminal_menu.xml` compliant layout and real-time font rendering, implemented as parts (wiring into live dialogue/terminal interaction is in progress) | `fo3_esm`<br>`fo3_script`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-09-12** | **Phase 6-D: GPU Hardware Skinning (GPU Skinning Engine)**<br>・**Bone Palette Uniform Buffers (`GpuBonePalette`)**: Replaced per-frame CPU vertex skinning and vertex buffer re-uploads (`write_buffer`) with 4-bone Linear Blend Skinning (LBS) evaluated entirely in vertex shaders<br>・**Gamebryo 2.6 `NiSkinPartition` Pipeline**: Transferred partition bone palette indices and weights as GPU vertex attributes (`location 6, 7`) to evaluate composite matrices $P_k = M_{\text{bone}} \cdot B_{\text{bone}} \cdot S_{\text{root}}$ in parallel on the GPU<br>・**Substantial Performance Optimization**: Minimized CPU overhead when rendering multiple NPCs simultaneously | `fo3_render`<br>`fo3_viewer` |
| **2026-09-12** | **Equipment Resolution Engine & Actor Visual Fixes**<br>・**Recursive Leveled Item (`LVLI`) Resolution**: BFS traversal of nested leveled lists, resolving missing equipment such as Vault 101 security guards' helmets, clothing, and weapons, and Lucas Simms' Chinese assault rifle<br>・**Havok Collision Misidentification Prevention**: Eliminated `ColGroupInfo` misidentification in weapon NIFs, accurately mounting guns and melee weapons to the right-hand `"Weapon"` bone<br>・**Rigid Uniform Initial Synchronization**: Initial pose buffer synchronization for hats, helmets, hairstyles, and weapons<br>・**Finger Compression Fix (`BoneTransformOverride`)**: Bind-pose joint lengths of bones without translation keys maintained at 100%<br>・**Hair Tint Correction**: Natural color fallback for actors without an `HCLR` definition | `fo3_esm`<br>`fo3_render`<br>`fo3_viewer` |
| **2026-09-11** | **Phase 6-C: In-Cell Actor Placement & Automatic Assembly (In-Cell NPC Assembly)**<br>・Auto-detection of `ACHR` / `NPC_` records in interior/exterior cells; batch assembly of gender-specific skeletons, bodies, heads, eyes, mouth parts, and hands<br>・Synchronized playback of idle animations (`ttnpchappysubtlelistena.kf`)<br>・Initial state culling for dismemberment gore caps | `fo3_render`<br>`fo3_viewer` |
| **2026-09-08** | **Phase 6-B: Keyframe Animation Player (`AnimationPlayer`)**<br>・`NiTransformInterpolator` (linear/Slerp) and B-Spline (Cox-de Boor basis) pose interpolation<br>・Hierarchical Forward Kinematics (FK) bone world recalculation pipeline | `fo3_render` |
| **2026-09-07** | **Phase 6-A: Skinning Engine & NIF Animation Block Parsers**<br>・Parsers for `NiSkinData`, `NiSkinPartition`, and `BSDismemberSkinInstance`, and CPU skinning<br>・Bind-pose inverse matrix transformations and vertex blending | `fo3_nif`<br>`fo3_render` |
| **2026-09-05** | **Phase 5: Physics Simulation Integration (Rapier3D / KCC)**<br>・Rigid body conversion of NIF Havok shapes and ESM landscape height grids<br>・Real-time Kinematic Character Controller with gravity, slopes, ground detection, sliding collision, and an FPS walkthrough mode | `fo3_physics`<br>`fo3_viewer` |
| **2026-09-03** | **Phase 4: ESM Spatial Reconstruction & Multi-Cell Streaming**<br>・Direct streaming of `Fallout3.esm` to reconstruct CELL / REFR / LAND / STAT / DOOR / LIGHT positions<br>・Multi-cell exterior streaming display for Megaton and the Capital Wasteland | `fo3_esm`<br>`fo3_viewer` |
| **2026-09-01** | **Phase 1–3: File Foundation, NIF Geometry, & wgpu Rendering**<br>・BSA v104 decompression, Virtual File System (VFS)<br>・NIF geometry parsing, normal mapping, alpha sorting, and terrain texture splatting | `fo3_bsa`<br>`fo3_vfs`<br>`fo3_nif`<br>`fo3_render` |

---

## Workspace Architecture

```
OpenFallout3/
├── crates/
│   ├── fo3_gamebryo_core/  # Gamebryo 2.6 primitives, math, transforms
│   ├── fo3_esm/            # ESM/ESP master file parser with recursive LVLI resolution
│   ├── fo3_bsa/            # BSA archive reader (v104, zlib decompression)
│   ├── fo3_vfs/            # Virtual File System (VFS)
│   ├── fo3_nif/            # NIF geometry & Havok collision block parser
│   ├── fo3_physics/        # Physics simulation (Rapier3D / KCC character controller)
│   ├── fo3_script/         # Script VM, condition evaluation engine (CTDA), variables
│   ├── fo3_render/         # wgpu rendering pipeline, scene graph, skinning, animation, 2D UI
│   └── fo3_viewer/         # Interactive 3D cell / world / actor viewer
├── docs/                   # Screenshots & technical documentation
├── knowledge/              # Binary format specifications & Gamebryo design notes
└── references/             # Primary literature (nif.xml, NifSkope, OpenMW C++ source)
```

---

## Prerequisites & Building

### Requirements
- **Rust**: 1.80+ (latest stable toolchain recommended)
- **Fallout 3**: A legitimate installation of Fallout 3 via Steam or GOG (`Fallout3.esm` and `Data/*.bsa`)
- **GPU**: Graphics environment supporting Vulkan 1.2, DirectX 12, or Metal

### Build
```bash
git clone https://github.com/sofia-gros/OpenFallout3.git
cd OpenFallout3
cargo build --release
```

### Run All Unit Tests (3,028 passing)
```bash
cargo test --workspace
```

---

## Viewer Usage

Use `fo3_viewer` to directly explore interior cells, wide-area world spaces, individual actors, and NIF meshes.

### 1. Interior Cells
Loads all actors (NPCs), lights, doors, static objects, and collision in the specified cell.

```bash
# Vault 101 Entrance (renders security guards' helmets, uniforms, and weapons, plus residents)
cargo run --release -p fo3_viewer -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "Vault101a"

# Megaton Moriarty's Saloon (Colin Moriarty, Gob, Nova and other residents with clothing and hair)
cargo run --release -p fo3_viewer -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonMoriartysSaloon"

# Springvale Elementary School
cargo run --release -p fo3_viewer -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "SpringvaleSchool01"
```

### 2. World Spaces
Explores wide-area terrain, structures, and placed NPCs in Megaton or the Capital Wasteland.

```bash
# Megaton (Sheriff Lucas Simms wearing hat, coat, and Chinese Assault Rifle)
cargo run --release -p fo3_viewer -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonWorld"

# Capital Wasteland (Wasteland)
cargo run --release -p fo3_viewer -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "Wasteland" -1 2

# Washington D.C. Ruins (DCWorld01)
cargo run --release -p fo3_viewer -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "DCWorld01"
```

### 3. Full Actor Assembly & Animation Playback (Actor)
```bash
# Wasteland clothing + idle animation (head, both eyes, mouth interior, hands, and fingers all linked)
cargo run --release -p fo3_viewer -- actor "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "meshes\armor\wastelandclothing01\outfitm.nif" "meshes\characters\_male\idleanims\ttnpchappysubtlelistena.kf"
```

### 4. Loading a Single NIF Mesh
```bash
cargo run --release -p fo3_viewer -- "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "meshes\weapons\1handpistol\10mmpistol.nif"
```

---

## Controls

| Key / Mouse | Action |
| :--- | :--- |
| **Tab / M** | Toggle camera mode (Orbit ⇔ FPS walkthrough mode) |
| **V** | Toggle First-Person ⇔ Third-Person (over-the-shoulder follow) view |
| **W / A / S / D** | Move Forward / Left / Backward / Right (in FPS walkthrough mode) |
| **Shift** | Toggle Walk ⇔ Run |
| **Space** | Jump / Ascend (in FPS walkthrough mode) |
| **Mouse Move** | Look rotation (Look) |
| **Mouse Left Drag** | Camera rotation (in orbit mode) |
| **Mouse Right Drag** | Camera pan (Pan) (in orbit mode) |
| **Mouse Wheel** | Zoom in / out (third-person, seamless first-person transitions, and orbit mode) |
| **C** | Toggle Havok collision wireframe display (Collision ON/OFF) |
| **F** | Toggle cell environment fog display (Fog ON/OFF) |
| **L** | Toggle viewer headlight (Light ON/OFF) |
| **R** | Automatically refocus camera target |
| **E** | Interact (door transitions and a few others only; locked doors, item pickup, NPC dialogue, and terminal use are in progress) |
| **T** | Go back in terminal screens (dialogue/terminal UI in progress) |
| **Esc** | Exit viewer |

---

## Roadmap

| Phase | Description | Status |
| :--- | :--- | :--- |
| **Phase 1: File Foundation** | BSA v104 decompression, Virtual File System (VFS) | **Complete** |
| **Phase 2: 3D Mesh Parsing** | Gamebryo 2.6 NIF core nodes, geometry, and material parsing | **Complete** |
| **Phase 3: Rendering** | wgpu, normal maps, specular, alpha sorting, terrain splatting | **Complete** |
| **Phase 4: ESM Spatial Reconstruction** | CELL, REFR, STAT, LAND, and LIGHT spatial placement | **Complete** |
| **Phase 5: Collision & Physics** | Havok collision conversion, Rapier3D integration, real-time KCC movement | **Complete** |
| **Phase 6-A/B: Skinning & Animation** | NiSkinData skinning, KF interpolation, multi-part actor assembly | **Complete** |
| **Phase 6-C: In-Cell NPC Assembly & Equipment** | In-cell NPC placement in interior/exterior cells, recursive LVLI resolution, hat/weapon/clothing slot resolution | **Complete** |
| **Phase 6-D: GPU Skinning** | Reduced rendering load via bone palette lookups in the vertex shader | **Complete** |
| **Phase 7: Interaction** | Crosshair physics raycast (wall occlusion checks), open/close animations for some doors, container lid separation, item pickup & inventory implemented as parts (lock/key checks not yet supported) | **In Progress (Partial)** |
| **Phase 8: Character & Camera** | Player actor assembly, first/third-person view toggle (viewer implementation; the original game camera is in progress), KF-driven locomotion state machine (Walk/Run/Jump) | **In Progress** |
| **Phase 9: Script VM & Dialogue/UI** | DIAL/INFO dialogue topics, TERM terminal screens, font & 2D UI renderer, CTDA condition expressions, Result Script VM execution | **In Progress (Partial)** |
| **Phase 10: Event-Driven Scripting & Quests** | Object script binding, event block dispatch (`OnActivate`), control flow (`If/Else`), QUST quest stage progression, Megaton test case (parts level) | **In Progress (Partial)** |
| **Phase 11: Game Systems** | Combat & VATS, AI packages & navmesh pathfinding, character generation & Pip-Boy, effects (MGEF) system | **In Progress (Partial)** |
| **Phase 12: Save/Load & Media** | Save data read/write, dialogue voice & lip sync, Bink movie decode verification, weather & image-space effects | **In Progress** |
| **Phase 13: Behavior Verification & Portability** | Improving and verifying the accuracy of the engine's overall behavior; multi-platform support via Vulkan (including Android) | **In Progress** |

---

## Known Issues / In Progress

1. **Excluding Debug Markers**: Fixing the issue where physical collision is generated for Gamebryo editor/debug markers and similar objects.
2. **Actor Display Consistency**:
   - Investigating and restoring the re-disappearing NPC eye (Eye) meshes.
   - Equipment selection rules for NPCs carrying multiple equipment items in their inventory (following the original Fallout 3 system).
   - Adding physical collision to NPC actors.
3. **Character Generation Accuracy**: Improving the accuracy of NPC facial reproduction based on FaceGen parameters.
4. **Z-Fighting**: Eliminating flickering between meshes that overlap at identical positions, such as walls and floors.
5. **Locked Doors**: Because key/lockpick checks are not yet implemented, locked doors (40 of them) currently do not open.
6. **HUD and In-Game Clock**: The HUD shows only the crosshair, and the in-game clock remains stopped.
7. **Game Camera**: The current camera is a viewer camera (the original game camera is in progress). There is a known issue where horizontal mouse look is inverted.

---

## Disclaimer

- This software is an open-source game engine reimplementation and contains no Fallout 3 game assets whatsoever (textures, meshes, sounds, master files, etc.). A legitimate copy of the game data, owned by the user, is required to run it.
- This project is not affiliated with, endorsed by, or supported by Bethesda Softworks or ZeniMax Media.
- All trademarks and registered trademarks are the property of their respective owners.
