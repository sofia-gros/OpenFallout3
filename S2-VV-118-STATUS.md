# S2-VV-118 STATUS — 00640d70 (select_words) シャッフル＋リスト順序の正典修正

- 開始: 2026-12-08 05:29 JST (brief)。対象行 00640d70、修正仕様は RA-125 (独立再照合) の verdicts.tsv。
- 編集先: vm-drafts/BASE (f43adef 系統、先行レーン VV-116 と同じく BASE へ直接編集＋コミット、push なし)。PC 側ツリー・凍結ペイロードには触らない。
- オーナー恒常事前承認 2026-11-26 適用。FULLTEST 実行しない (オーナー停止指示)。

## 1. 正典本文の自己確認 (仕様を鵜呑みにせず実体を実読)

- 呼出側本体 (f3blk_00640000_o2.cpp 行26625-26736): 文単位・括弧対応を確認。辞書候補の追加、候補シャッフル3回、試行ごと選択クリア＋候補シャッフル1回、選択への追加、終了後選択シャッフル4回、パスワード抽選、likeness 行列、dimension/capacity の順序と回数は現行実装と一致 (RA-125 の一致要素どおり、本レーンでは変更しない)。
- リスト追加 (同ファイル行26440-26457): 追加手続きは、ヘッドが語を持つ場合に旧ヘッド語を新ノードへ押し下げてから新語をヘッドへ入れる = ヘッド挿入。よって走査順は挿入の逆順 (候補=ファイル逆順、選択済み=受入逆順)。RA-125 仕様と一致。
- 並べ替え手続き (f3blk_00660000_o2.cpp の List 再構築): 走査順に要素を配列へ集め→ソート→先頭ノード再利用＋後続ノード新規で再構築。結果の走査順 = ソート後配列順。
- ソート本体 (同ファイル行34785-34806): シェルソート。last=count-1、gap=1、limit=last/9、gap<=limit の間 gap=3*gap+1 (この拡大ループを抜けた gap が最初の挿入パスの gap)、以後 gap/=3 ずつ。挿入は `j>=gap && compare(value, items[j-gap]) < 0` の間シフト (短絡: j<gap では比較子を呼ばない)。
- 比較子 (f3blk_00620000_o2.cpp 行8162-8167): 引数を無視し、上限 2 で RNG を1回引き、2*draw-1 を返す。<0 になるのは draw==0 のときだけ。
- 仕様と正典の食い違い: なし。RA-125 の fix_spec (1)(2) は正典本文と一致することを確認した。

## 2. 現行実装との差 (修正対象)
- shuffle_list: Fisher-Yates (i ごとに below(i+1)、固定 len-1 回抽選) → 正典シェルソート＋ランダム比較子へ書換え。
- select_words: available は Vec push のファイル順、selected も push の受入順 → 正典のヘッド挿入順 (available=候補逆順、selected=受入逆順で保持し、その走査順で内側走査・最終シャッフル・行列・パスワード抽選を行う) へ書換え。
- 他要素 (辞書読込・受入判定・時間窓・qty/ahead・パスワード・行列・dimension/capacity) は変更しない。

## 3. golden 値 (独立シミュレーション、実装出力から逆算していない)
- vv-118/golden_sim.py: 正典アルゴリズムだけから書いた Python シミュレーション (ログ vv-118/golden_sim_out.txt)。
  - シャッフル単体 (流 v_k=(37k+11)%100): 8要素 正典形 [A,C,D,E,F,G,H,B] / 13回抽選、旧 Fisher-Yates 形 [E,F,A,H,C,B,G,D] / 7回。12要素 (gap列 4→1) 正典形 [F,A,H,E,J,K,L,I,B,G,D,C] / 31回、旧形 [I,B,C,G,A,H,J,D,K,F,E,L] / 11回。要素0/1 は抽選0回。
  - select 全体 (流 v_k=(53k+7)%251、tick +1/回): 正典形 words=[AAAA,ABAA,BAAA]・password_index=0 / 47回抽選、旧形 (正順+Fisher-Yates) words=[BAAA,AAAB,AAAA]・password_index=1 / 35回。置換・順序・抽選回数の全てで判別可能。

## 4. 実装修正 (BASE crates/fo3_ui/src/hacking.rs のみ、114 insertions / 8 deletions)
- shuffle_list: Fisher-Yates を廃し、正典シェルソートへ。gap=1、limit=(count-1)/9 (符号付き切り捨て除算)、gap<=limit の間 gap=3*gap+1、その後 gap/=3 ずつの挿入パス。比較は j>=gap のときだけ below(2) を1回引き、draw==0 のときだけシフト継続 (原典のシフト代入と最終配置が同一になる swap 連鎖で実装、比較回数・順序は不変)。count 0/1 は抽選0回。
- select_words: available を候補の逆順で構築 (ヘッド挿入の走査順)、selected は insert(0) で受入逆順を保持。不変条件 (Vec は常にリスト走査順) を doc コメントに明記。内側受入走査・最終シャッフル入力・行列・パスワード抽選は全てこの走査順で決まる。
- 他要素 (辞書読込・受入判定・時間窓・qty/ahead・パスワード抽選規則・行列・dimension/capacity) は一切変更していない。命名監査: 変更ファイルに逆コンパイル由来識別子 (FUN_/DAT_/Cls_ 等) 0件 (grep 実測)。
- 判別テスト2件追加: shuffle_list_matches_canon_shell_sort (8/12要素 golden + 0/1要素で RNG 流を消費しないこと)、select_words_canon_order_and_shuffle (全体 golden)。
- BASE コミット: **65a299e** (1 file, push なし)。PC 側ツリー・凍結ペイロードには触っていない (着地は再照合 PASS 後に MG レーン)。

## 5. テスト (実ログ裏付け、vv-118/test_run*.log を実読)
- 実行条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=vv-118/target (終了後削除済み)、cargo test --offline -p fo3_ui --no-fail-fast。cargo プロセスの実走行と結果行をログで確認済み。
- 結果: lib 466件中 465 passed / 1 failed、その他スイート golden_formulas 1 passed、golden_real_data 2 passed、doctest 0件。新規2テストと既存 select_words_canon_rules はいずれも ok。
- 唯一の失敗 hk_string_ptr::tests::assign_returns_the_holder_itself は本変更と無関係の既存問題: **未変更ツリー (git stash) でも本環境では同テストが失敗することを実測で確認** (vv-118/test_hk_baseline.log、アドレス下位ビットのパリティ依存アサーション、VV-116 も同じ既存脆弱テストとして記録済み)。対象外として記録のみ。
- FULLTEST は実行していない (オーナー停止指示)。

## STATE: DONE
- 00640d70 の RA-125 不一致2要素 (シャッフル計算・リスト挿入順序) を正典形へ修正し判別テストで固定した。行全体の再判定は再照合レーンの仕事であり、本レーンは判定しない。
