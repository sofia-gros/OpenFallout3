# S2-NEXTWAVE-B071-DRAFT STATUS
- 完了 2026-12-06 / VMのみ（PC不使用）
- 抽出: typefamily bundle=B071 から直接 70行（G061:33 + G351:37）。GEN-CLEAR行なし。scratch: step2-scratch-nextwave-b071/ (rows.json/traces.txt/extract_rows.py)
- 配置: vm-drafts/b071 branch nextwave-b071-draft, commit b49616e
  - crates/fo3_gamebryo_core/src/b071_sequence.rs (399行)
  - crates/fo3_gamebryo_core/src/b071_staging.rs (326行)
  - lib.rs 登録
- テスト: cargo test -p fo3_gamebryo_core b071 (flock/CARGO_BUILD_JOBS=2/プライベートtarget、削除済み) → 14 passed / 0 failed。触ったファイルの警告 0。
- 内訳: 実装 51 / 部分 17 / 保留 2 (HELD: G351:350 ACC-LOADRET, G351:362 SET-CONSTSTORE)
- 注記: キー区間探索はトレース通り「key>=table[low+1] で low を返す」形を保持（テスト期待値もトレース由来に修正）。近接マスクはトレースの D 二重検査をそのまま再現。
