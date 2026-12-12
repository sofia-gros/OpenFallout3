# S2-NEXTWAVE-B081-DRAFT STATUS: COMPLETE (draft in scratch, VM-only)

- Lane: S2-NEXTWAVE-B081-DRAFT (STEP2 draft-maximization, bundle B081 = 57 rows). PC not used (owner gaming).
- Extraction: step2-scratch-nextwave-b081/{extract_rows.py,rows.json,traces.txt} — exactly the typefamily.tsv bundle=B081 ledger:line set (57 rows, all ledger-G349.tsv, canon src/staging/blk_00d40000_o2.cpp). GEN-CLEAR exclusion: 0 rows.
- Execution-risk notice on the clone-creation exec result: recorded. Per the brief's scratch-fallback clause, NO work was done inside the clone vm-drafts/b081 (no edits/builds/git there). Draft body + tests completed in an independent crate in scratch: step2-scratch-nextwave-b081/crate/. Integration (placement, lib.rs registration, commit) is for the coordinator's finisher lane; placement map: step2-scratch-nextwave-b081/PLACEMENT.md. Commit hash: none (no commit made by this lane, by design of the fallback).
- Modules (all ≤400 lines, Japanese doc comments, no decompiler identifiers): b081_tables (265), b081_core (334), b081_core_b (115), b081_stats_ragdoll (297), b081_containers (195), b081_containers_b (327), lib.rs (10).
- Tests: cargo check --tests passed first (Window-88 step), then scoped cargo test under flock + CARGO_BUILD_JOBS=2 + private CARGO_TARGET_DIR: **27 passed / 0 failed**, warnings 0. Target dir deleted after the run.
- Counts: implemented 18 / partial 9 / holds 30 (all census HELD rows).

## Per-row table (ledger-G349.tsv line: result)
- 311 implemented — set_object (release→global-notify order, then clear; dead tail branch noted)
- 317 partial — init_and_call_fields: field construction + combine are seams; -1 writes to both slots and returning the second slot landed
- 330 implemented — init_object_table (slot order + tail byte 0)
- 331 implemented — init_input_dispatch_table (slot order + tail byte 1)
- 332 implemented — dispatch_to_type_1d_nodes (0x1d checks both sides, tail/call order per trace, returns 0)
- 333 implemented — register_collision_agent_table ((0x1d,-1) then (-1,0x1d), flags 0/1)
- 334 partial — reset_object_table: invoke-with-1 is a seam; vtable replacement landed; null-guarded
- 335 implemented — selector_scale_a (1→+2, 2→2x+1, else 4x, wrapping)
- 336 partial — reinitialize_object: base init is a seam; both vtable tokens + six field writes in trace order landed
- 341 implemented — selector_scale_b (1→+2, 2→2x+1, else 3x)
- 346 implemented — append_event forwards (a, b, 0, 8)
- 347 partial — new_ragdoll_bridge_atoms: identity rotations, all limit offsets/tau/stab landed; twist/plane angle globals are named constant seams (±0.5236 from the decomp's verified comment; exact bit values need RA confirmation)
- 348 implemented — InitializerRecord (11 initializer values in order)
- 350 implemented — init_from_helper (query→store, id→store, zeroes in trace order incl. 0x18/0x19 before 0x16/0x17)
- 351 partial — add_bridge_atom: grow/info-add are seams; fullness check (capacity & 0x3fffffff), value 7 push, 3× add(0x30,1,1) landed; nothing happens when not full
- 352 implemented — accumulate_buffer_stats (all switch cases incl. per-case pointer advance and final +1; code 0 stops)
- 353 implemented — load_from_stream (read result discarded, then tail seam)
- 354 partial — apply_to_all_entries: method-at-0x54 and inner dispatch are seams; count>0 loop and order landed; null-entry case is original undefined behaviour, out of scope and skipped
- 355 implemented — compare_data (equal-check, count compare, element loop with early break on false)
- 356 partial — update_constraint_entries: entity-set/report are seams; add/remove branches, filter-info merge (upper 16 from shell info | lower 16 of entry), prepare→warn→add order landed
- 357 implemented — save_entries (count, per-entry link id or 0, tail seam)
- 358 implemented — copy_container_keys_to_info (capacity growth = max(2×cap, n), count set, in-order copy)
- 360 partial — rebuild_child_shape_list: clone/map/base-copy are seams; snapshot→clear→regrow→per-child clone-and-store loop landed
- 362 implemented — apply_two_transforms (A with transform A, then B with transform B, same vector)
- 365 implemented — QuadHolder::get_value returns the stored quad
- 370 partial — compute_byte_scale: bytes=bits/8, v=((bytes−center)/divisor) as f32, inverse=1/v landed; center/divisor are global-constant seams (values not determinable from traces)
- 380 implemented — destroy_object forwards destroy(0)
- HOLD (30 rows, census held=HELD — GEN-lane identity resolution prerequisite, not GEN-CLEAR): 319, 323, 324, 363, 364, 366, 367, 368, 371, 373, 374, 378, 379, 381, 382, 383, 384, 385, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395, 396, 400
