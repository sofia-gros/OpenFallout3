# S2-CK-F3BLK-CA-36 STATUS

Lane: S2-CK-F3BLK-CA-36 — VM cargo-check pre-check for F3BLK-CA slice 36
Task: cargo check -p fo3_ui for commit 9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8
Branch (PC): port/s2-w05, worktree A:\Project\openfo3-s2-w05
Started: 2026-12-05 11:53 JST

## Stages
- [x] 1. PC rev-parse confirm named commit — 9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8, subject "port S026 block 36: 25 Setting initializers (0x00cb4a00-0x00cb5300)"
- [x] 2. PC git archive + SHA-256/size — PC SHA-256 E172B6F475C5D2232589D239DB71CB63041EC0B18A5F40D58C6200DAD05744F0, size 10588160 bytes
- [x] 3. scp tar to VM scratch, verify SHA-256 match — VM e172b6f475c5d2232589d239db71cb63041ec0b18a5f40d58c6200dad05744f0 == PC, size 10588160. NOTE: an intermediate status snapshot raced a partial file (7019520 bytes); waited for true scp completion and re-verified — final match exact.
- [x] 4. Python tarfile extract with per-member checks — members=440, files=377, bytes=10255830, all per-member length checks passed. THIRTY_SIXTH_BLOCK_SETTINGS present in setting_collection.rs (7 hits) and exported in lib.rs; aggregate `[fn(); 900]` at line 9778 and registered_count()==900 assertion present.
- [x] 5. VM cargo check -p fo3_ui (flock, CARGO_BUILD_JOBS=2) — DONE, exit 0

## Results — PASS
- Evidence commit: 9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8 (PC rev-parse confirmed, subject "port S026 block 36: 25 Setting initializers (0x00cb4a00-0x00cb5300)")
- Tar: PC SHA-256 E172B6F475C5D2232589D239DB71CB63041EC0B18A5F40D58C6200DAD05744F0, size 10588160 — VM SHA-256 e172b6f4…5744f0, MATCH exact.
- Extraction: 440 members, 377 files, 10255830 bytes, all per-member length checks passed. THIRTY_SIXTH_BLOCK_SETTINGS present; 900-entry aggregate `[fn(); 900]` confirmed.
- cargo check -p fo3_ui: EXIT 0, Finished dev profile in 20.53s. Log: step2-scratch-ck-ca36/cargo-check.log
- Warnings: ONLY the 2 known pre-existing fo3_esm warnings (unused import `Read` in image_space.rs:32; unused mut in dial.rs:471). No fo3_ui warnings, no new warnings.
- Lane DONE 2026-12-05 ~11:56 JST. READ-ONLY honoured: no ledger/code edits.

## Notes
- READ-ONLY: no ledger/code edits.
- If tool result flagged: note here and CONTINUE (owner pre-auth 2026-11-26 / 2026-12-04).
