# S2-NEXTWAVE-B019-FIN — STATUS（最終）

レーン: S2-NEXTWAVE-B019-FIN（VM 下書き専用、RA なし、PASS 自己認証なし）
完了: 2026-12-06。前任 S2-NEXTWAVE-B019-DRAFT の停止（プロジェクト自身の git 出力への実行リスク通知）を受け、オーナー事前承認（2026-11-26 恒常ルール／2026-12-04／2026-12-06 go-ahead）を明示して引き継ぎ、完走した。

## 結果サマリ

- 対象 80 行: **実装 55 行／部分 25 行／保留 0 行**。
- 作業クローン: `~/workspace/openfallout3/vm-drafts/b019`（branch nextwave-b019-draft）
- コミット: **f733d8c**（ローカルのみ、push なし）
- 新規モジュール 14 件（全て `crates/fo3_gamebryo_core/src/b019_*.rs`、各400行以下、lib.rs 登録済み）
- テスト: `cargo test -p fo3_gamebryo_core b019`（flock＋CARGO_BUILD_JOBS=2＋scratch内プライベート target）→ **57 passed / 0 failed**。触ったファイルの警告 0（他クレート・既存モジュールの警告は対象外）。テスト後 target dir は削除済み。
- シェーダ定数表（G068:399）は f3_decomp 原典から 136+25 件の (id, 名前) を全件転記（重複ID・Parallax順序入れ替え含む）。

## 行別表

凡例: 実装＝中核計算をトレースどおり実装／部分＝中核計算＋名前つきシーム（外部オブジェクト・確保・基底呼び出し等を抽象化）

| ledger:line | ファイル | 判定 | 備考 |
|---|---|---|---|
| G042:96 | small_11060602_05 | 部分 | テーブル要素数0x3b/0x25・確保・書込可否は実装、vtable/アロケータは抽象化 |
| G042:97 | small_11060602_05 | 部分 | 単例スロットを引数化、生成・二重格納・欠落通知の順序は実装 |
| G042:101 | small_11060602_05 | 実装 | 二段比較の短絡順序（第2段はオフセット適用側シーム） |
| G042:120 | small_11060602_05 | 実装 | on/off 委譲の分岐順序 |
| G042:122 | small_11060602_05 | 実装 | フラグビット0x40付け替え |
| G060:79 | bsblendtreadtransfinterpolator | 実装 | 基底初期値（0xff/-128/無効時刻） |
| G060:187 | bsblendtreadtransfinterpolator | 部分 | 複製順序（再構築→複写シーム→0x30上書き） |
| G060:188 | bsblendtreadtransfinterpolator | 実装 | トレッド更新、lerp巻戻し、無効値書込み |
| G060:189 | bsblendtreadtransfinterpolator | 実装 | 位相累積と巻戻し、結果への無効値書込み |
| G060:190 | bsblendtreadtransfinterpolator | 実装 | 単一/正規化+累積の振分、最終時刻記録 |
| G060:179 | bsfrustumfovcontroller | 部分 | 旧版(<0x0A010068)でのみリンク+Collapse、基底リンクはシーム |
| G060:182 | bsfrustumfovcontroller | 実装 | atan(v)*2 |
| G060:183 | bsfrustumfovcontroller | 実装 | RTTI祖先連鎖探索 |
| G060:184 | bsfrustumfovcontroller | 部分 | 視錐台書換え（±値、上下×0.75）は実装、カメラ適用は引数化 |
| G060:186 | bsfrustumfovcontroller | 実装 | 生成（確保成功時のみ、サイズ0x38） |
| G060:281 | nibsplinecomppoint3interpolator | 実装 | 基底+2組ペアの等価判定 |
| G060:282 | nibsplinecomppoint3interpolator | 実装 | 時刻キャッシュ、正規化時刻、評価順序（中身が違う行） |
| G060:283 | nibsplinecomppoint3interpolator | 部分 | 複製順序（生成→複写シーム→開始/終了値上書き） |
| G060:284 | nibsplinecomppoint3interpolator | 実装 | 生成初期スカラー（無効値ペア） |
| G060:286 | nibsplinecomppoint3interpolator | 実装 | 基底読込→f32×2配列読込（中身が違う行） |
| G060:293 | nibsplinecompcolorinterpolator | 実装 | 基底+2組ペアの等価判定 |
| G060:294 | nibsplinecompcolorinterpolator | 実装 | 色評価キャッシュ、引数順（バイアス→乗数） |
| G060:295 | nibsplinecompcolorinterpolator | 部分 | 複製順序（生成→複写シーム→開始/終了値上書き） |
| G060:296 | nibsplinecompcolorinterpolator | 実装 | 生成初期スカラー（無効値ペア） |
| G060:303 | nibsplinecompcolorinterpolator | 実装 | 基底複写→5整数コピー |
| G060:311 | nibsplinedata | 実装 | 基底一致+両カウント一致の等価判定 |
| G060:313 | nibsplinedata | 実装 | 非圧縮の重み付き和（初項代入・以降加算）（中身が違う行） |
| G060:314 | nibsplinedata | 実装 | 圧縮の展開+重み付き和（中身が違う行） |
| G060:316 | nibsplinedata | 実装 | 読込順序と0件スキップ、既存バッファ書込み（中身が違う行） |
| G060:317 | nibsplinedata | 実装 | ビューア文字列（見出し+2項目） |
| G060:367 | niblendquaternioninterpolator | 実装 | 生成（単位クォータニオン） |
| G060:369 | niblendquaternioninterpolator | 部分 | 複製順序（再構築→複写シーム→クォータニオンコピー） |
| G060:371 | niblendquaternioninterpolator | 実装 | 単一経路、無効時刻/失敗時の単位化 |
| G060:372 | niblendquaternioninterpolator | 実装 | 複数項目ブレンド（符号揃え・重み倍・正規化） |
| G060:373 | niblendquaternioninterpolator | 実装 | 振分と最終時刻記録 |
| G060:411 | nibsplineinterpolator | 実装 | 時間範囲の番兵ペア判定 |
| G060:412 | nibsplineinterpolator | 実装 | 制御点バイト数（圧縮×2/非圧縮×4） |
| G060:413 | nibsplineinterpolator | 実装 | 基底制御点数のゲート条件 |
| G060:415 | nibsplineinterpolator | 実装 | 等価判定の分岐順序 |
| G060:421 | nibsplineinterpolator | 実装 | ビューア文字列（子2件の順次追加） |
| G063:173 | niobbox | 実装 | ワールド中心/軸/拡がりの更新式 |
| G063:174 | niobbox | 部分 | 面軸6+交軸9は全実装、速度×変位の最終6軸はトレース展開の一般化 |
| G063:175 | niobbox | 実装 | 15軸スイープ+接触時刻+接触点（面6/辺9ケースを一般形で全実装） |
| G063:176 | niobbox | 実装 | 軸射影（閾値分岐+長さ2乗割り） |
| G063:177 | niobbox | 実装 | レイスラブ判定 |
| G067:127 | nibacktofrontaccumulator | 実装 | 中央値ピボット（分岐ツリー） |
| G067:128 | nibacktofrontaccumulator | 実装 | クイックソート（並行配列同時交換、再帰分岐） |
| G067:129 | nibacktofrontaccumulator | 部分 | 解放順序をイベントモデルで実装（実リスト構造は抽象化） |
| G067:130 | nibacktofrontaccumulator | 部分 | 準備+内積ソート値+ソート呼出（リスト走査は配列化） |
| G067:132 | nibacktofrontaccumulator | 部分 | 複製順序をイベントで表現 |
| G067:192 | nibspnode | 実装 | 基底更新→平面更新の順序 |
| G067:197 | nibspnode | 実装 | ワールド法線/定数の計算 |
| G067:198 | nibspnode | 部分 | 平面変換と子伝播順序は実装、行列合成はシーム |
| G067:199 | nibspnode | 実装 | 分類結果による子処理順序（2→逆順） |
| G067:202 | nibspnode | 部分 | 生成・初期化イベント列（確保サイズ0xcc含む） |
| G067:249 | bstexturepalette | 実装 | ハッシュ検索/先頭挿入/総数加算 |
| G067:250 | bstexturepalette | 実装 | 旧参照解放→スロット6..0逆順検索 |
| G067:251 | bstexturepalette | 部分 | 登録順序は実装、優先度算出と登録先はシーム |
| G067:252 | bstexturepalette | 部分 | 参照数2のパージ（走査はVec化、上限・末尾減算あり） |
| G067:253 | bstexturepalette | 実装 | キー除去→ノード除去の順序 |
| G067:275 | bsresizabletrishape | 実装 | 生成（追加フィールド0） |
| G067:276 | bsresizabletrishape | 実装 | 境界同期（w先読み→xyzw書込み）+可視処理 |
| G067:277 | bsresizabletrishape | 実装 | 境界同期→基底描画の順序 |
| G067:278 | bsresizabletrishape | 部分 | 複製順序（生成→基底複写シーム→0xC4コピー） |
| G067:282 | bsresizabletrishape | 実装 | ワールド境界の遅延確保+更新 |
| G068:34 | nilight | 実装 | 基底複写→3フィールドコピー |
| G068:35 | nilight | 実装 | 二段初期化（0埋め→1.0埋め） |
| G068:39 | nilight | 実装 | 保存順序（基底→減光→周囲/拡散/鏡面） |
| G068:40 | nilight | 実装 | 等価判定（減光+3色の不一致なし） |
| G068:41 | nilight | 実装 | ビューア文字列（見出し+減光+3色） |
| G068:49 | niintegersextradata_o2_variant | 実装 | 値列コピー/空化の分岐 |
| G068:50 | niintegersextradata_o2_variant | 実装 | 等価判定（有無・要素数・全要素） |
| G068:52 | niintegersextradata_o2_variant | 実装 | 生成（確保成功時のみ、サイズ0x14） |
| G068:53 | niintegersextradata_o2_variant | 実装 | ビューア文字列（要素数+各要素） |
| G068:54 | niintegersextradata_o2_variant | 部分 | 複製順序をイベントで表現 |
| G068:395 | nishaderconstantmap | 実装 | 名前解析（_数字接尾辞の切出し、サイズ検査） |
| G068:396 | nishaderconstantmap | 実装 | シェーダ表の名前検索（大小無視） |
| G068:397 | nishaderconstantmap | 実装 | 定数表の名前検索（大小無視） |
| G068:398 | nishaderconstantmap | 実装 | 種別別ライト選択（種別1の特殊XOR規則含む） |
| G068:399 | nishaderconstantmap | 実装 | 定数表136+25件を原典順で全件登録 |

## テスト結果

- 57 passed / 0 failed（b019_* モジュールのユニットテスト、トレース由来リテラル使用）
- 初回実行で3件失敗（位相の浮動小数誤差、接触点の期待値誤り、重なり時の種別0ガード不足）を修正し全通過。種別0ガードは原典の switch にケースがない＝接触点を書き換えない挙動に合わせたもの。
