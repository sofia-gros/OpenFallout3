# S2-RA-126 STATUS — 00640d70 (select_words) VV-118 修正の独立再照合

- 開始/完了: 2026-12-08 05:33–05:40 JST。判定者≠実装者。VV-118 の修正内容・golden・テスト結果・記録は全て主張として扱い根拠にしていない。
- 対象: BASE コミット 65a299e の crates/fo3_ui/src/hacking.rs (00640d70 select_words)。修正仕様の出典は ra-125/verdicts.tsv。

## 判定: PASS (00640d70)

- 出力: ~/workspace/openfallout3/ra-126/verdicts.tsv (根拠の全文はそちら)。

## 自分で実施した検証

1. 正典本文の実読と要素トレース: FUN_00640d70 全文、FUN_0049fac0 (ヘッド挿入)、FUN_00640a70/FUN_00640ac0、FUN_0067cf50 (要素収集→ソート→再構築)、FUN_00661a20 (シェルソート: gap 3g+1、limit=(count-1)/9、短絡比較)、FUN_0063fd80 (引数無視、below(2) を引き 2·draw−1)、FUN_0063f7b0、FUN_006404e0 を自分で読み、修正後コードと文単位・括弧対応まで突き合わせた。他要素 (辞書読込・受入判定・時間窓・qty/ahead・パスワード・行列・dimension/capacity) も全行を通して再確認し、新たな相違なし。
2. 独立シミュレーション (ra-126/sim_ra126.py、sim_out.json): 正典のシフト形を literal に実装し、VV-118 と異なる自前ストリーム3種で golden を生成。シフト形と実装の swap 連鎖形の置換・抽選回数が全ケースで一致することも併せて確認。
3. 自前テスト実行 (判定根拠ではなく実装照合の手段として): BASE を ra-126/work へローカル clone (65a299e) し、自前 golden のテスト 38 件 (シャッフル単体33 + select 全体5、総抽選回数の照合付き) を追加して実行。条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=ra-126/target (終了後削除済み)、cargo test --offline -p fo3_ui --lib ra126_。結果は test_ra126.log を実読: running 38 tests / 38 passed / 0 failed。clone と target は終了後に削除済み。FULLTEST は実行していない。hk_string_ptr の既知失敗は本照合の対象外 (自前テストはフィルタ実行のため同テストは未実行=未実測)。
4. 命名監査: hacking.rs に FUN_/DAT_/Cls_ 由来識別子 0 件、16進アドレス識別子 0 件 (grep 実測)。

## 退化ケースの注記 (判定を変えない、RA-125 確定の再確認)

- wordLength==0 は正典が qty 除算で先に例外となる経路で一致対象外。
- 選択0件時のパスワード表現差 (正典 null vs 実装 index 0)、qty 初期式の saturating_sub 差 (count<2 では最終枠評価に到達せず観測差なし)、parse_dictionary の from_utf8_lossy (実データ ASCII のため観測差なし) はいずれも記録のみ。

## STATE: DONE
- 00640d70 は PASS。RA-125 の不一致2要素 (シャッフル計算・リスト挿入順序) は正典形への修正を確認した。
