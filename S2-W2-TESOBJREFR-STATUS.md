# S2-W2-TESOBJREFR lane status
- Started 2026-12-04 23:44 JST. Worktree A:\Project\openfo3-s2-w23 (port/s2-w23) @2413b32.
- Canon: tesobjectrefr_o2_variant.cpp 33 missing, tesobjectrefr_o2_nood_variant.cpp 2 missing in FUNCTION-INVENTORY.tsv (brief says 3; BY-FILE also says 3 - discrepancy flagged to coordinator; only 2 rows exist in inventory), tesobjectrefr.cpp 1, tesobjectcell_o2_variant.cpp 1. Total 37 rows.
- Spec: audit/chunks/ledger-G051.tsv traces for all 37 VAs (extracted to step2-scratch-tesobjrefr/traces.txt). TESCORE lane not landed yet - define against ledger traces, note dependency.
- Nature: these are Havok/Gamebryo O2-variant helpers inlined in the giant TU (bhk/Ni/Havok serialization), not TES record parsers.
- State: drafting port module in fo3_physics.
- Implemented: new crates/fo3_physics/src/refr_runtime.rs (37 functions, one per missing row) + pub mod in lib.rs. SHA-256 verified after scp.
- Commit 84ef8ff on port/s2-w23. No builds/tests (verification queue).
- DISCREPANCY: brief says nood_variant missing 3; FUNCTION-INVENTORY.tsv and ledger G051 contain only 2 missing rows for that file (0090e280, 00925880). Total implemented 37, not 38.
- Dependency: TESCORE status file had not landed at lane start; module is self-contained (closures/traits for collaborators), no TESCORE types assumed.
