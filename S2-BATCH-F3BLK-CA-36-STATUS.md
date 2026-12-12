# S2-BATCH-F3BLK-CA-36 — PC batch build/test + ledger flip, slice 36 (25 rows)

- Lane: S2-BATCH-F3BLK-CA-36, started 2026-12-05 11:56 JST — DONE 2026-12-05 ~12:05 JST.
- Implementation: slice 36 @ 9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8, PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Rows: ledger-S026.tsv lines 878–902, VAs 0x00cb4a00–0x00cb5300.

## Stage log
- [x] GATE GREP: NO HITS in S2-RA-F3BLK-CA-36-STATUS.md for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. RA verdict PASS 25/25. (RA "Frontier spot-check" heading concerns the line-903 frontier row, not scope rows.) No row stopped.
- [x] Serialization (a) snapshot dir: NO cargo/rustc running against A:\tmp\s2snap-w05 / A:\tmp\s2t-snap-w05 (stale 09:10 cmd driver for ca17 references the path in command text only, no cargo child). One unrelated cargo test -p fo3_esm in s2t-snap-w01 was running; waited ~4 min, it does not touch the w05 snapshot dir, so the mandatory condition was satisfied and the build proceeded.
- [x] Serialization (b) ledger pre-edit count: exactly 875 合格 (grep -c and verdict-field count both 875) — matches coordinator baseline. Lines 878–902 verified before flip: 8 fields each, VAs 0x00cb4a00–0x00cb5300 in order, verdict = 関数がない未実装.
- [x] Snapshot build/test — DONE. Script A:\Project\openfo3-re\staging\s2batch-ca36.ps1 (SHA-256 cadf293bab6dd4f8e2fe52c37456eabfb172e191c305b7f7e2198eaab520325a, verified after scp), git archive of 9aff7a5 -> A:\tmp\s2snap-w05 fresh, ALL extracted mtimes reset to now, target A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3. git_archive_exit=0, tar_exit=0.
  - Telemetry pre (2026-12-05T12:00:12+09:00): RAM 30.8%, GPU 37C, A: free 109.5 GB, C: free 31.6 GB. Post: RAM 31.4%, GPU 37C.
  - cargo check -p fo3_ui: exit 0 (warnings only in fo3_esm).
  - cargo test -p fo3_ui: exit 0 — **113 passed / 0 failed** (110 unit + 1 golden_formulas + 2 golden_real_data + 0 doc).
  - TRIPWIRE CLEAN: 113/0, NOT the 111/0 stale-binary signature. CA-36 named tests present and ok in A:\tmp\s2batch-ca36-test.out: thirty_sixth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_thirty_sixth_block_setting_once_and_lookup_finds_it.
- [x] Ledger flip lines 878–902 — DONE. Pre-edit 合格 = 875 (re-verified immediately before edit), post-edit 合格 = 900 (verified). Full-file diff vs pre-edit copy (step2-scratch-batch36/ledger-S026-pre-ca36.tsv): exactly lines 878–902 changed, each row still 8 fields, verdict field (field 5) = 合格, total lines unchanged (1362).

## Flip list (ledger-S026 lines 878–902, all flipped to 合格)
878 0x00cb4a00, 879 0x00cb4a60, 880 0x00cb4ac0, 881 0x00cb4b20, 882 0x00cb4b80, 883 0x00cb4be0, 884 0x00cb4c40, 885 0x00cb4ca0, 886 0x00cb4d00, 887 0x00cb4d60, 888 0x00cb4dc0, 889 0x00cb4e20, 890 0x00cb4e80, 891 0x00cb4ee0, 892 0x00cb4f40, 893 0x00cb4fa0, 894 0x00cb5000, 895 0x00cb5060, 896 0x00cb50c0, 897 0x00cb5120, 898 0x00cb5180, 899 0x00cb51e0, 900 0x00cb5240, 901 0x00cb52a0, 902 0x00cb5300.

No flagged tool results. No pushes / no GitHub writes. Local ledger edit only.
