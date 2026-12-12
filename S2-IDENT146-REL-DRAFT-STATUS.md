# S2-IDENT146-REL-DRAFT — STATUS: COMPLETE（下書きのみ。検証は後段のファイル単位フェーズ）

レーン: VM のみ（PC アクセスなし）。事前承認: プロジェクトワークツリーでの git／ビルド／テスト／ファイル配置はオーナー恒常承認済み（2026-11-26＋2026-12-06）。停止事象なし。

## 対象確定の内訳
- classified.json から分類＝RELEASABLE を機械抽出: **61行／146行**（期待どおり）。
- 内訳: **ICF 折り畳み 37行＋自由関数 24行**（presences>0 を ICF として機械集計し、再確認 STATUS の内訳と一致）。
- 行ごとの照合表: ~/workspace/openfallout3/step2-scratch-ident146-rel/drafted.tsv（61行、全行に ledger・行・VA・種別・配置モジュール・計算を記録）。
- 例外メモ: G041:117（VA 0x008d40b0）はブリーフ要約の「w /= 0x40」が誤り。原典本体とバイト列（`66 83 48 0c 40` = or word ptr [eax+0xc], 0x40）により **|= 0x40** で実装した。

## 下書き
- 配置先（BASE 実在クレートで検証済み、根拠はクローン内 PLACEMENT.md）:
  - fo3_gamebryo_core/src/ident146_rel_game_a.rs（184行、20行分: ICF アクセサ10＋グローバル自由関数10）
  - fo3_gamebryo_core/src/ident146_rel_game_b.rs（208行、23行分: 定数／恒等／変換／転送／アドレス返し／sqrt LUT 格納）
  - fo3_gamebryo_core/src/ident146_rel_gamebryo.rs（69行、8行分: Gamebryo コア帰属）
  - fo3_physics/src/ident146_rel_havok.rs（84行、10行分: Havok 帰属）
  - 全モジュール ≤400行。lib.rs に各モジュールを登録。
- ICF 行は本体を1実装のみ書き、配置先（クラス・スロット・presences）はクローン内 MAPPING.md に全行列挙（複製は作っていない）。
- グローバルはアドレスで位置同定済みの記述名 seam（引数参照／ポインタ）として定義。アドレスはコメントに証拠として記載。転送先（VA 0x006f8d60、0x007f3a50）と sqrt LUT 構築関数は seam（trait／FnOnce）化 — 理由: 呼び出し先本体は本61行の対象外の別行であるため。
- コミット: vm-drafts/ident146-rel（ブランチ ident146-rel、ローカル clone、push なし）`31155d6 Draft IDENT146 RELEASABLE 61 rows (ICF 37 + free 24)`

## テスト実測（ログ行根拠）
- ログ: ~/workspace/openfallout3/step2-scratch-ident146-rel/cargo.log / cargo2.log
- fo3_gamebryo_core: `running 9 tests` → `9 passed; 0 failed`（cargo2.log）
- fo3_physics: `running 2 tests` → `2 passed; 0 failed`（cargo.log）
- 合計 11 テスト全合格。初回は game_b のテスト内クロージャ型不一致（E0308）で失敗し、サンク署名を impl FnOnce 化して解消（本体計算は不変）。
- cargo check --offline --tests は両クレートとも通過。プライベート CARGO_TARGET_DIR は使用後削除済み。

## flock 待ち分離計測
- 1回目: 要求 2026-12-06T12:18:05Z → 取得 12:20:37Z（待ち 2分32秒）
- 2回目: 要求 2026-12-06T12:22:53Z → 取得 12:23:54Z（待ち 1分01秒）
- 時刻行は各ログファイルに記録済み。

## 命名 grep
- 自作 .rs 4ファイルを `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` で grep: **0件**（grep 終了コード1＝無検出）。

## 検証フェーズへの引き継ぎ
- 本レーンは下書きのみ。合格判定は未実施（ファイル単位の再照合＋テストで確定させること）。
- seam 化した3件（転送2件・sqrt LUT 構築1件）は接続フェーズで実呼び出し先へ結線が必要。
- グローバル seam は実グローバル定義（アドレス対応表）への結線が接続フェーズの作業。
- 再開点: なし（完了）。
