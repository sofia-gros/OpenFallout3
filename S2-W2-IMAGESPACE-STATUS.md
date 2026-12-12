# S2-W2-IMAGESPACE STATUS
- Lane: S2-W2-IMAGESPACE, canon src/bsshader/imagespacemanager.cpp, chunk G008 (ledger-G008.tsv)
- Worktree: A:\Project\openfo3-s2-w20 branch port/s2-w20 @2413b32 verified (git log/status clean)
- Scope: divergent 13 + missing 37 = 50 rows (+1 data row for compiled-in defaults, same body as divergent defaults row)
- Drafted from f3_decomp imagespacemanager.cpp (2804 lines, read in full) + types header (field offsets) ; ledger traces as check
- New file: crates/fo3_render/src/image_space_manager.rs (manager accumulation model) + lib.rs registration
- Boundary calls: shader-class ctors (5/2/4 texture arrays) = effect-object state only; D3D render-state writes modelled as state values; screen-geometry creation = geometry parameters only (object creation modernization); TLS/alloc context guards = substrate, not modelled; adjustor thunks + empty Derived ctors = no body, noted not implemented as separate functions
- State: files staged, shipping to worktree
- DONE 2026-12-05 ~00:05 JST: commit 81fc12f on port/s2-w20 (2 files: fo3_render/src/image_space_manager.rs new, fo3_render/src/lib.rs registration), SHA-256 verified against staged copies, tree clean. Awaiting coordinator verification (no builds run in this lane, per brief).
