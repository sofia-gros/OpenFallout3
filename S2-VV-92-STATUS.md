# S2-VV-92 状態 (行 007f3370 転送方向の修正)

開始: 2026-12-07 23:10 JST。対象: 正典ファイル src/f3staging/f3blk_007e0000_o2.cpp の行 007f3370。仕様出典: ra-98/verdicts.tsv 当該行 (MISMATCH)。

## 仕様 (RA-98)
- version>=0x6c 分岐の m94/m98 を write4 から read4→set_u32(0x94)/set_u32(0x98) に変更。b117 vv86 テストの該当期待値も修正。
- m88/m8c の解決付き読み取りは継ぎ目内部差として触らない。

## 正典での自己確認 (適用前・自分で実施)
- 正典本文 (f3_decomp/src/f3staging/f3blk_007e0000_o2.cpp, n7f3370): base 呼出の後、m80/m84/m90 を同一の読み取り候補関数で読み、version>=0x6c で m94/m98 も同じ関数で読み、その後別関数で局所変数へ読んで m88/m8c へ格納する列を確認。仕様と一致。
- バイナリ (VM 解析コピー playercam-work/Fallout3.exe): md5 cca1519163124089e768cfe336c416a5 — 監査記録 (audit/rdata-values.md 等) の原典 md5 と一致を確認。
  - 0x007f3370 逆アセンブル (objdump, 自分で実施): 0x80/0x84/0x90 の3件、version 比較 (グローバル 0x1079ca4 の +0x80 バイト >= 0x6c) 後の 0x94/0x98 の2件、計5件全てが同一呼出先 0x454340 への call。続く2件は 0x454360 への call で局所変数経由で 0x88/0x8c へ格納。
  - 呼出先 0x454340: グローバル (units.json で当該ユニットの当該シンボルは実アドレス 0x01079ca4 と解決) を読み 0x6db490 へ jmp。0x6db490 はストリームバッファ (対象オブジェクト +0x14) を第2引数、呼出側フィールドポインタを第1引数、サイズを第3引数として memcpy 実装 (0xbffa60) を呼び、ストリーム位置をサイズ分進める = ストリーム→フィールドの読み取り。
  - 呼出先 0x454360: 0x6dcdd0 へ jmp し、同じく memcpy でストリーム→バッファへ読む (解決付き読み取り)。両呼出先とも読み取りで仕様と一致。食い違いなし。
- 編集先: step2-scratch-nextwave-b117/crate (b117 系統スクラッチ側、git 管理外)。PC 側ツリーと凍結ペイロードには触らない。

## 進捗
- 自己確認完了。コード修正完了。テスト完了 (下記)。状態: 完了。

## 適用した修正 (変更一覧、git 管理外スクラッチのため一覧記録)
- step2-scratch-nextwave-b117/crate/src/m5_large.rs (save_package_v_7f3370):
  - version>=0x6c 分岐の m94/m98 を write4(obj.u32_at(0x94/0x98)) から read4→set_u32(0x94)/set_u32(0x98) に変更 (仕様どおり)。
  - 見出しコメントを書き出し列から読み取り列の記述へ訂正。write4 継ぎ目引数は署名互換のため残し未使用 (_write4) — 書き出しは一切起きない。
  - m88/m8c の解決付き読み取り (現行は通常 read4 経由の格納) には触っていない (継ぎ目内部差の扱いどおり)。
- step2-scratch-nextwave-b117/crate/tests/vv86_tests.rs:
  - vv86_007f3370_first_fields_are_reads の期待値を修正: 読み列7件 [1000..7000] が 0x80/0x84/0x90/0x94/0x98/0x88/0x8c の順に格納され、書き出し列は空であることを固定。旧下書き (m94/m98 書き出し・読み5件) では 0x94=4000、書き出し空、読み列全消費の3点で失敗する判別力あり。
  - 追加テスト vv92_007f3370_below_version_skips_94_98_reads: version=0x6b では 0x94/0x98 の読みが起きずプリセット値保持、読み消費5件、書き出しなしを固定。
- 命名規則: 変更箇所に逆コンパイル由来の識別子はなし (grep 0件)。

## テスト結果 (実ログ: ~/workspace/openfallout3/vv-92/cargo-test.log)
- 実行方法: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/vv-92/target-tmp (終了後削除済)、対象クレート step2-scratch-nextwave-b117/crate で cargo test --offline、exit 0。
- 結果 (ログの test result 行を実読): lib unit 0件 + b117_tests 20 passed + vv86_tests 11 passed (当該行は修正1件+追加1件を含む) + vv88_tests 6 passed + doc 0件 = 合計 37 passed / 0 failed。

## 完了サマリ
行 007f3370 の転送方向不一致は修正済み。RA-98 仕様は正典本文とバイナリの双方で自己確認済みで、食い違いなし。PC 側ツリー・凍結ペイロードには触っていない。push なし (対象は git 管理外スクラッチ)。
