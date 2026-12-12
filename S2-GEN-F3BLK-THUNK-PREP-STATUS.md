# S2-GEN-F3BLK-THUNK-PREP — Status

Lane: VM-ONLY prep census for mechanical family #3 (f3blk_00c80000 thunks). No code changes, no ledger edits, no flips. No PC access.

- Started: 2026-12-05 12:52 JST
- Stage: DONE — deliverable written: step2-scratch-gen-thunk-prep/PREP-REPORT.md
- Exe MD5 verified: YES — cca1519163124089e768cfe336c416a5 (matches required)
- Ledger: audit/chunks/ledger-S025.tsv — 843 rows total; scope (canon_file src/f3staging/f3blk_00c80000_o2.cpp) = 820 rows; unflipped = 814 (未実装 677 + 中身が違う 137); + データ差異 5 + 現代化層 1; 合格/PASS = 0. Remaining 23 rows are port-only (移植側にのみ存在, canon_file '-').
- Clustering: 26 trace templates → 9 binary skeletons → 5 generation templates + 3 bespoke rows. SIGs are already uniform (all void f()); the real normalisation is trace-body rules N1–N6 (onexit spelling collapse, DAT_-arg dereference, phantom-ctor removal).
- Sample verification: named 24-row sample 24/24 template match (1 row with the D2 string-whitespace defect only); full sweep cross-checked all 814 rows — 802 clean, 12 string-literal artefacts, 0 template breaks, 0 VA disagreements.
- Generatable fraction: 811/814 (99.6%); bespoke = 0x00c85c80, 0x00c955d0, 0x00c99510.
- Ledger defects D1–D6 recorded in the report (D1 = phantom Setting ctor call in 522 traces; no VA mismaps, no duplicate function VAs).
- No code changes, no ledger edits, no flips, no PC access. Capstone 5.0.7 installed into the scratch venv (system python lacks it).
