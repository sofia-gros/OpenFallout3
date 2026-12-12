# S2-CK-F3BLK-CA-38 STATUS

Lane: S2-CK-F3BLK-CA-38 — VM cargo-check (read-only) for F3BLK-CA slice 38
Evidence commit: f182295623ea7269dd827e061f4090ee17992bc4
PC worktree: A:\Project\openfo3-s2-w05, branch port/s2-w05
Package: fo3_ui
Target file: crates/fo3_ui/src/setting_collection.rs
READ-ONLY: no ledger/code edits.

## Stages
- [x] 1. PC rev-parse named commit — f182295623ea7269dd827e061f4090ee17992bc4 "port S026 block 38 (F3BLK-CA-38): 25 Setting initializers (0x00cb5ce0-0x00cb6630)", branch port/s2-w05 confirmed
- [x] 2. PC git archive — SHA-256 d66561d307181ea4878e7ea533d73d16c2f985fca274b90ee4db0d170930f16b, size 10618880
- [x] 3. scp done (waited for full transfer), VM SHA-256 d66561d307181ea4878e7ea533d73d16c2f985fca274b90ee4db0d170930f16b MATCHES PC, size 10618880
- [x] 4. Extracted via Python tarfile next()+extractfile(): 440 members, 0 length mismatches. Target file confirmed CA-38: THIRTY_EIGHTH_BLOCK_SETTINGS present (line 2587, 25 entries); aggregate [fn(); 950] at line 10314 ending with initialize_setting_move_swim_walk_base; registered_count==950 asserted line 11346; fMoveSwimWalkBase static at line 1511 (0x3f00_0000), also in block-38 expected table line 10197.
- [x] 5. VM cargo check -p fo3_ui under flock — EXIT 0, 22.94s cargo / 23s wall. Warnings: only the 2 known pre-existing fo3_esm ones (unused import `Read` in image_space.rs:32; unused mut in dial.rs:471). 0 errors, no fo3_ui warnings. Full log: step2-scratch-ck-ca38/cargo-check.log

## RESULT: PASS

## Log
- Started 2026-12-05 13:05 JST
- Completed 2026-12-05 ~13:07 JST
