# S2-F4-N6D-IMPL — Status

Slice N6-D: Magic family destructors, 7 rows. Base: 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (post-INT-39, to verify on PC int6 HEAD).
Worktree: PC A:\Project\openfo3-s2-w111, branch port/s2-w111. Scratch: step2-scratch-f4-n6d-impl/

## Stage
- [x] PC int6 HEAD verified == base (6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c)
- [x] Worktree created (local clone from openfo3-int6), branch port/s2-w111, git identity set, origin re-pointed, never pushed
- [x] Binary dumps re-pinned per body (7 VAs, from step2-scratch-f4-n5-prep/disasm)
- [x] Module implemented: crates/fo3_gamebryo_core/src/magic_dtors.rs (new), lib.rs +1 line at EOF. Placement: fo3_gamebryo_core (same crate as bs_temp_effect_dtors / tile_dtors precedents)
- [x] Tests green: cargo test -p fo3_gamebryo_core (PC, private CARGO_TARGET_DIR target-w111b) = **872 passed, 0 failed** (843 pre-existing + 29 new), doc-tests 0. NOTE: an earlier baseline check run mistakenly reused the w111 target dir from the int6 tree and poisoned its fingerprints (shared-target trap); the green run used the fresh target-w111b. Untracked target-w111/ and target-w111b/ dirs remain in the worktree (not committed).
- [x] Committed on port/s2-w111: **34af909ffd29539f7a4c128b05f37fc1383c9dea** — "S2-F4-N6D: Magic family destructors (7 rows)", 2 files, +2436 (new magic_dtors.rs + 1 line in lib.rs). Never pushed.

## Final row list (all 7 implemented + tested)
- D-1 ledger-S015.tsv:345 006a0600 AbsorbEffect
- D-2 ledger-S015.tsv:349 006a2740 ActiveEffect
- D-3 ledger-S015.tsv:418 006b3fa0 MagicProjectile
- D-4 ledger-S015.tsv:424 006a9000 MagicBallProjectile
- D-5 ledger-S015.tsv:434 006b2a90 MagicModelHitEffect
- D-6 ledger-S015.tsv:483 006b8b20 NonActorMagicCaster
- D-7 ledger-G021.tsv:56 007c4610 MissileProjectile

## Blast-radius (family bases at derived call sites, verified against binary)
- ActiveEffect base wired into AbsorbEffect tests via the real destroy_active_effect on the same object: list walk marks inherited items, double list destroy + head free, tile query — all in binary order after the absorb body's own releases (tests absorb_base_walk_marks_inherited_list_items, absorb_empty_object_runs_pair_call_and_base_only).
- MagicProjectile base wired into MagicBallProjectile tests via the real destroy_magic_projectile on the same object: component registry detach with planted handle, gate-byte update, member teardown — in binary order after the ball body's own steps (tests ball_base_runs_projectile_component_detach_on_same_object, ball_null_object_and_null_comparison_skip_the_global_update, ball_tile_sequence_and_payload_order).
- MissileProjectile has NO base call site (binary-verified; see disagreements above).

## SPEC-vs-binary disagreements (binary governed, per task)
- D-7 MissileProjectile: SPEC §4 claims tail-call to D-3 MagicProjectile body; the binary body calls ONLY its member hook (0x7cbe80) as the tail step — no base call exists. Implemented per binary. Ledger trace for the row also omits that member hook; binary governs.
- D-4 MagicBallProjectile: SPEC §4 says no global WRITES in slice; binary writes the shared accumulated float global ([0x1078750] -= clamped rate) when the queried owner differs from the comparison global. Implemented per binary (caller-supplied globals struct).
- D-3 MagicProjectile: SPEC's call order (429640, 764da0, 7665f0, 78bd00) differs from binary order: registry detach (component) → name resolve + registry remove → gated update → member teardown. Implemented per binary.
- D-2 ActiveEffect: binary runs the list-head destroy TWICE on the head (second time followed by the memory-manager free of the head); ledger trace shows it once. Implemented per binary.
- D-5 MagicModelHitEffect: binary frees name/extra through the memory-manager free (manager ecx), where the ledger trace narrates a different free entry; binary governs. Binary also has trailing re-releases of the model/controller slots and a final member-teardown call absent from the ledger trace; implemented per binary.
- Execution-risk flag note: one PC git-clone tool result was flagged by the runtime's execution-risk check; per the governing authorization (owner standing rule 2026-11-26 + order 2026-12-04), work continued.

## TEST-PIN coverage
- Every conditional store/call exercised in observable non-no-op states in the module tests (29 tests): list walk mark/stop conditions, both list destroys + head free, tile query true/false (effect), tile double-query true/true, true/false, false (ball), checked releases in null / decref-nonzero / decref-zero-delete branches for every released slot, detach with/without parent, registry detach handle, name length stored-0 / stored->0 / sentinel-scan->0 / sentinel-scan->0, gate byte set/clear (projectile + caster), ball owner null/equal/mismatch with positive/negative/NaN rate, payload present/absent, name empty/non-empty × owns byte set/clear, missile flag clear/set × target-paired/link-null/link-store × find null/found.
- In-principle-impossibility: MissileProjectile's base member is dereferenced by the binary with NO null check (a null base member has no defined result in canon) — the null-base-member state is not exercised. ActiveEffect's walk writes through a node's value word when only the next word is non-null (binary writes to value+0x24 unconditionally in that state; a null value there likewise has no defined result) — that state is not exercised.

## Rows
- D-1 ledger-S015.tsv:345 006a0600 AbsorbEffect
- D-2 ledger-S015.tsv:349 006a2740 ActiveEffect (base for D-1)
- D-3 ledger-S015.tsv:418 006b3fa0 MagicProjectile (base for D-4, D-7)
- D-4 ledger-S015.tsv:424 006a9000 MagicBallProjectile
- D-5 ledger-S015.tsv:434 006b2a90 MagicModelHitEffect
- D-6 ledger-S015.tsv:483 006b8b20 NonActorMagicCaster
- D-7 ledger-G021.tsv:56 007c4610 MissileProjectile

## Notes
- Started 2026-12-06. Reading dumps + base-tree idioms.
