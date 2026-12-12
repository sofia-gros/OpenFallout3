# S2-W2-NIAVOBJECT-FIX2 status — fix of the 2 MISMATCH rows from S2-RA-NIAVOBJECT-FULL

- Lane: S2-W2-NIAVOBJECT-FIX2 (implementation fix, code only — NO builds/tests run in this lane, per brief).
- Worktree: A:\Project\openfo3-s2-w16, branch port/s2-w16, base f6a3315.
- **Commit: d19e91c** (local only, no push; identity sofia-gros <sofiagros4@gmail.com>; tree clean after commit).
- File changed (only): crates/fo3_gamebryo_core/src/scene_graph.rs (+16 / −7). fo3_nif node.rs untouched — neither MISMATCH row lives there.
- Spec: ~/workspace/openfallout3/S2-RA-NIAVOBJECT-FULL-STATUS.md (its 2 MISMATCH rows). Both canon bodies re-verified in f3_decomp before writing (see per-row evidence).

## Row 00826550 — update_held_scene_object (niavobject.cpp, ledger-G067)

- Canon evidence: f3_decomp src/gamebryo2.2/corelibs/nimain/niavobject.cpp, FNV twin 0x00a59cf0 — body is the single unconditional statement `m_pkNode->UpdateSceneObject();` on the holder's held-node field. No null check, no branch.
- Port divergence (at f6a3315): `update_held_scene_object` wrapped the call in `if let Some(object) = held.object { … }` — a port-only guard that silently skipped the update when the holder was empty, where canon dereferences unconditionally (a null holder faults in canon).
- Fix: the guard is removed; the function now unwraps the held object and calls `update_scene_object` unconditionally.
- Semantics-translation note: canon's unconditional raw-pointer dereference is expressed in the port's ownership model as `Option::unwrap()` — an empty holder is a hard failure (panic), never a silent skip, and no undefined behaviour is introduced. The observable divergence (skip vs. fault) is eliminated; the doc comment on the function records this.

## Row 0082e990 — child_array_insert_at (ninode.cpp, ledger-G068)

- Canon evidence: f3_decomp src/gamebryo2.2/corelibs/nimain/ninode.cpp, FNV twin 0x00a5ebe0 — null element → `~0`; otherwise entries are shifted up one slot from the end down to the insert index (the topmost shift grows the array by one), and the element is then stored with the grow-capable setter at the requested index. For an index beyond the current size the shift loop does not run and the grow-capable store extends the array to index+1, leaving null slots in the gap. Return value is the requested index in all non-null cases.
- Port divergence (at f6a3315): `let index = index.min(array.len()); array.insert(index, element);` — an out-of-range index was clamped to the end, landing the element at a different position with a different final array length.
- Fix: the clamp is removed. In-range (`index < len`): `Vec::insert`, which shifts later entries up by one — same result as canon's shift loop. Out-of-range (`index >= len`): the array is padded with empty (`None`) slots up to the index and the element is appended at exactly that index, giving final length index+1 with empty gap slots — the grow-with-gaps behaviour. Null rejection (`u32::MAX`) and the returned index are unchanged.
- Note: the shared helper's only other caller, `attach_child_at` (row 0082ebc0, PASS in the re-audit), now also receives canon's grow behaviour through this helper, which is the behaviour its own canon body specifies for the same underlying array insert.

## Naming

- Grep over the changed file for decompiler identifiers (FUN_ / DAT_ / Cls_ / param_ / unk_ / GlobalObject) = 0 matches; the committed diff was also inspected line-by-line — only the two functions above (bodies + their doc comments) changed.

## Verification state

- No builds/tests were run in this lane (standing rule for implementation lanes). The 2 rows are ready for the coordinator's scoped re-audit + VM check + batch at w16 @ d19e91c; they are NOT flipped by this lane.
- No project output was flagged in this lane.
