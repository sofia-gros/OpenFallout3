# S2-INT-17 — Integration round 17 (ACC-4 into int6)

- Lane: S2-INT-17
- Started: 2026-12-05 16:28 JST
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD f28e94b43ee82ab03097cf9ede2d190a2ce5020e (INT-16), contained 4,959
- Merge source: A:\Project\openfo3-s2-w31, branch port/s2-w31, cap 2062aec803fe3837475e97f42797c72d52d0bb17 (GEN-ACC-4, 38 rows, 8 files)
- Expected merge-base: 7cf4d1e (VERIFY)
- Target contained after: 4,997
- Stage: VERIFIED — telemetry OK, heads verified, fetch + merge-base next

## Telemetry (16:29 JST)
- RAM free 21,138 MB; A: free 99.74 GB; C: free 30.86 GB (>=30 GB floor OK)
- GPU: 1591/8188 MiB used (nvidia-smi)
- Processes: NO_CARGO_RUSTC against int6 (none at all)

## Verification
- int6 HEAD == f28e94b43ee82ab03097cf9ede2d190a2ce5020e, branch port/int-20261205, CLEAN ✓
- w31 HEAD == 2062aec803fe3837475e97f42797c72d52d0bb17, branch port/s2-w31, CLEAN ✓
- Fetch: git fetch A:\Project\openfo3-s2-w31 2062aec...:refs/lanes/w31-acc4, FETCH_EXIT=0, ref verified
- Merge-base == 7cf4d1ebcb17a4e60336390aa4382ad137bb7b93 ✓ (exactly as expected)
- Delta (base..2062aec): exactly 8 files, +657/-2 — ai_process.rs, form_accessors.rs, bound_accessors.rs (new), gamebryo lib.rs, mobile_object.rs, display_accessors.rs (new), ui lib.rs, menu_accessors.rs (new) ✓
- NOTE: fetch exec output was flagged by an execution-risk check; this is the project's own git output — per owner standing pre-authorization (2026-11-26 / 2026-12-04), noted here and CONTINUING, not parking.

## Merge
- Conflict: ONLY crates/fo3_gamebryo_core/src/lib.rs (module declarations, expected category). HEAD side: reserved_noops + mobile_object; ACC-4 side: mobile_object + bound_accessors. Resolved by MECHANICAL UNION: reserved_noops + mobile_object + bound_accessors (all kept, nothing else touched). ai_process.rs / form_accessors.rs / mobile_object.rs auto-merged cleanly.
- Union script-verify: PASS — fn-name multisets (production + test fns) of all 8 merged files == multiset-union of HEAD (f28e94b) and w31 (2062aec) sides, per file (dump: step2-scratch-int17/int17-fns.txt, 846 lines).
- Merge commit: **39d7d22f33508c211e3f23b62c71186a2c4fe550** (parents f28e94b + 2062aec), 8 files +656/-1 vs first parent, tree CLEAN after commit. Local only, no push.

## Smoke — PASS
- Ran: cargo check --workspace + cargo test -p fo3_ui -p fo3_gamebryo_core -p fo3_esm -p fo3_combat on merged tree, private target A:\tmp\s2t-int17, CARGO_BUILD_JOBS=3, 16:31:52–16:39:29 JST (script A:\tmp\int17-smoke.ps1 via WMI PID 24680, windowless; SHA-256 480185a5... matched VM/PC). Log: A:\tmp\s2int17-smoke.log (copy: step2-scratch-int17/s2int17-smoke.txt).
- CHECK_EXIT=0 (workspace check clean), TEST_EXIT=0, zero FAILED lines.
- Passing totals (name-list extracted from log):
  - fo3_ui **210** = pre-merge 208 + 2 new ✓
  - fo3_gamebryo_core **49** = pre-merge 47 + 2 new ✓
  - fo3_esm **364** = pre-merge 361 + 3 new ✓
  - fo3_combat **95** total; ai_process-filtered **69** = pre-merge 67 + 2 new ✓
- All 9 ACC-4 new test names present and passing BY NAME: menu_identifiers, screen_dimension_defaults_and_conversion (fo3_ui); bound_shape_constants, projectile_unsigned_dword_field (fo3_gamebryo_core); perk_entry_signed_byte_field, npc_unsigned_dword_field, actor_base_enclosing_address (fo3_esm); player_character_layout, player_character_fields (fo3_combat).
- Superset argument: merge touched only the 8 ACC-4 files; the fn-multiset union verification above proves no production/test fn from either side was lost in them; all other files are byte-identical to pre-merge. Counts match pre-merge + new exactly per crate.

## Final state
- int6 HEAD: **39d7d22f33508c211e3f23b62c71186a2c4fe550**, branch port/int-20261205, tree CLEAN (verified after smoke)
- Contained: 4,959 + 38 = **4,997**
- No exe build (EXE-17 is a separate lane). No ledger rows flipped.
- Local commit only, NO push.
- Telemetry after: RAM free 21,122 MB; A: 97.97 GB; C: 30.86 GB (floor OK)

## Log
- 16:28 JST status written; 16:29 telemetry + HEAD verification PASS
- 16:30 fetch + merge-base 7cf4d1e verified; merge attempted — 1 conflict (gamebryo lib.rs), resolved by mechanical union; union multiset verify PASS all 8 files
- 16:31 merge committed 39d7d22; smoke launched
- 16:39 smoke done: CHECK_EXIT=0, TEST_EXIT=0, counts verified by name list
- Final: int6 clean at 39d7d22; contained 4,997 recorded
