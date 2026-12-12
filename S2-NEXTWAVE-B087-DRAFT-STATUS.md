# S2-NEXTWAVE-B087-DRAFT STATUS — 完了 (下書きのみ、PASS自己認証なし)
- 期間: 2026-12-06 15:48–16:2x JST / VMのみ作業 (PC禁止遵守、PC接続なし)
- バンドル B087: typefamily.tsv bundle=B087 = 71行 (全て ledger-S052 / HAND / 関数がない未実装 / src/generated/global_object_initializers_o2.cpp)
- GEN-CLEAR/held: 0行 → 除外なし
- 抽出: ~/workspace/openfallout3/step2-scratch-nextwave-b087/ (rows.json 71行・typefamily集合から直接抽出 / traces.txt / extract_rows.py)
- クローン: ~/workspace/openfallout3/vm-drafts/b087、branch nextwave-b087-draft、base da77641
- コミット: ab95cda (ローカルのみ、push なし)

## 行別結果 (71行)
| 区分 | 行数 | 台帳行 (ledger-S052) | 処置 |
|---|---|---|---|
| 実装 (RTTI参照表) | 39 | 498–500, 506, 885–910, 915–923 | fo3_gamebryo_core::b087_rtti_initializers — 台帳キーVAはシンボル名内トークンで実初期化子は束縛VA側にあり (S2-ARB-RTTI-GAP確定)、実オブジェクト39件は BASE の rtti_objects.rs にGEN下書き済みを確認。二重生成せず39件への参照表として着地し、名前/基底をテストで検証 |
| 実装 (INI設定・完全) | 2 | 435, 439 | fo3_ui::b087_setting_initializers — トレース内に名前リテラルあり: uNearWaterPoints:Water (int, 既定8) / bShowLoadingAreaMessage:General (bool, 既定0)。コレクション生成 (0x114バイト・所定フィールド0初期化→登録) のトレースもモデル化 |
| 部分 (interface設定) | 29 | 432–434, 436–438, 440–462 (435/439除く) | 同上モジュール — 型 (int13/bool16) と既定値リテラル (int: 400,8,0,1,4,4,4,5,5,5,8,30,1500 / bool: 1,1,0,1,1,0,1×10) は着地。名前は台帳トレース・原典宣言とも記号名 (extern のみ) でリテラルが存在しないため、名前つきシーム (None + 台帳行番号で識別) として明示。推測補完はしていない |
| 実装 (ShadowSceneLight) | 1 | 925 | fo3_render::b087_shadow_scene_light_global — 無引数コンストラクタの代入列をトレース順に全量再現 (フラグ1の true→volatile false 上書き、単位行列化、錐台データ float[24] の0埋め含む)。スポットライトパラメータ既定値は実行時設定由来のため引数シーム |
| 保留 | 0 | — | — |
| 未定義動作による対象外 | 0 | — | — |

## テスト (実際に実行して確認)
- cargo check --tests (3クレート) を先に通過 (終了コード0)
- cargo test -p fo3_gamebryo_core -p fo3_ui -p fo3_render b087 (flock -w 1800 / CARGO_BUILD_JOBS=2 / scratch内プライベート CARGO_TARGET_DIR / toolchain 1.99.1): **12 passed / 0 failed** (gamebryo_core 3 + render 4 + ui 5)
- 触ったファイル (b087_* と各 lib.rs) の警告 0 (再 check で b087 を含む警告行なしを確認。他ファイルの既存警告は対象外)
- テスト後 target dir は削除済み
