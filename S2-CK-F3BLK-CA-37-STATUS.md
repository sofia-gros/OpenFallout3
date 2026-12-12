# S2-CK-F3BLK-CA-37 STATUS

Lane: S2-CK-F3BLK-CA-37 — VM cargo-check pre-check for F3BLK-CA slice 37
Evidence commit: b990c1dcdd669f57a750fd88da660be5f5894580
PC worktree: A:\Project\openfo3-s2-w05, branch port/s2-w05
Package: fo3_ui
READ-ONLY: no ledger/code edits.

## Stages
- [x] 1. PC rev-parse named commit — b990c1dcdd669f57a750fd88da660be5f5894580 "port S026 block 37: 25 Setting initializers (0x00cb5380-0x00cb5c80)"
- [x] 2. PC git archive — SHA-256 A07150F04896DACA9DFDF6CC797D8D3ACB89066FFD99F69C715CA93C1258E279, size 10598400
- [x] 3. scp done, VM SHA-256 a07150f0...e279 MATCHES PC, size 10598400
- [x] 4. Extracted: 440 members, 0 length mismatches. THIRTY_SEVENTH_BLOCK_SETTINGS present (line 2527, 25 entries); aggregate `[fn(); 925]` at line 10046, registered_count==925 asserted line 11051.
- [x] 5. VM cargo check -p fo3_ui under flock — EXIT 0, 18.69s. Warnings: only the 2 known pre-existing fo3_esm ones (unused import `Read` in image_space.rs:32; unused mut in dial.rs:471). 0 errors, no fo3_ui warnings. Full log: step2-scratch-ck-ca37/cargo-check.log

## RESULT: PASS

## Log
- Started 2026-12-05 ~11:59 JST
