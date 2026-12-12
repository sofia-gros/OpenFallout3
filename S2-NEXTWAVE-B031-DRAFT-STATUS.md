# S2-NEXTWAVE-B031-DRAFT STATUS
完了: 2026-12-06 14:23 JST（下書きのみ。検証/PASS判定は後段フェーズ）
- scratch: step2-scratch-nextwave-b031/ rows.json 80行 traces.txt 72,009B、GEN除外0
- clone: vm-drafts/b031 branch nextwave-b031-draft commit af539e6（ローカルのみ）
- 実装: fo3_gamebryo_core に b031_* 8モジュール（全て400行以下）＋lib.rs登録
- テスト: cargo test -p fo3_gamebryo_core b031（flock/CARGO_BUILD_JOBS=2/専用target、終了後削除）: 28 passed / 0 failed。触ったファイルの警告0（既存ファイルの警告は対象外）
- 行別: 実装 42 / 部分（中核＋名前つきシーム）37 / 保留 1
  - 保留: ledger-G061:366 EvaluateAndApplyOutput — 台帳トレースが要約コメントのみで計算トレースが無く、挙動を発明しないため保留
- cargo の所在メモ: PATH既定に無く /home/hatch/workspace/.rustup/toolchains/1.99.1-*/bin/cargo を使用
