# S2-NEXTWAVE-B025-DRAFT — STATUS (final)

Lane: draft-only (no RA, no PASS self-certification). Verification is a later phase.
Period: 2026-12-06 13:17–13:40 JST. Machine: agent VM only (clone --local, scoped tests under flock).

## Setup
- Scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b025/ (rows.json = 94 work rows over
  the 13 canon files of B025; traces.txt = ledger traces for all 94; extract_rows.py follows b012).
- Work clone: ~/workspace/openfallout3/vm-drafts/b025, branch nextwave-b025-draft,
  git identity sofia-gros <sofiagros4@gmail.com>.
- GEN-CLEAR exclusion: typefamily.tsv GEN-CLEAR rows for B025 = 0. No rows excluded.

## Result
- Commit: 77064e8 (local only, not pushed) on top of BASE da77641.
- New modules (all < 400 lines): fo3_gamebryo_core: b025_particle_modifiers (376),
  b025_volume_emitter (60). fo3_physics: b025_collide_agents (331), b025_convex_contact (227),
  b025_solver_island (296), b025_toi_filter (223). Registered in both lib.rs files.
- Tests: scoped `cargo test -p fo3_gamebryo_core -p fo3_physics b025` under
  flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir in
  scratch (deleted after): **32 passed / 0 failed** (gamebryo 8, physics 24).
  Warnings in touched b025_* files: 0.
- Row outcome: implemented 39 / partial (core + named seams) 42 / held with reason 13 = 94.

## Per-row table (ledger:line VA — outcome)
### nipsysgravitymodifier.cpp (G072)
- 189 00ac2550 partial — base LinkObject delegation only (seam)
- 190 00ac2580 implemented — clone field copy (7 fields, trace order)
- 191 00ac25f0 partial — planar/no-decay/no-turbulence branch landed; decay/turbulence/radial
  branches and the two unknown coefficient constants are seams
- 193 00ac3120 partial — load version gates landed (0x0a00010e / user>20); stream reads seam
- 194 00ac3230 partial — save field-size sequence [4,4,4,4,4,1] landed; stream writer seam
- 195 00ac3330 partial — viewer labels, force-type names, object-name fallback landed; string array seam
### nipsyspositionmodifier.cpp (G072)
- 232 00ac5e10 implemented — ctor defaults (same body as 547)
- 257 00ac90a0 implemented — integrate positions (same body as 545)
- 258 00ac9140 partial — clone = fresh object + base copy seam only in trace
- 489/544: see drag/position RTTI rows below
- 544 00c28b90 held — returns address of a global RTTI object; no Rust equivalent
- 545 00c28bc0 implemented — integrate positions
- 546 00c28cb0 partial — viewer-string append: grow pattern noted, array type seam
- 547 00c31720 implemented — ctor defaults
### nipsysdragmodifier.cpp (G072)
- 329 00acc4c0 implemented — ctor defaults (unit-X, 0.05, infinity, infinity)
- 330 00acc510 partial — placement allocation (0x34) seam; ctor landed
- 331 00acc540 partial — clone field copy landed; allocation seam
- 333 00acc980 partial — load step sequence landed; stream seam
- 334 00acca20 implemented — equality logic
- 335 00accab0 partial — viewer labels landed; string array seam
- 489 00c2c0a0 held — returns address of a global RTTI object; no Rust equivalent
### nipsysvolumeemitter.cpp (G073)
- 71 00ac6230 partial — base LinkObject + loaded-object assignment seam
- 72 00ac6260 partial — base registration + virtual-slot seam
- 73 00ac6280 implemented — equality (presence matching)
- 74 00ac62f0 implemented — clone-map target resolution
- 75 00ac6350 partial — transform composition / virtual slot 0xb0 seam
- 76 00ac6410 partial — viewer row count landed; array grow seam
- 102 (unbound) held — canon body not bound in canon-index (EH funclet); only one
  assignment is known, the rest of the body is undetermined
### hkplistagent.cpp (G169)
- 2 009bec90 partial — internal-table forward + virtual call seam
- 3 009becc0 implemented — forward value to internal table (seam-shaped)
- 4 009bece0 implemented — forward (f32, f32, i32) to internal table
- 5 009bed10 partial — forward with argument-field extraction seam
- 6 009bed30 implemented — call-args assembly (incl. virtual result slot)
- 7 009beda0 partial — stdcall forward to sibling function (seam)
- 8 009bf020 partial — stdcall forward to sibling function (seam)
- 9 009bf050 partial — stdcall forward to sibling function (seam)
- 10 (data) partial — CallArgs layout landed; other struct layouts not in trace detail
### hkpagent1nmachineprocess.cpp (G194)
- 13 00a2b810 implemented — update-and-store (same body as 18)
- 14 00a2b820 partial — destination assembly: several field writes known, sub-calls seam
- 15 00a2b8c0 implemented — pair difference update (same body as 20)
- 16 (data) held — trace lists type names only; no field layouts given
- 18 00da4960 implemented — update-and-store
- 19 00da4970 partial — first ray-entry adjustment landed; remaining scan loop seam
- 20 00da4a50 implemented — pair difference update
### hkpconvexpiecemeshshape.cpp (G233)
- 2 00a77070 implemented — next key with -1 wrap
- 13 00e01010 partial — destructor + flag&1 release seam
- 14 00e01040 held — declaration-only in canon unit; no body
- 15 00e49040 implemented — 31-bit word bit read
- 16 00e490d0 partial — single destructor delegation (seam)
- 17 00e49410 partial — statistics: 3 array registrations landed as count; collector seam
### hkpsimplecontactconstraintdata.cpp (G278)
- 2 009ddcb0 implemented — set true
- 3 00a26160 implemented — forward to atom with its second field
- 4 00a26180 implemented — zero pair
- 5 00a261c0 implemented — returns 11
- 6 00a26310 partial — schema size / initial flags / element kind landed; atom realloc seam
- 7 00a268d0 partial — packet ctor field sequence partly known; block allocation seam, tail undetermined
- 8 00a26970 implemented — replace-or-append byte
- 9 00a26b70 held — trace is only a call fragment; body not given
- 10 00a28360 implemented — returns 0
- 11 (data) partial — annotated constants (0.3, 1/128) landed; layouts deferred to layout phase
### hkpconstraintsolversetup.cpp (G285)
- 2 00a0a5d0 implemented — block allocation feasibility
- 3 00a0a600 implemented — state reset with owner-notification seam
- 4 00a0a680 held — trace is a type-definition fragment; no function body
- 5 00a0aad0 held — trace is a struct-field fragment; no function body
- 6 00a0ac60 partial — allocator accessor core only (returns held allocator)
- 7 00a0b010 held — trace is a type-definition fragment; no function body
- 8 (data) held — layout list only; not landed in this lane
### hkpsimulationisland.cpp (G294)
- 73 00970d10 held — returns address of a global object; no Rust equivalent
- 76 0098ad50 partial — forward call with nested field seam
- 77 0098ad70 partial — forward call with holder field seam
- 78 0098adc0 implemented — swap-remove item + flag update
- 79 0098ae20 implemented — linear-search entry removal + flag update
- 80 0098ae70 implemented — stats merge (max + sums, returns other's last field)
- 81 0098b230 partial — connectivity logic landed; union-find internals seam
### hkpgskmanifoldutil.cpp (G305)
- 2 00a366a0 implemented — find-and-promote (same body as 9)
- 3 00a36820 implemented — release all entries (same body as 10)
- 4 00a381a0 partial — swap-with-last core; shift-copy loop and helper call seam
- 5 (data) held — struct field counts only; no layouts
- 9 00dad4d0 implemented — find-and-promote
- 10 00dad640 implemented — release all entries
- 11 00dad990 implemented — contact dispatch switch (handlers seam)
### hkpdefaulttoiresourcemgr.cpp (G314)
- 4 (data) held — globals named only; no values/layouts
- 5 00d9fb50 partial — two virtual-call sequence (seam)
- 6 00d9fb80 implemented — returns 0
- 7 00d9fb90 partial — ctor fields (pad=1, capacity=0x20000) landed; vtable pointer held (layout layer)
- 8 00d9fbb0 implemented — allocate TOI resources (predicate/allocator seams, trace literals)
- 9 00d9fc30 implemented — allocate memory via router seam
- 10 00d9fc70 partial — base destructor + flag&1 release seam
### hkpgroupcollisionfilter.cpp (G328)
- 3 00a73ad0 implemented — layer-mask accumulation (32 layers, 4 bands)
- 4 00a73df0 implemented — pair filter via filter-info lookup
- 5 00a73e30 implemented — ray filter via filter-info lookup
- 6 (data) held — no named globals in trace
- 8 00e45890 partial — base-offset (this-8) wrapper seam
- 9 00e458c0 partial — node-chain traversal + base-offset wrapper seam
- 10 00e45990 partial — base-offset (this-0x14) wrapper seam
