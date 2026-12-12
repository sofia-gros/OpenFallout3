# S2-BATCH-BESPOKE-6-2 STATUS

Lane: S2-BATCH-BESPOKE-6-2 (PC batch: snapshot build/test + ledger flips for 2 BESPOKE-6 fix rows)
Fix commit: e7f2dc58bafd290d21c0ee2d9032d8d9e3cd1fbd on port/s2-w65, base 353a664
File: crates/fo3_gamebryo_core/src/extra_data.rs (+34/-18)
Flip list: ledger-S001 L381 (0x0040c300 add_run_once_pack), L447 (0x0040d5d0 set_north_rotation)
Baselines (brief): both field5=関数がない未実装 NF=8; S001 合格=511; all-ledger 合格=5719. Expected post: S001 513, total 5721.

## Stage log
- [started] Status file created. Running UNPROVEN-MARKER GATE.
- [gate] UNPROVEN-MARKER GATE: PASS. RA-2: only hit is section heading "(d) save_size spot-check" whose body proves identity on every input class (brief-counted as PASS evidence, not a limitation marker). CK-2: no markers. S2-BESPOKE-6-FIX-STATUS.md: no markers. RA-2 verdicts: L381 PASS, L447 PASS. CK-2 verdict: PASS (check + check --tests exit 0, no extra_data.rs warnings).
- [snapshot] Proceeding to PC snapshot build/test.
- [snapshot] PC HEAD verified e7f2dc58bafd290d21c0ee2d9032d8d9e3cd1fbd. git archive of e7f2dc5 extracted to A:\tmp\s2snap-b6fix2 under lock token file A:\tmp\s2snap-b6fix2.lock; ALL extracted files' mtimes reset to NOW before build. cargo test -p fo3_gamebryo_core (cargo.exe, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2snap-b6fix2\target): CARGO_EXIT=0.
- [tripwire] PASS exactly: 349 passed / 0 failed. Named tests present and ok: extra_data::bespoke_get_or_create_tests::run_once_packs_creates_entry_and_adds_pack_once ... ok; extra_data::bespoke_get_or_create_tests::north_rotation_sets_or_creates_and_zero_removes ... ok. (First run aborted on a PowerShell NativeCommandError harness quirk — $ErrorActionPreference=Stop treating cargo stderr as fatal — before any build; fixed script, genuine full run followed.)
- [pre-flip] Re-read: L381/L447 both field5=関数がない未実装, NF=8; S001 合格=511; all-ledger 合格=5,719. All match brief baselines.
- [flip] DONE. Basis: fix commit e7f2dc58bafd290d21c0ee2d9032d8d9e3cd1fbd (extra_data.rs +34/-18); S2-RA-BESPOKE-6-FIX-2 PASS both rows; S2-CK-BESPOKE-6-FIX-2 PASS; this lane's snapshot test 349/0 with both named tests ok. Changed ONLY field 5 of ledger-S001 lines 381 and 447 to 合格.
- [post-flip] Recount: S001 合格=513; all-ledger 合格=5,721. Programmatic diff vs pre-flip copy: exactly lines 381 and 447 changed, only field 5 differs, all other fields byte-identical, NF=8 preserved.
- [cleanup] Snapshot target dir A:\tmp\s2snap-b6fix2\target DELETED (verified absent); snapshot source copy retained for the record. Disk: A: free 115.2 GB, C: free 32.5 GB — both above the 30 GB floors.

## VERDICT: PASS
Gate PASS; tripwire 349 passed / 0 failed with both fixed-row tests named and passing; pre 511/5,719 → post 513/5,721; cleanup confirmed.
