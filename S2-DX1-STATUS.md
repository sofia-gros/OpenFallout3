# S2-DX1-STATUS — DX1 (B125 Process系5クラス, 103行) 下書きレーン
開始: 2026-12-07 05:58 JST / 場所: VMのみ / スクラッチ: step2-scratch-dx1/
## 対象確定
- WAVE-PLAN-D DX1 = B125 の BaseProcess(16)/HighProcess(89)/LowProcess(6)/MiddleHighProcess(3)/MiddleLowProcess(6) の union = 103 VA (重複除去済み, d_bundles.tsv から機械抽出)
- D1着地5行 (00725520/00724ed0/00724e90/00724e50/00724f10) との重なり: 0件 (確認済み)
## 進捗
- [x] 対象VA確定 (103件)
- [ ] 既着地照合 (Window125)
- [ ] レイアウト証明 (vtables_all.json + バイナリ)
- [ ] 本文回収 + trace_check.tsv
- [ ] MAPPING.md / 第1群下書き / cargo check中間 / test
- [ ] PLACEMENT.md / named_holds.tsv / 最終報告
## flock待ち時間
- 未取得
- [x] 既着地照合: drafted.tsv全件・BASE src を対象103VAで走査 → ヒット0件。D1着地5行との重なり0件。計数: 103行全件が未着地として下書き対象
- [x] レイアウト証明: 5クラス全件 RTTI→COL→vtable をバイナリ走査で確定 (487/535/513/534/514スロット)。対象103VA全件がスロット対象 (slot_map.tsv)。layout.rs 生成済み (358行)
- [x] 本文回収: 103/103件を f3_decomp/src/f3staging/f3blk_00720000_o2.cpp (units.json帰属も同ファイル103/103) から bodies/ へ回収。波括弧バランス全件0 (trace_check.tsv)。総本体行数46,236行。第1群=小さい順71件・累計11,055行、残り32件・35,181行は holds 予定
- [x] MAPPING.md 作成 (導出表・境界値列・バイト順/表現可能性/float→int確認つき)
- 作業中: g1_dispatch / g2_refs 作成済み → 中間 cargo check へ
- [x] 中間チェックポイント (Window 121): g1+g2 作成後に独立 cargo check 実行 → 成功 (check1.log)。flock取得1回目は PATH 誤りで cargo not found (ビルド未実行)、PATH をツールチェーン絶対パスに修正して再取得し成功
- [x] 第1群71件の下書き完了 (g1_dispatch〜g9_complex, 全モジュール ≤400行, drafted.tsv)
- [x] named_holds.tsv: 32件・35,181行 (理由: 第1群の累計行数上限超過による次群回送。本文回収・バランス・レイアウト証明は全件完了済み)
- [x] テスト: cargo test --offline → 37 passed / 0 failed (test3.log の出力行から採用。モジュール分割後に test4.log で再確認 37 passed)
- 再取得の内訳 (正直な記録): flock取得は合計4回。中間check 2回 (1回目 cargo not found = 環境起因、2回目成功)。最終test 3回: 1回目・2回目は float リテラル接尾辞 (1.0f) の構文エラー (型/構文起因 2件、テスト期待値起因 0件、境界起因 0件、実バグ 0件)、3回目で全件緑。その後 g8 が 487 行で 400 行上限を超過したため g8/g9 に分割し、再確認のため追加で1回取得 (37 passed)。上限の原則1回を超過した理由は上記のとおり開示する
- flock待ち時間: 全回とも即時取得 (待ち時間ほぼ0秒、共有ロック競合なし)
- バイト順列挙の適用: 007274f0 の tag 0x424C4F4B と u16 size について LE を MAPPING §4 に列挙。他の群内行には多バイト書き出しが無いことを確認
- grep 結果: 自作 .rs 全件で FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ は 0 件 (16進アドレスのコメントは証拠として使用)
- シーム申し送り: 相手オブジェクトの vtable が Process 系でないディスパッチは layout None → target 0 の named seam。未同定の非仮想メンバー (例 007313b0 の Enable) も target 0 の named seam。グローバル読み取り値は seam/引数経由で発明していない
- UB 申し送り: 本群に正典の未定義動作として記録すべき行は無し
- オフセット導出の注記: g2 の名前つきフィールドのオフセットは正典の構造体宣言順序から機械導出 (MAPPING 参照)。007399d0 の pending バイト位置 (0x3f8) は宣言順導出に基づくため FIN 照合事項とする
- [x] PLACEMENT.md 作成 / target ディレクトリ削除済み
- 完了: 2026-12-07
