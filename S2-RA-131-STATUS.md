# S2-RA-131 STATUS — VV-122 が修正した 8 行 (f3blk_00480000_o2.cpp) の独立再照合

- 実施: 2026-12-08 (JST)
- 役割: 独立再照合レーン (判定のみ、実装はしない)。RA-128 の指摘・VV-122 の修正メモは全て主張として扱い、正典テキスト (vv-117/canon/*.txt、f3_decomp 本体と照合) から要素トレースで独立に検証した。
- 成果物: ~/workspace/openfallout3/ra-131/verdicts.tsv (8 行全行の判定と根拠)、~/workspace/openfallout3/ra-131/test.log (自ら実行したスコープテストの実ログ)。台帳フリップはしていない。

## 判定結果: PASS 8 / MISMATCH 0

| VA | 判定 | 要点 |
|---|---|---|
| 0048bb10 | PASS | 5/2 フレーム和・argmax 積が f64 (拡張精度モデル) で評価され f32 格納は最後の 1 回だけに。best は f32 格納変数のまま、積は拡張精度で比較。加算順も正典どおり |
| 0048c130 | PASS | 解析 bound は全経路で hdr.size (バッファを size_field に切り詰め/0 埋め)。0 埋め部分は正典では未初期化領域の読みでありモデリング上の扱いとして記録 |
| 00492e70 | PASS | register_field がオフセット 0x14 の要素の値 1.0 (スケールではない) |
| 0049ffc0 | PASS | RDAT ペアスワップは第 1 ワードのみ。第 2 ワードはそのまま適用。0049eb40 の両ワード版は無変更 |
| 0049b240 | PASS | 法線/色の確保失敗時はそれぞれ無しのまま続行してメッシュを返す。色失敗時はアルファ丸め書き戻しなし。ctor_args は実際の有無を反映 |
| 0049c490 | PASS | 要素なし・次ありノードでも処理を 0 で呼ぶ。末尾番兵 (次なし・要素なし) だけ片付け |
| 0049dec0 | PASS | None の子を飛ばさず再帰へ渡し panic (正典クラッシュ再現、バグ種別3)。残りの兄弟は処理されない |
| 0049df50 | PASS | 同上。null ノードでは ID 取得も行われない点まで正典と一致 |

## 検証方法と限界

- 正典テキスト 8 件を全て読み、条件・順序・定数・呼出しを文単位で実装と突き合わせた。0049ffc0 のヘルパー FUN_0044f130 は正典ブロック内では宣言のみ (定義なし) であることを grep で確認した。
- 差分 (vv-122/diff-vs-vv119.patch、463 行) を全量読み、変更が対象 5 ファイル (lip.rs, splatter.rs, region_load.rs, misc5.rs, scene.rs) の対象 8 行の範囲内に収まり、他の行へ影響していないことを確認した。
- バイナリ裏付け (当初「VM 内に無い」と誤認したが、find の完了通知で VM 内コピーの存在が判明したため、その場で自分で逆アセンブルして確認した。PC には触れていない): 対象は ~/workspace/openfallout3/work/p3/Fallout3.exe (md5 cca1519163124089e768cfe336c416a5、step2-scratch-ra-n1 の参照コピーと同一)。
  - 0048bb10: argmax は fld+fmul (x87 拡張精度) で f32 格納済み best と fcomp 比較し、更新時のみ fstp で f32 へ格納。5 フレーム和は fld/fadd×4 (順序 idx-1, idx, idx+1, idx-2, idx+2) の途中に fstp が一切なく、fdiv QWORD [0xdb8670] の後に合流先の fstp 1 回だけ。2 フレーム和も fmul QWORD [0xdb7de8] まで拡張精度。定数は LE デコードで機械確認: double @0xdb8670 = 5.0、@0xdb7de8 = 0.5、重み表 @0xf4ca28 の 16 個の f32 は実装の定数と一致。分岐条件 (idx>1、idx < count-2) も逆アセンブルと一致。
  - 0049ffc0: FUN_0044f130 は 7 バイト (mov eax,[ecx]; bswap eax; mov [ecx],eax; ret) で第 1 ワードのみ bswap することを実物で確認。
  - 判定規則「バイナリが勝つ」に従い、精度位置については正典テキストの字面 (float 演算) よりバイナリを優先した。

## 実測テスト結果 (VV-122 の報告を鵜呑みにせず自ら実行)

- 実行: flock -w 1800 ~/workspace/.cargo-build.lock、PATH に rustup ツールチェーン (1.99.1) の bin を追加、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/ra-131/target、`cargo test --offline`。ログ (ra-131/test.log) を実際に読んで確認した。テスト後に target は削除済み。
- 結果: **72 passed / 0 failed** (ユニットテスト 72 件、doc テスト 0 件)。対象 8 行の新規/拡張テスト 8 件 (lip 2、splatter 1、region_load 1、misc5 2、scene 2、うち scene の 2 件は should_panic) が全て ok であることをログで個別に確認した。件数は VV-122 の報告 (72 件) と一致した。
- テストが緑であることは一致の証拠ではない。判定の根拠は verdicts.tsv に行ごとに記した正典テキストとの要素トレースである。

## 備考

- PC には触れていない。鍵素材には触れていない。/tmp は使っていない。
