# S2-VV-167 STATUS (0043ede0 1行専任修正レーン)

- 開始 2026-12-08 12:53 JST。対象: 正典 f3blk_00420000_o2.cpp の 0043ede0 のみ。
- 正典セグメント: ファイル行 27516–30035（2,520行）。内訳: 型宣言部 1,885行（segment内行1–1885）＋関数本体 635行（segment内行1886–2520）。
- バイナリ md5 = cca1519163124089e768cfe336c416a5（自分で確認、課題値と一致）。
- VV-163 主張の独立裏付け:
  - objdump 0x43ede0–0x441000 でキャスト呼出（0xc0050a宛）が29回 = 正典の内訳（スロット付き28＋id 7 の1）と一致。
  - 末尾: 0x4416e8 で call 0x508dc0、その後仮想呼出 *%eax、0x44171d ret。下書きに 00508dc0 呼出が無いことを d16.rs 実読で確認。
  - 下書き d16.rs (394行) 実読: lookup_cast は引数1つ（id のみ）で、5引数キャストの第2引数0・スコープ 0xf46078・型トークン・第5引数0 が全フォーム分脱落していることを確認。
- 定数の機械照合 (.rdata, image base 0x400000, .rdata RVA 0x99b000 / file 0x999a00):
  - float: 0xdb9a14 fileoff 0x9b8414 bits 0x429a0000 = 77.0 (id 0x35)
  - 0xdb9a04 fileoff 0x9b8404 bits 0x40e00000 = 7.0 (0x36)
  - 0xdb99f8 fileoff 0x9b83f8 bits 0x41880000 = 17.0 (0x37)
  - 0xdb99e8 fileoff 0x9b83e8 bits 0x41400000 = 12.0 (0x38)
  - 0xdb99c8 fileoff 0x9b83c8 bits 0x41f00000 = 30.0 (0x3a); 0x39 は正典リテラル 1.0f
  - 文字列実読例: 0xdba018 'Default Water Explosion', 0xdba008 'Water Explosion', 0xdb9ff8 'GasTrap Dummy', 0xdb9d30 'FurnitureMarker01', 0xdb9a24 'FurnitureMarker40', 0xdb9970 'HelpPipBoyItems', 0xdb449c 'ScriptEffect', 0xdb44ac 'Script Effect', 0xdb3438 '' (空文字列＝テクスチャ), 0xdb75d8 'MultiBoundMarker', 0xdb97f0 'PlayCredits', 0xdb9f14 'Wasteland', 0xdb99c0 'Player', 0xdb9d4c 'Clutter\\Sack01.NIF'
- VV-163 が挙げていない追加差異候補（正典本体実読で発見、実装で解消する）:
  - 0xe: 正典は生成時のみ texture.GetPath() を評価し、null なら短絡、非null なら2回目の GetPath()+strlen で空判定してから SetPath。下書きは無条件設定。
  - ids/editorNames テーブル（40件）と laterNames テーブル（32件）は正典ではループ前に全要素格納してから読む（union で同一ストレージ共有）。下書きは editorNames をアドレス演算で代替、laterNames は定数表。
  - 0x43c230(0,true) の戻り値に対する 0x57e3b0 呼出（連鎖）を下書きは独立2呼出に分離。
  - 0x13 の追加呼出は正典順で list追加→container初期化(self,100)→0x551c00→0x454240(true)→SetChanged(false)。
- 進捗: 正典全読完了（宣言部＋本体635行）。要素トレースメモ作成中。

## 完了記録 (2026-12-08)
- 転写範囲: 0043ede0 の全範囲を転写 (hold なし)。正典セグメント行27516–30035
  (宣言部1,885行は型・フィールド配置の根拠として全読、本体635行を全転写)。
- 最終形: ~/workspace/openfallout3/vv-167/crate/ (src/lib.rs + tests/tests.rs)。
  要素トレースメモ: ~/workspace/openfallout3/vv-167/TRACE.md。
- 実装した修正 (VV-163 分類を独立裏付けの上で解消):
  1. 全29回のキャストを5引数シーム (素引き結果, 0, 0xf46078, 型トークン, 0) で
     再現。型トークン列は正典出現順どおり (機械抽出で照合)。
  2. 末尾に 00508dc0() 呼出→戻り値への v14 呼出を追加 (バイナリ 0x4416e8/0x4416f4)。
  3. VV-163 未指摘の追加差異も解消: 0x0e の GetPath 2回評価+短絡、ids/editorNames
     テーブルの全件格納後ループ (union 共用ストレージの再現)、laterNames の
     共用ストレージ上書き、0043c230(0,true)->0057e3b0 の連鎖、0x13 の呼出順
     (list追加→container初期化(self,100)→00551c00→00454240(true)→SetChanged)。
- テスト実測: cargo test (flock 直列化, CARGO_BUILD_JOBS=2, 専用 target, 実行後削除)
  で 6 passed / 0 failed をログ実読で確認。
- 弁別確認: 旧形スクラッチ (型トークンを 0 に畳む + 末尾 00508dc0 呼出を落とす)
  では同一テストが 2 件失敗 (cast 引数列テスト、末尾連鎖テスト) し、
  4 passed / 2 failed。採用形でのみ全緑になることを確認。
  スクラッチは ~/workspace/openfallout3/vv-167/scratch_old/ に残置。
- 定数照合: float 5件は .rdata ファイルオフセット+LE bits で照合済み (上記)。
  文字列はアドレス指定シームとし、代表アドレスの内容をバイナリで実読済み。
- 台帳フリップなし、PC 未接触、既存下書きツリー無編集。
