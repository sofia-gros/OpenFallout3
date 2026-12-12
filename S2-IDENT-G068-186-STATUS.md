# S2-IDENT-G068-186 — STATUS: IN PROGRESS

Lane: VM only. Target: ledger G068:186 = InitializeGameSystems (VA 0x00854220, canon nimainsdm.cpp).
Hold reason to resolve: registration-table-driven callees unidentified.
Exe: p12-3-scratch/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 re-verified this lane.

## Plan
1. Disassemble body 0x854220..~0x85475e (capstone, pylibs from prior lane scratch).
2. Extract registrar calls FUN_00a64900(name_ptr, factory_ptr): read name strings from .rdata.
3. Disassemble registrar 0xa64900 to confirm table structure/semantics.
4. Verify each factory body: stored vtable -> RTTI class name must match registered name string (binary proof only; no guessing).
5. If identified: draft in clone vm-drafts/ident-g068-186 (branch ident-g068-186-draft), scoped tests under flock, local commit. No PASS self-certification.

## Log
- 2026-12-06 13:2x JST — lane start; WAVE2 status + callees json + ledger row 186/187 read; exe MD5 OK.

## Identification result (2026-12-06 ~13:35 JST) — SOLVED
- Registrar = 0x82b9e0: forwards (name, factory) to singleton registry object at global [0x108f104],
  whose insert method 0x8a8ef0 is a string-keyed hash-table insert (vtable+4 hash, +8 compare,
  +0xc entry alloc; buckets at obj+8, count at obj+0xc; entry: +0 next, +4 name key, factory stored).
- Body call census matches WAVE2 exactly: 97 call sites in body = 76 registrar calls + 21 other direct calls.
- All 76 (name string, factory VA) pairs extracted from call-site pushes (registrations.json).
- Factory verification via RTTI (factory_analysis.json, match_table.json): 69/76 factories construct
  exactly the registered class (final vtable -> COL -> TypeDescriptor name). 6 are ICF-folded bodies
  shared with the base class (NiParticles for NiAutoNormalParticles/NiRotatingParticles, NiParticlesData
  x3 data variants, NiAlphaAccumulator for NiClusterAccumulator, NiNode for NiCollisionSwitch) — the
  registered name string in .rdata is the binary-encoded registration key itself. NiTexturingProperty
  ctor stores its own vtable first (heuristic artifact), also a match.
=> Table-driven callees uniquely identified from binary evidence. Proceeding to draft.

## Draft (2026-12-06 ~13:45 JST)
- Clone: vm-drafts/ident-g068-186 (git clone --local from BASE), branch ident-g068-186-draft, git identity set.
- New module crates/fo3_nif/src/main_sdm.rs (registered in lib.rs): initialize_game_systems with
  guard flag, bound-word init (3-word copy + 0.0f store), 19 named seam hooks for the subsystem
  callees (evidence-based descriptive names), the proven single-ret no-op step called at its two
  positions, and all 76 register_object_loader calls in binary order with a 71-field factory set
  (shared factories shared exactly as in the binary). Tests: hook order, bound literals,
  all 76 name->factory mappings, second-call no-op.
- Running scoped tests now (flock + private target dir in scratch).

## Result (2026-12-06 ~14:05 JST) — IDENTIFIED + DRAFTED
- Tests: scoped `cargo test -p fo3_nif main_sdm` = 1 passed; full fo3_nif suite = 269 passed / 0 failed
  (flock -w 1800 + CARGO_BUILD_JOBS=2 + private CARGO_TARGET_DIR in scratch, deleted afterwards).
  Remaining warnings are pre-existing in fo3_esm / fo3_gamebryo_core, none from main_sdm.
- Commit: 5dde26c on branch ident-g068-186-draft in vm-drafts/ident-g068-186 (local only).
- Draft completeness note: the function body itself (guard, call order, bound init, 76 registrations)
  is fully drafted from the ledger trace + binary evidence. The 19 subsystem callees and the 71 factory
  bodies are other ledger rows, exposed as named seam hooks / factory fields per project convention;
  their own bodies are NOT part of this row. No PASS self-certification.
- Evidence files: step2-scratch-ident-g068-186/{registrations.json, factory_analysis.json,
  match_table.json, body_listing.txt, draft_gen.json}.
