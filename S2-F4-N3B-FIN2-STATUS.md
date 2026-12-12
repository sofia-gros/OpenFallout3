# S2-F4-N3B-FIN2 — STATUS (finisher-ready)

Lane: second finisher for slice N3-B (4 destructor bodies). Predecessors stopped by execution-risk flags on own git output; per owner standing rule 2026-11-26 + order 2026-12-04 23:33, git/build/test on this project's worktrees is pre-authorized — flags on own output are noted here and work CONTINUES. No new flag hit this lane.
Base: 36905dfb1f9c90d0d4381869347e4d5f590c6bce -> branch port/s2-w95, PC worktree A:\Project\openfo3-s2-w95
Started: 2026-12-06 — COMPLETE

## Rows
- B-2 hkpPhysicsSystem — (ledger-G028.tsv, 298, 0098a0e0)
- B-3 hkp3AxisSweep — (ledger-G028.tsv, 351, 00997010)
- B-4 hkpStorageMeshShape — (ledger-G237.tsv, 2, 009d6380)
- B-5 hkpCharacterProxy — (ledger-G321.tsv, 10, 0091f0b0)

## Stage log
- [x] Status file created; predecessor statuses + SPEC §3 read; verification embedded in brief accepted (not redone); disassembly dumps re-read for all 4 bodies and matched to the implementation
- [x] w95 setup: git identity set (sofia-gros / sofiagros4@gmail.com), branch port/s2-w95 created from 36905df (origin already correct, no re-point)
- [x] Implementation in crates/fo3_nif/src/bhk_runtime_dtors.rs (+1,188 lines, appends only): destroy_hkp_physics_system, destroy_hkp3_axis_sweep, destroy_hkp_storage_mesh_shape, destroy_hkp_character_proxy, in N3-A style (descriptive port names only; no decompiler identifiers)
- [x] Scoped test on PC: cargo test -p fo3_nif, private CARGO_TARGET_DIR=A:\Project\openfo3-s2-w95\target-w95 — 226 passed, 0 failed (EXIT=0)
- [x] Commit (local, no push): 4a168615f208e638684d7141c035e9c54dbff711 on port/s2-w95

## Implementation notes (binary-faithful details)
- B-2: loop counts read once per loop (binary caches them in a register); array words re-read per iteration; arr1/arr4 gated object-release, arr2/arr3 gated word-counted release via the shared member release; frees arr4/arr3/arr2/arr1, elemSize 4, tag 0x17; final base table store 0xdcc494.
- B-3: row view sits 4 bytes into the 0x10 stride (data at view+0, capFlags at view+8), byte count = masked cap × 2; row words read unaligned (view is 4-aligned only); unconditional scalar free of the rows base; reverse frees +0xc4/+0xb8/+0xac elemSize 4; final array elemSize 0x10; tail base hook.
- B-4: ungated word-counted release per element (gate word read directly, as in the binary); free elemSize 4; tail base hook.
- B-5: listener loops pass owner+0x08 / owner+0x0c; zero stores of +0x90 (after loop 1) and +0x9c (before the world calls) are unconditional and pinned by tests reading the live fields inside the recording hooks; world lock (mode 0x1300) then world release, both unconditional; four frees in order, last elemSize 0x40; final base-table stores +0x0c=0xde7434, +0x08=0xdcd094, [0]=0xdcc494.

## SPEC corrections
- None.

## Pin limits (in-principle unpinnable)
- B-5 world lock's scratch output word: the binary passes the address of an uninitialised stack local as the lock call's second argument; its contents are neither read by the body afterwards nor observable in any modelled state, so only the world pointer and the fixed mode word 0x1300 are modelled and pinned.
- B-3 row-array interior beyond the two modelled row words (data/capFlags per row) is not modelled; the stride, view offset, ×2 byte count and sign gate are pinned by tests.
- All conditional stores/calls in the 4 bodies are otherwise pinned by tests in a non-no-op state (gates open and closed, counts zero and non-zero, negative capacity words, flag-bit masking).

## Tests
- Baseline: 217 (per brief, at base commit)
- After: 226 passed, 0 failed (+9 new tests: physics system ×2, axis sweep ×3, storage mesh shape ×2, character proxy ×2)

## Commit
- 4a168615f208e638684d7141c035e9c54dbff711 (branch port/s2-w95, local only, no push)
- Rows: B-2 (ledger-G028.tsv, 298, 0098a0e0), B-3 (ledger-G028.tsv, 351, 00997010), B-4 (ledger-G237.tsv, 2, 009d6380), B-5 (ledger-G321.tsv, 10, 0091f0b0)
- Note: untracked target-w95/ (private cargo target dir) remains in the worktree; no ledger rows flipped, STEP2-STATUS.md untouched (RA/CK are later lanes).
