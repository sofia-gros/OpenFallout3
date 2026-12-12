# S2-VV-172-STATUS — 0043a670 専任修正レーン（完了）

開始: 2026-12-08 13:07 JST / 完了: 2026-12-08
バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5
正典: f3blk_00420000_o2.cpp 行30387–31317（931行）、関数本体は相対行792–929
最終形: 新規クレート ~/workspace/openfallout3/vv-172/crate/（src/lib.rs 本体、
tests/t.rs 弁別テスト7件）。既存の下書きツリーは無編集。台帳フリップなし。

## 転写範囲
0043a670 の関数本体を全転写した（hold なし）。要素トレースメモは
vv-172/scratch/trace-memo.md、正典抽出は vv-172/scratch/canon/0043a670.cpp、
objdump は vv-172/scratch/objdump.txt。

## 根拠（正典＋バイナリで自己裏付け、VV-163/166 の主張は未採用のまま検証）
- VV-163 の3指摘はいずれも正典・バイナリで確認できたため復元した:
  (1) 高さは ReloadHeight(0) の呼出（snapshot 化を排除、呼出回数をテストで数える）。
  (2) 先頭 world 分岐は handler 取得2回評価＋b90(point,15)＋p310(point) の3要素
      （バイナリ 0x43a6a7〜0x43a6c2 で 501cc0 を2回呼ぶことを確認）。
  (3) root は bare 評価1回＋drop_flag 評価＋reset69 呼出（root_eval は全体で3回）。
- 定数の機械照合: 中心スケール double 4096.0（VA 0xdb8d70、fileoff 0x9b7770、
  LE 000000000000b040）、加算 double 0.5（VA 0xdb7de8、fileoff 0x9b67e8）。
  バイナリ 0x43ab76〜 が fild→+0.5→×4096.0 の f64 演算後に f32 格納であるため、
  中心計算は f64 で実装した（下書きの f32 演算は不一致）。
- パス文字列: バイナリ fileoff 0x9b7550 のバイト列は小文字の
  "c:\_Fallout3\Platforms\Common\Code\Fallout Shared\TES.cpp" であり、
  正典本文の "D:\..." 表記と食い違う。機械照合を優先しバイナリのバイト列を採用。
- フェード値は大域設定フィールドの実行時読取（VA 0xf49358 の初期値 f32 0.3、
  fileoff 0xb47558）であり定数返しにしていない。大域ポイント (0.0,1.0,0.0)
  （VA 0xf725a4、fileoff 0xb707a4）も値渡しの実行時読取。
- 評価順の裏付け: main_current 読取→scene_key 呼出の順（0x43a70c→0x43a714）、
  mode 呼出は最大3回（scene 内・中段・末尾）、lock 判定は短絡
  （flagF621 が偽なら lock_check を呼ばない）、末尾 handler 取得は
  名前の有無にかかわらず無条件（0x43abd0〜、null 検査なし）。

## テスト実測
- 本体: cargo test で統合テスト7件全合格（実ログ確認）。
  実行条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、
  専用 CARGO_TARGET_DIR、RUSTUP_TOOLCHAIN=1.99.1。終了後に target を削除済み。
- 弁別確認: scratch/mutant に旧形欠陥を5種再導入し、各対応テストが失敗した:
  handler 1回評価化→full_order_and_state、中心の f32 演算化→
  center_is_f64_computation、末尾 handler のガード化→
  tail_handler_unconditional_and_text_branches、高さ呼出の定数化→
  full_order_and_state、lock_check の無条件評価化→
  lock_short_circuit_and_release。
- 再照合は別 RA レーンの担当（判定者≠実装者）。
