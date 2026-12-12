# S2-VV-141 STATUS — 修正 f3blk_006e0000_o2.cpp MISMATCH 2行（006f9560／006f9d30）

- 担当: VV-141（VV-138 クレートの作業コピーで修正）
- 作業コピー: ~/workspace/openfallout3/vv-141/crate/（vv-138/crate のコピー）
- 正典: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp
- バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（実測一致）

## 結果（完了）

- 両行とも RA-149 の判定を正典＋バイナリで自分で裏付け、修正済み。差分は対象2行の範囲のみ（diff -r で vv-138 と比較し確認済み）。PASS 83行は不変。
- テスト: smoke 4 passed + 新規 vv141 5 passed / 0 failed（lib 0件、doc 0件）。ログ: ~/workspace/openfallout3/vv-141/logs/cargo-test.log

## 行ごとの証拠と修正

### 006f9560（part03.rs `maybe_show_message`）
- 文字列定数: VA 0x00de3790 → .rdata ファイルオフセット 0x9e2190。NUL 終端まで 65 バイトを LE デコード: u32 ワード列 0x65746e49, 0x63616672, 0x63495c65, 0x5c736e6f, 0x7373654d, 0x20656761, 0x6e6f6349, 0x6c675c73, 0x6d5f776f, 0x61737365, 0x765f6567, 0x746c7561, 0x5f796f62, 0x70727573, 0x65736972, 0x64642e64 → ASCII `Interface\Icons\Message Icons\glow_message_vaultboy_surprised.dds`（単一バックスラッシュ、65文字）。旧実装の値（末尾欠落、48文字）とは機械比較で不一致を確認。
- 浮動定数: VA 0x00dbcbd0 → オフセット 0x9bb5d0、バイト 00 00 00 40、LE u32 = 0x40000000、f32 = 2.0。
- バイナリ逆アセンブル（logs/disasm_006f9560.txt）: 0x6f95c8 で 0xdbcbd0 を flds、0x6f95d9 で 0xde3790 を push、0x6f95e1 で表示呼出。正典（75719-75727行）とも一致。
- 修正: show に渡す文字列リテラルを完全名に差し替え（Rust リテラル表記 `"Interface\\Icons\\Message Icons\\glow_message_vaultboy_surprised.dds"`、値は単一バックスラッシュ）。条件部・2.0 は不変。

### 006f9d30（part04.rs `compound_available`）
- 正典 47705-47739行とバイナリ逆アセンブル（logs/disasm_006f9d30.txt）で全分岐をトレース:
  - first check 真 → 即 true（0x6f9d44）
  - slot135 真: link 有り→対象有りなら flag bit（(word>>0x1c)&1）、対象無し→false（0x6f9d7a）。link 無し→0x6f9d7e で embedded check（0x40aec0）へ tail jump、その結果を返す
  - slot135 偽: link 有り→対象有りなら cond=flag bit、対象無し→cond=false（0x6f9da8 へ al=0 のまま到達）。link 無し→0x6f9d9c で embedded check を call し cond=その結果。cond 真→true、偽→slot104(0)（vtable 0x1a0、引数 0）が最終結果
- 修正: slot135=false 分岐の cond 計算を `Present(b)→b / Missing→false / Absent→embedded_check()` に変更（旧実装は Absent も false にし embedded check を呼ばなかった）。true 分岐は既に正しく不変。併せて同関数の doc コメントを実態に合わせて更新。

## テスト
- 新規 tests/vv141.rs（5件）: 文字列の完全名・長さ65・二重バックスラッシュ無し・2.0 の検証、表示ゲート（閾値未満→非表示、busy→表示、非active/無component→非表示）、compound の全分岐（first check 短絡、slot135 真偽 × Present/Missing/Absent、embedded/slot104 の呼出回数まで検証）
- 実行: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/vv-141/target（実行後削除済み）、cargo は rustup toolchain 1.99.1 の直接パス使用（rustup shim のデフォルト未設定のため）
- 結果: smoke 4 passed / vv141 5 passed / 0 failed。ログ: ~/workspace/openfallout3/vv-141/logs/cargo-test.log

## 進捗記録
- 開始〜正典確認〜バイナリ機械検証〜修正〜テスト全緑〜target 削除まで完了
