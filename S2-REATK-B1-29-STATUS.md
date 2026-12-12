# S2-REATK-B1-29 STATUS (coding lane, VM only)
Updated: 2026-12-07 05:02 JST — DONE
## Bucket derivation (measured)
- Category-B rows in step2-scratch-hold-inventory/integrated_holds.tsv: 3,805 (unique VA 3,805).
- FUNCTION-INVENTORY entity: ~/workspace/openfallout3/FUNCTION-INVENTORY.tsv (49,355 VAs).
- Bucket (B rows whose VA absent from inventory) = 139 rows / 139 unique. Matches stated 139, difference 0.
- Attribution via f3_decomp/build/units.json -> target_vas.tsv. Distribution (135 attributed):
  f3blk_00500000:61, f3blk_006e0000:11, f3blk_004e0000:10, f3blk_00680000:9, f3blk_009c0000:7,
  f3blk_00420000:7, f3blk_004c0000:6, f3blk_00460000:5, f3blk_006a0000:5, f3blk_00940000:3,
  f3blk_00580000:3, f3blk_006c0000:2, f3blk_00600000:2, f3blk_005c0000:1, f3blk_007e0000:1,
  f3blk_00620000:1, f3blk_00aa0000:1. Unattributed 4: empty-VA row (B127 ledger-S005:423),
  00b9c020, 00e2d6c0, 11060712 (details in named_holds.tsv).
## Landed check (Window 125)
- Sources: all prior lanes' drafted.tsv (first column), inventory_missing_candidates.txt (76 VAs),
  seam ledger (step2-scratch-seam-ledger/seam_ledger.tsv — 0 hits for the remaining set), BASE crates grep (0 hits).
- Overlap: 103 of 139 already fully drafted by earlier B1 file lanes (incl. 00635be0 via the
  inventory-missing route) — recorded as collation memo in landed_overlap.txt, NOT re-drafted.
  Partial overlap: 0. Remaining: 35 VAs + empty-VA row.
## Bodies
- 32 of 35 remaining VAs recovered from canon files into bodies/, all brace balance 0, total 2,405 lines
  (trace_check.tsv). 3 VAs have no canon body (see named_holds).
## Drafting: DONE — Group 1 = all 32 draftable VAs (2,405 canon lines; below the ~11,000 guide because
only 2,405 draftable lines remained after the landed collation). Modules (all <=400 lines):
dispatch_a, extras, sound_pages, save_write, os_msg, actor_flags. drafted.tsv written.
## Tests
- Mid checkpoint: cargo check --offline --tests PASS (check_mid.log, request2; request1 failed on PATH
  only — cargo lives in the rustup toolchain dir, no code errors).
- cargo test --offline: first run 29 passed / 2 failed (test.log); both failures were expectation errors
  (006a0170 batch-boundary separator — canon keeps the trailing ", " when more pages remain, implementation
  was correct; wndproc 0x84 test env lacked os/renderer presence). Fixed expectations only, re-ran once:
  31 passed / 0 failed (test2.log, counts from log lines).
- Re-acquisitions: 3 flock acquisitions total, all waits 0s (flock.log). Breakdown: expectation 2,
  boundary 0, type 0, real bugs 0.
## Byte-order enumeration: applied in MAPPING — no explicit multi-byte integer writes to byte streams in
these bodies; raw struct writes are LE f32 sequences (examples enumerated); 1-byte flag writes are order-free.
No effect on code beyond confirming the writer seams log values+sizes for FIN.
## float->int casts: none exist in the 32 bodies (grep-verified); Rust `as` saturation never arises.
## Seams handed to FIN: all callees/globals are data-modelled (Window 128 note form in PLACEMENT.md):
provider lookups (extras/save_write), writer/stream seams, OS window-proc seams (def-proc, probes, cursor),
message-box routing seams, sprintf/stricmp equivalents in 006b7a70 (format uses Rust {:.1}; FIN to confirm
rounding vs C printf), type-chain/type-id identities in save_write.
## UB: not reproduced — 004e8bc0 f4 branch and 006e5130 msg 0x200 deref unconditionally (null = canon UB);
004e8de0 second provider call returning None after Some (canon null deref) modelled as 0. All noted in MAPPING.
## Naming grep: 0 hits for decompilation identifiers in own .rs (src + tests). Hex addresses appear only
as evidence comments, which is permitted.
## named_holds: 4 (empty VA; 00b9c020; 00e2d6c0; 11060712) — see named_holds.tsv with per-file follow-up shape.
## Counting note: bucket accounting = 103 landed (memo) + 32 drafted here + 4 named-hold = 139.
