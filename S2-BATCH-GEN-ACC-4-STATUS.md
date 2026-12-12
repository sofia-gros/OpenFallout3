# S2-BATCH-GEN-ACC-4 STATUS — DONE PASS
Lane: S2-BATCH-GEN-ACC-4 — PC snapshot build/test commit 2062aec, flip 38 rows
Subject: 2062aec803fe3837475e97f42797c72d52d0bb17 branch port/s2-w31
Script: A:\Project\openfo3-re\staging\snap_acc4.ps1 SHA-256 b6a31867bac2d1ca8a20c49378a78c0fc533035bbd73f627cd2e0335670b7695 (PC hash matched), WMI pid 30404
Gate: unproven-marker grep RA+IMPL = no hits; RA seams explicitly NON-BLOCKING.
Snapshot: git archive 2062aec -> A:\tmp\s2snap-w31, target A:\tmp\s2t-snap-w31, mtimes reset, lock removed on completion. CARGO_BUILD_JOBS=3.
Telemetry: RAM free 20614 MB mid; GPU 1591/8188 MiB; A free 101.47 GB; C free 30.87 GB pre+mid (>=30.5 ok).
cargo check exit 0. cargo test exits all 0, 0 failures:
- fo3_ui 202 passed (baseline 200, +2)
- fo3_gamebryo_core 25 passed (baseline 23, +2)
- fo3_esm 364 passed (baseline 361, +3)
- fo3_combat 39 passed (baseline 37, +2)
All totals exceed baselines (not stale). New ACC-4 test fns present in logs: menu_identifiers, screen_dimension_defaults_and_conversion, bound_shape_constants, projectile_unsigned_dword_field, perk_entry_signed_byte_field, npc_unsigned_dword_field, actor_base_enclosing_address, player_character_layout, player_character_fields.
Logs: step2-scratch-batch-gen-acc-4/test-*.log + snap-main.log; pre-flip copies in step2-scratch-batch-gen-acc-4/preflip/

## Flip list (38) + ledger pre/post pass counts (only record per Improvement #13)
- ledger-G011.tsv lines 130,140,141: pre 0 -> post 3
- ledger-S009.tsv lines 136,359,362,469: pre 0 -> post 4
- ledger-S013.tsv lines 528,529: pre 0 -> post 2
- ledger-S014.tsv lines 56,107,110,132,135,181,195,201,235,247,274,314,340,349,380: pre 0 -> post 15
- ledger-G015.tsv lines 16,79,111,156,185,204: pre 0 -> post 6
- ledger-G020.tsv lines 60,205,371,373,377,379,380,382: pre 0 -> post 8
Pre counts match coordinator baselines (all 0) and own reads; post counts match expected exactly.
Byte-diff vs pre-flip copies: exactly the 38 listed lines changed, field 5 only, 8 fields preserved. Excluded rows (G020:375 + 10 UNIDENTIFIED) untouched.
