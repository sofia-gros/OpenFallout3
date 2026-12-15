# OpenFallout3

<p align="center">
  <img src="docs/5.png" alt="OpenFallout3 Character & NPC Assembly" width="850">
</p>

<p align="center">
  <img src="docs/6.png" alt="Birth scene — CG00 (Vault 101)" width="850">
</p>

<p align="center">
  <strong>An open-source reimplementation of the Fallout 3 (Gamebryo 2.6) engine in Rust, written from scratch. In development.</strong>
</p>

<p align="center">
  <a href="README.md">日本語</a> | <strong>English</strong>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.80%2B-orange.svg?logo=rust" alt="Rust 1.80+"></a>
  <img src="https://img.shields.io/badge/Graphics-wgpu%20(Vulkan%2FDX12%2FMetal)-blue.svg?logo=wgpu" alt="wgpu (Vulkan/DX12/Metal)">
  <img src="https://img.shields.io/badge/Physics-Rapier3D-red.svg" alt="Rapier3D">
  <img src="https://img.shields.io/badge/Architecture-Gamebryo%202.6-success.svg" alt="Gamebryo 2.6">
  <img src="https://img.shields.io/badge/Tests-6000%2B%20Passing-brightgreen.svg" alt="Tests: 6000+ Passing">
</p>

## What works today

- **Full load order** — Resolves the load order for the base game and all five DLCs and loads the game data.
- **World rendering and walking** — Renders outdoor world spaces and interior cells, and lets you walk through them.
- **Characters and animation** — Assembles NPCs with clothing, equipment and hairstyles, and plays keyframe animation.
- **Movement and collision** — Moves along terrain and buildings, and walks up and down slopes and stairs.
- **Save files** — Loads save files from the original game and writes them back.
- **Movies** — Plays the game's Bink movies.

<p align="center">
  <img src="docs/1.png" alt="Capital Wasteland World Space" width="750">
</p>

<p align="center">
  <img src="docs/2.png" alt="Megaton Interior Cell Walkthrough" width="750">
</p>

## Build from source

You need the following.

- **Rust** — 1.80 or later (recent stable recommended)
- **Fallout 3 game data** — A legitimate Steam or GOG installation (`Fallout3.esm` and `Data/*.bsa`)
- **GPU** — An environment supporting Vulkan 1.2, DirectX 12 or Metal

```bash
git clone https://github.com/sofia-gros/OpenFallout3.git
cd OpenFallout3
cargo build --release
```

To run the viewer:

```bash
# Open the Megaton world space
cargo run --release -p fo3_game -- world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonWorld"

# Open Moriarty's Saloon (an interior cell)
cargo run --release -p fo3_game -- cell "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" "MegatonMoriartysSaloon"
```

The workspace has a full test suite (over 6,000 tests).

```bash
cargo test --workspace
```

<p align="center">
  <img src="docs/3.png" alt="Havok Collision Wireframes" width="750">
</p>

<p align="center">
  <img src="docs/4.png" alt="Exterior Exploration and Terrain Physics" width="750">
</p>

## Project status

This project is in development. It is not a finished game.

The game executable (fo3_game) boots and, on a real machine, plays from a new game through the birth scene (CG00) into the start of the toddler chapter (CG01). Quest and dialogue flow, voice and subtitles, and character creation (sex, name, race) all run end to end.

Connected so far:

- Quest and dialogue flow
- HUD and notifications
- The in-game clock
- Door lock and key checks
- The original game camera (the animated Camera1st node)

Work is now proceeding by comparing behaviour against the original on a real machine and connecting what remains: the remaining menus, presentation effects, and DLC-side conditions. Behaviour is implemented to match how the original game behaves. There is no release date for a finished version.

This software contains no Fallout 3 game assets (textures, meshes, sounds, master files or anything else). You need your own legitimate copy of the game data to use it. This project is not affiliated with, endorsed by or supported by Bethesda Softworks or ZeniMax Media. All trademarks belong to their respective owners.

## Licence

Released under the MIT Licence. See [LICENSE](LICENSE) for details.
