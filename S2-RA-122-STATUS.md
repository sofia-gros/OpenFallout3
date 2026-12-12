# S2-RA-122 STATUS — VV-111 修正 (f3blk_00640000_o2.cpp 不一致10行) の独立再照合

- 実施: 2026-12-08 (JST)。判定者 RA-122 (実装者 VV-111 とは独立)。VV-111 の記録・テスト結果は根拠に使わず、正典本文 (f3_decomp/src/f3staging/f3blk_00640000_o2.cpp、読み取り専用) と vv-110/canon/*.txt、FUN_0047ca30 / FUN_00645870 の正典本文から各行の要素トレースを自分で作って突き合わせた。
- 出力: ~/workspace/openfallout3/ra-122/verdicts.tsv (行ごとの判定・根拠・修正仕様)。
- 結果: **PASS 2 / 条件付きPASS 3 / MISMATCH 5**。
  - PASS: 006404e0、006407d0
  - 条件付きPASS: 00640d70 (シャッフル内部 seam)、00648500 (emotion アイコン文字列 seam)、0065be50 (必要スキル表 seam)
  - MISMATCH: 00642440、0064bfd0、0065aef0、0065b860、0065c280

## 重点確認の結果

- **golden word_count 行の独立計算**: science=120,A=50→0 と 120,A=75→20、150,A=0→20 は f32/f64 両精度で独立計算どおり一致 (再生成行 120,75 は両精度で 20 になり精度の判別にならない)。一方 science=90,A=0 は正典の float 宣言 + FUN_0047ca30(float,float) の f32 トレースで **7**、実装の f64 では 6。science=120,A=0 も f32 で 2、f64 で 3。正典本文の型宣言が float である以上、f64 採用は現状では正典に反する要素があり、根拠とされた golden はプロジェクト自身のモデル (golden_gen.py) 生成で独立証拠にならない。f64 を採るならバイナリ側証拠 (x87 過剰精度/インライン化の逆アセンブル確認) が必要 — 00642440 はこの精度要素に加え、特殊分岐の form ガード欠落・0x1006/unk1c4 欠落、ルートタイル 0x1004 ラベル欠落で MISMATCH。divisor==0 ratio (0.5) と入力間隔基準値 (1000.0) の seam 自体は未証明明記があり捏造ではない (A=100 の golden 行 13 は seam 依存値で正典証拠にならない)。
- **seam 供給の妥当性**: 0065c280 のドレイン除数 (None の間はドレインしない、未証明明記) は妥当な保留扱い。00648500 のアイコン、0065be50 の必要スキル表、0065aef0 の double 定数群も未証明明記あり。ただし 0064bfd0 の NearFade 委ね引数は seam 化されず alpha_base / f32::MAX という正典に無い値が渡されており、これは未証明 seam ではなく要素不一致として扱った。0065be50 のゲート書式既定文は推定文が未証明と明記されず入っている (条件付きPASS 内の注記)。
- **00642440 の生成シーケンス**: 13 個の初期化オブジェクトの刻み {0,2,4,6,7,9,10,11,12,13,14,15,17} とフラグ {0,1,0,1,1,0,0,0,0,0,0,0,1} は正典と要素一致。全体の文順も一致。不一致は上記 (特殊分岐・0x1004 ラベル・精度) のみ。
- **00648500 の emotion switch**: 正典本文を文単位で確認し case 1,2,0,3 全て break あり・fallthrough なし。実装の match と一致。

## その他の MISMATCH 要点

- 0064bfd0: NearFade 引数 (正典は全分岐 DAT_01076378)、目標 alpha の unk024==1 ゲート欠落、NormalizeHeading の double 除算の f32 代用、発見の二乗距離の加算順、from_refr の半径/bit11 未接続。
- 0065aef0: パッド分岐で normalized/powered の (float) 丸め位置が欠落 (定数 seam とは別の構造要素)。非パッド分岐・クランプ・巻き音・区間走査は一致。
- 0065b860: RandomFloat が u32→f32→f64 変換になっており、正典の u32→double 直接変換と 2^24 以上で結果が変わる。それ以外 (補間・centre・区間タイル 6 個) は一致。
- 0065c280: m_99 ゲートと qpqRa ゲートの欠落、状態 2 でピック移動を呼ばない・減衰の分岐位置、停止角の旧式フォールバック (stop_angle_deg) 残存、解錠時の状態遷移 (参照ありでも状態 6 へ行く)、状態 7 の欠落、閾値 30/60 の直書き (正典は double 定数)。

## 命名監査

- 今回触られた 4 ファイル (hacking.rs / lockpick.rs / hud/state.rs / hud/markers.rs) を自分で grep し、逆コンパイル由来識別子 (FUN_/DAT_/Cls_) は **0 件** (VV-111 の主張を独立に確認)。lib.rs / gamepad.rs / conv.rs の残存は既知の範囲外事項として未変更のまま (conv.rs には FUN_ 参照コメントが残ることを目視確認)。

## テスト (判定根拠には不使用、実測のみ記録)

- 自分で実行: fo3_ui (BASE、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR=~/workspace/openfallout3/ra-122/target、cargo test --offline -p fo3_ui) → 単体 459 passed / 0 failed、golden_formulas 1 passed、golden_real_data 2 passed、doctest 0。実行ログを実読し、専用 target は終了後に削除済み。件数は VV-111 の報告と一致したが、これはモデルの自己整合の確認にすぎず判定には使っていない。
- p12hud-src (fo3_viewer) のテストは自分では未実行 (未実測)。BASE 側 fo3_viewer のオフライン制約は自分では再確認していない (未実測と記録)。
- FULLTEST は実行していない (オーナー停止指示)。
