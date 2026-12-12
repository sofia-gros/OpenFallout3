# gen10（64bit 対応トラック）作業ログ

2026-12-10 17:21 開始。成果物は ARCH64-REPORT.md。公式台帳は変更していない。

## 17:23 環境の実測
- PC の rustup 導入済みターゲット（stable）: x86_64-pc-windows-msvc、aarch64-linux-android、wasm32 系のみ。**i686-pc-windows-msvc は未導入だった** → 本レーンで `rustup target add i686-pc-windows-msvc` を実施し導入済み（32 ビット対照ビルドのため）。
- PC の統合ツリー A:\Project\openfo3-integrate は @112e6c9（クリーン）。target/ 直下は debug/release のみ＝**これまでの Rust ビルドは全てホスト既定の x86_64**。稼働ツリー openfo3-int6 も同じ（target 直下のみ）。
- 作業コピーを A:\Project\openfo3-gen10\ に作成（integrate の robocopy コピー＋gen2/genharness の scp コピー）。ビルド計測はこのコピーで実施し、統合ツリー本体には触らない。
- Start-Process での detached 起動はセッション 0 で定着しなかったため、ドライバは SSH セッション内で直接実行に切り替えた。

## 17:2x VM 側センサス（対象: wiring/main-tree @4cba389、移植側 1,310 ファイル・543,584 行）
- ポインタ→u32 の切り捨てキャスト: **0 件**。transmute は 4 件のみで全て幅整合な形（usize 経由／ポインタ同士）。
- 状態構造体のポインタ的フィールドは `usize` で持つ約束（コメントで「Pointer-width」と明記された箇所 5 件、usize フィールド 835 件、生ポインタフィールド 182 件）。パディングは 64 ビット幅前提で計算されている（例: fo3_bsa ArchiveFileState）。
- サイズ表明 `assert_eq!(size_of::<T>(), 定数)` は **42 件・12 ファイル**。定数は x86_64 レイアウトの値 → i686 では表明が落ちる見込み（ビルド対照で実測する）。
- target_arch cfg は fo3_physics の 1 対のみ（x86_64 で SSE rsqrt、それ以外はスカラー）。
- 配線背骨（graft-tree の fo3_spine）は VA を u32 キーで保持（呼出エッジ 216,370 件も u32 ペア）＝正典アドレス空間のキーでありホスト幅非依存。スロット引数のポインタは usize。
- 生成器 env モデル（gen2/genharness/src/env.rs, 405 行）: モデル内ポインタは全てフィクスチャへの u32 オフセット（PTR_NULL=u32::MAX）で、ホストポインタへの変換は皆無。`as usize` は全て拡大方向。→ 幅非依存の設計であることを静的に確認（ビルド実測は PC 側で実施中）。

## 17:3x ビルド実測（PC、A:\Project\openfo3-gen10\ の作業コピー、統合ツリー @112e6c9 の複製）
- cargo check（workspace）: **x86_64 exit 0（1m13s）／i686 exit 0（57s）**。警告は両幅で完全同一（ユニーク 236 件、差分ゼロ）。
- genharness（env モデル）: x86_64 check＋build exit 0、i686 check exit 0。x86_64 ビルドのバイナリは起動して引数なし時の通常動作（ケースファイル引数の読み取りで panic 終了）を確認。
- テスト x86_64: 初回は外部要因で途中終了（17 suites 時点で打ち切り、失敗 0）。再実行で **125 suites・7,201 tests・失敗 0・exit 0** を確認。
- テスト i686: 当初はコンパイルエラー 1 件で停止 —— fo3_gamebryo_core のテストヘルパ `composed`（(high as usize) << 32）が 32 ビット幅で溢れるとコンパイラが証明できる形だった。本体ライブラリではなくテスト側の 1 関数。
  - 幅非依存化の修正案を作業コピーに適用して検証: i686 はこのエラーを通過。x86_64 の fo3_gamebryo_core は 33 suites・2,780 tests・失敗 0 で不変を確認。→ 報告に「提案」として収録（統合ツリー本体には未適用）。
- テスト i686（修正後）: fo3_bsa の lib テストが **STATUS_ACCESS_VIOLATION でクラッシュ**。単スレッド再実行で特定: `archive_accessors::fam4_m2_dtor_tests::archive_file_destroy_full_order`。テストフィクスチャ fake_owner がテーブル第 2 エントリをバイトオフセット 8（64 ビット形状）に書くなど、64 ビットのポインタ形状を決め打ちしているため、i686 では壊れた表を呼んで落ちる。製品コード側の destroy 本体はフィールド名アクセスで幅整合。
  - fo3_bsa を除いた残り全 crate の i686 テストを実行中（サイズ表明 42 件の成否を含む）。

## 18:1x テスト実測の確定と納品
- x86_64 テスト再実行: **125 suites・7,201 passed・0 failed・exit 0**（完走）。
- i686 テスト（composed 修正後の作業コピー）: fo3_bsa lib が AV クラッシュ（archive_file_destroy_full_order、fake_owner のテーブル第 2 エントリをオフセット 8 に書く 64 ビット形状決め打ち）。除外継続で 20 suites・1,742 passed・0 failed の後、fo3_gamebryo_core lib も AV クラッシュ（bs_simple_array_dtors の compound_frustum_interleaves_release_and_table_reset を単スレッドで特定）。同系統の障害。
- fo3_bsa lib（クラッシュテスト除く）: 51 passed・2 failed = サイズ表明 2 件（ArchiveFileState、表明 352 バイト vs i686 実測 344 バイト、差は拡大ポインタ 2 本ぶん）。
- composed 修正の x86_64 回帰確認: fo3_gamebryo_core 33 suites・2,780 passed・0 failed。
- 納品: ARCH64-REPORT.md。指標は R（保持依存行数）= 現在 15,781 行、Rust 側の 64bit 残件は 0 件。
