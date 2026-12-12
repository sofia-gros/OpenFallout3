# S2-VV-171-STATUS — 00438510 専任修正レーン

開始: 2026-12-08 13:07 JST / 完了: 同日
バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5
正典: f3blk_00420000_o2.cpp 行 32977–34029（1053行、全読済み）

## 進捗
- [x] VV-163 主張・VV-166 hold 記録の確認（主張として扱い、正典＋バイナリで裏付け）
- [x] 正典全読、要素トレースメモ作成: vv-171/TRACE.md
- [x] objdump 照合: 0x438510–0x438ad6（割当サイズ・guard 復元位置・SPr 代入・v55 slot を確認）
- [x] .rdata 定数機械照合: 20.0 / 600.0 / 1000.0 / 0.3 / -1.0、vtable 0x00db8d18
- [x] 新規クレート vv-171/crate 実装（manager_new、本体コンストラクタ全転写）
- [x] 弁別テスト 11件全合格（実ログ確認）
- [x] 旧形ミューテーション確認: 4種の旧形欠陥で対応する4テストが全て失敗
- [x] target / target-mutant 削除済み

## 転写範囲と根拠
- 転写: 正典行 33936–34029（本体コンストラクタ全行）。型宣言群 32982–33932 は
  サイズ・オフセットとして TRACE.md に記録（計算本体ではないため転写対象は本体のみ、
  宣言群の情報は割当サイズ等として本体に反映済み）。
- VV-163 の MISMATCH 本体は裏付けられた: 正典行（unk20 代入）は
  p4->unk20->FUN_00aa2d00() の本体呼出であり、バイナリ 0x4389c4–0x4389cd でも
  +0x20 読取→null 検査→call 0xaa2d00 を確認。下書き d14.rs は val20: Option<u32> の
  事前計算入力に畳んでいた。本実装は呼出を本体で評価する形に復元。
- 併せて下書きの欠落も復元: memset 0xc4 相当の全ゼロ化、guard の tag 復元、
  guard2 のスコープ終了位置（small 判定の前、バイナリ 0x4387d9 で確認）、
  コピー列の実順序と barrier 位置、SPr 代入の Dec/Inc＋v01 形
  （バイナリ 0x438a72–0x438aaa）、DerB0 の G ヒープ確保と基底初期化(0)。
- 定数: new 0056d7f0 引数 20.0/600.0/1000.0/0.3 は .rdata fileoff
  0x9b770c/0x9b7710/0x9b36d4/0x9b754c の LE デコードで機械照合。
  コピー元 -1.0 は fileoff 0x9b22b8。文字列定数は本行に存在しない。

## テスト実測
- 本体: cargo test 11件全合格（getter 1回呼出、cd30<=1 の skip、上下限クランプ、
  呼出順序・回数、(int)p1、v55 条件と引数1、フィールド初期値、大域コピーと定数）。
  実行は flock -w 1800、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、終了後削除。
- ミュータント（scratch/mutant）: getter 呼出除去→getter_called_once_in_body 失敗、
  cd30 条件 <1 化→small_alloc_skipped_at_cd30_le_1 失敗、
  v55 引数 0 化→v55_only_when_parent_nonnull_with_flag_1 失敗、
  二乗の単一コピー化→global_copies_and_constants 失敗。計4件失敗・7件合格（実ログ確認）。

## hold
なし（対象1行の全転写が完了）。台帳フリップはしていない。再照合は別 RA レーンの担当。
