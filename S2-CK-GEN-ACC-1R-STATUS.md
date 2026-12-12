# S2-CK-GEN-ACC-1R — VM cargo-check pre-check — **PASS**

- Commit: `7cf4d1ebcb17a4e60336390aa4382ad137bb7b93` (branch port/s2-w31), parent `9c12fe2c9f1a2fe3561e3dd47c191571e824ad99`
- Subject: STEP2 GEN-ACC-1R: 38 identified accessors of the ACC-1 remainder — TESForm/AlchemyItem/TESGrass/TESObjectLIGH/TESTexture1024/TESObjectTREE/TESWorldSpace/MagicTarget (fo3_esm), TileRect/TileText/Tile3D/TileMenu (fo3_ui), bhkCharacterController (fo3_physics), MobileObject (fo3_gamebryo_core), SaveGameManager/BGSLoadFormBuffer/SeenData (fo3_save), Actor/MiddleLowProcess (fo3_combat), DetailedActorPathHandler (fo3_navigation), ArchiveFile/CompressedArchiveFile/AudioLoadTask (fo3_bsa); parameters from exe bytes, 5 PROBABLE rows confirmed by vtable/call-site checks, 1 PROBABLE excluded
- Stat (PC, verified): **16 files changed, 798 insertions(+)** — matches expected (16 / +798 / parent 9c12fe2)
- Machine: VM only for check; archive produced on PC via ssh-pc.sh from `A:\Project\openfo3-s2-w31` at the NAMED commit (not HEAD)
- Scratch: `~/workspace/openfallout3/step2-scratch-ck-gen-acc-1r/` (tar, tree/, target/, cargo_check.log, extract_verify.log, lstree.txt)
- No code changes, no ledger edits, no PC builds, no pushes.

## Identity proof

- Tar: `ck-gen-acc-1r.tar`, size **14,817,280 bytes**
- SHA-256 PC: `ADAC08CDB5D43062CB311DB63331A18444DE37B4AEAEA522D460FB3C75FC0492`
- SHA-256 VM: `adac08cdb5d43062cb311db63331a18444de37b4aeaea522d460fb3c75fc0492` (identical, re-verified on PC after transfer — same hash/size)
- Extraction: Python tarfile member iteration (`next()` + `extractfile()`), chunked 64 KiB reads with per-member length checks (whole-buffer `read()` hit a tarfile ReadError on docs/2.png; chunked reads extracted cleanly — raw tar parse confirms archive is complete: 513 members, zero block at 14,808,064). Extracted **448 files** = `git ls-tree -r` file count (448).
- Note: Windows `git archive` emitted CRLF in text files; blob proof therefore used LF-normalized content, as specified.

### Per-file blob SHA-1 cross-proof vs `git ls-tree 7cf4d1e` — 16/16 MATCH (LF-normalized)

| File | Commit blob SHA-1 | Result |
|---|---|---|
| crates/fo3_bsa/src/archive_accessors.rs | 7bb48285fbdf9ba7b351d6a2a5d5d2ccca547b37 | MATCH |
| crates/fo3_bsa/src/lib.rs | 4f686c7fe0df1cee82f9f26b54981fa37d9ba548 | MATCH |
| crates/fo3_combat/src/ai_process.rs | 7f1f57bbd1f26b22ef1118406b1ffb6db27ea696 | MATCH |
| crates/fo3_esm/src/form_accessors.rs | 1b5667ea3812b1e8f002a31253003768c1a21f14 | MATCH |
| crates/fo3_esm/src/form_runtime.rs | e171a08783eb7a88746d0e1b3f145cb4298b5ef8 | MATCH |
| crates/fo3_esm/src/lib.rs | b4b867e2ad4f4a251fe134f0083a85cb2e137cd5 | MATCH |
| crates/fo3_gamebryo_core/src/lib.rs | 28ed77503f4e4e0d3ad96d0ab763dbd1af0cd2fb | MATCH |
| crates/fo3_gamebryo_core/src/mobile_object.rs | b3ebff4146b2f2e75c4cf7c5d1e2dc0614b398d2 | MATCH |
| crates/fo3_navigation/src/lib.rs | df1261f0145435b3a27f5ff037eb7076479d3165 | MATCH |
| crates/fo3_navigation/src/path_handler.rs | e4d06fd7478d08f078bd278c935a8f0bfa4c7dd6 | MATCH |
| crates/fo3_physics/src/character_controller.rs | 96baf657e9f976015681b2d6530de23c786be9c0 | MATCH |
| crates/fo3_physics/src/lib.rs | 93c0b0b54ecada92ccdc07e57365e0f351236679 | MATCH |
| crates/fo3_save/src/lib.rs | 839178d2596f5a1bd0db904e5bed26f99e6a4049 | MATCH |
| crates/fo3_save/src/load_save_accessors.rs | 1ab95c5a41cf276f5df5c7684080d9c3741158d5 | MATCH |
| crates/fo3_ui/src/lib.rs | 95d26c3c6fa3a8ef99940c2a6efb6d137b0f4140 | MATCH |
| crates/fo3_ui/src/tile_accessors.rs | 6c135a12f088b24c65e4a0de7fdc6b141a93b35d | MATCH |

## Cargo check (single workspace-scoped invocation, under flock)

Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm -p fo3_ui -p fo3_save -p fo3_combat -p fo3_bsa -p fo3_physics -p fo3_gamebryo_core -p fo3_navigation`
Toolchain: cargo/rustc **1.99.1** (rustup toolchain dir; ~/.cargo/bin shims absent on this VM).
**Exit code: 0.** Wall time 1m55s total; cargo reported `Finished dev profile in 1m 27s`. Log: `step2-scratch-ck-gen-acc-1r/cargo_check.log`.

Per-crate results (all eight checked; fo3_nif + fo3_script also checked as dependencies):

| Crate | Result | Warnings |
|---|---|---|
| fo3_esm | OK | 2 (pre-existing, untouched files) |
| fo3_ui | OK | 0 |
| fo3_save | OK | 0 |
| fo3_combat | OK | 0 |
| fo3_bsa | OK | 0 |
| fo3_physics | OK | 5 (pre-existing, untouched files) |
| fo3_gamebryo_core | OK | 1 (pre-existing, untouched file) |
| fo3_navigation | OK | 1 (pre-existing, untouched file) |

## Warnings (9 total, all verbatim from log; NONE in any of the 16 files changed by this commit; no manifest warnings at all)

- fo3_esm: `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32:29 (`use std::io::{self, Cursor, Read};`)
- fo3_esm: `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13 (`let mut finish_response = ...`)
- fo3_gamebryo_core: `warning: value assigned to world is never read` — crates/fo3_gamebryo_core/src/geometry.rs:907:29
- fo3_navigation: `warning: unused import: glam::Vec3` — crates/fo3_navigation/src/astar.rs:4:5
- fo3_physics: `warning: variable does not need to be mutable` — crates/fo3_physics/src/mopp/assembler.rs:1510:13 (`let mut low_size = low_size;`)
- fo3_physics: `warning: variable does not need to be mutable` — crates/fo3_physics/src/mopp/assembler.rs:1529:13 (`let mut high_size = high_size;`)
- fo3_physics: `warning: variable does not need to be mutable` — crates/fo3_physics/src/mopp/assembler.rs:2466:17 (`let mut current_info = ...`)
- fo3_physics: `warning: variable does not need to be mutable` — crates/fo3_physics/src/mopp/splitter.rs:62:72 (`mut high: i32` in `quick_sort_elements`)
- fo3_physics: `warning: variable does not need to be mutable` — crates/fo3_physics/src/mopp/splitter.rs:1332:77 (`mut high: i32` in `quick_sort_quad_elements`)

No new warnings in the eight crates' changed sources; no errors.

## Verdict: **PASS**
