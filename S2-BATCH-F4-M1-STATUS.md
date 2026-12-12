# S2-BATCH-F4-M1 STATUS

Started: 2026-12-06 01:44 JST (lane start)
Gate: impl 115bafb on port/s2-w76; RA TESForm PASS, RA-2 MagicHitEffect PASS, CK-2 PASS.
Rows to flip:
- ledger-S003.tsv line 436 — VA 00455a70 — field5 関数がない未実装 -> 合格
- ledger-S015.tsv line 299 — VA 006b1ea0 — field5 関数がない未実装 -> 合格
Expected: total 5782 -> 5784; S003 592 -> 593; S015 7 -> 8. If FROM differs, STOP.

Progress:
- [x] Pre-flip recount: total 5782, S003 592, S015 7 — matches coordinator FROM. Targets verified: S003 L436 f1=00455a70 f5=関数がない未実装 (8 fields, VA unique); S015 L299 f1=006b1ea0 f5=関数がない未実装 (8 fields, VA unique).
- [x] PC snapshot proof: CARGO_EXIT=0. Genuine compile: "Compiling fo3_esm v0.1.0 (A:\Project\openfo3-s2-snap-f4m1\...)" + "Compiling fo3_gamebryo_core v0.1.0 (...)" in log. Results: fo3_esm lib 352/0; integration suites 9+1+6+8+5+6+2 = 37/0; fo3_gamebryo_core lib 433/0; doc-tests 0/0 x2. All match expected exactly.
- [x] Flip (field5 only, byte-level): S003 L436 and S015 L299 field5 関数がない未実装 -> 合格; split/rejoin on \n/\t, all other bytes preserved; line counts unchanged (688 / 552 split lines), field counts unchanged (8), both VAs still unique (1 occurrence each).
- [x] Post-flip recount: total 5784, S003 593, S015 8 — exactly as expected.
- [x] Cleanup + disk A:/C: snapshot dir A:\Project\openfo3-s2-snap-f4m1 (incl. private target-snap) deleted (snap_exists=False), A:\tmp\f4m1-snap.zip and f4m1-snap-test.log deleted (False/False), exit file and snap ps1 also removed from A:\tmp. Post-cleanup free: A 97.49 GB, C 32.47 GB — both above 30 GB floor. (A was 98.31 GB pre-run; net -0.82 GB despite snapshot removal, from cargo index/cache activity outside the snapshot.)

## RESULT: DONE — total 合格 5,782 -> 5,784 (S003 592->593, S015 7->8), snapshot-proven at 115bafb.

Notes:
- PC HEAD verified 115bafb7d5b5dc64a565f699d2db9a960131c833. Pre-cleanup disk: A 98.31 GB, C 32.48 GB free.
- Snapshot script scp'd to A:\tmp\f4m1-snap.ps1, SHA-256 verified both sides (39df68c4...). Running: git archive 115bafb -> A:\Project\openfo3-s2-snap-f4m1, all mtimes reset to now, private CARGO_TARGET_DIR inside snapshot, cargo test -p fo3_esm -p fo3_gamebryo_core (session proc_770eeeb3add0).
- Attempt 1 failed in harness only: PowerShell $ErrorActionPreference=Stop turned cargo stderr ("Updating crates.io index") into NativeCommandError before tests ran. Fixed script to run cargo via cmd /c with redirection and Continue; re-running fresh (script removes snapshot first).
