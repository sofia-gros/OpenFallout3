# S2-NEXTWAVE-B137 STATUS
- レーン: B137 draft (VM のみ、PC 全面禁止・ゲーム中)
- 開始: 2026-12-06 17:16 JST
- モード: 下書き最大化（flip なし、台帳 TSV 書き換えなし、RA/CK 割当なし）
- 事前承認: プロジェクトワークツリーでの git/ビルド/テストはオーナー事前承認済み（2026-11-26 恒常承認＋2026-12-06 11:48）。実行リスク通知が付いても止まらず完遂する。
- 対象: typefamily.tsv の B137 バンドル集合から直接抽出 = 505行（全て ledger-S023.tsv、原典ファイル src/f3staging/f3blk_00bc0000_o2.cpp）
  - family: HAND 494 / ACC-CALLFLOAD 6 / DTOR-SCALARDEL-A 3 / SET-CONSTSTORE 1 / SET-ARGSTORE 1
  - HELD: 10行 (00bc1a60, 00bc8600, 00bcf720, 00bcf730, 00bcf740, 00bcf750, 00bcf760, 00bcf770, 00bcf840, 00bd8200) — named-hold として記録。いずれも load→return / 単一ストアのみの自明な getter/setter のため、理由付きで下書き対象にも含める（下記）。
  - GEN-CLEAR: 0行
  - verdict: 「関数がない未実装」499 / 「関数あるが中身が違う」6 (00bc95f0, 00bc97a0, 00bcb240, 00bcb7c0, 00bde750, 00bdf740)
  - トレース長: min 32 / median 224 / max 25708 字（<300:317, 300-1000:145, 1000-3000:35, >=3000:8）
  - 抽出物: step2-scratch-nextwave-b137/rows.json, traces.txt, extract.py, bodies/（原典本体 502件）
- トレース完全性チェック: 制御構造バランス（IF/ENDIF、FOR+DO/ENDLOOP の対応）を全505行で機械検査 → 不均衡候補 244行。台帳トレースは単文 IF の ENDIF 省略等でトレース単独では入れ子が復元不能な行を含むため、該当行は f3_decomp 原典ソース（VA 注釈つき本体、502/505行分を bodies/ に回収）から本体を確認してから実装する。原典本体が同ファイルに無い 3行 (00bc1e30, 00bc8650, 00bd78b0) のうち 00bc1e30 はトレースが完結（空白スキップ→走査→長さ加算）しているためトレースから実装し、残り2行は named-hold。
- HELD 下書き理由: 00bcf720-00bcf770/00bcf840 は単一フィールド load の return、00bc8600 は定数ストア、00bd8200 は引数ストア、00bc1a60 は buf[0x30]=0 と this 返却のみで、いずれも計算トレースが自明。同定できない対象・大域値は名前付きシームとして分離する。
- クローン: vm-drafts/b137（git clone --local from BASE）、ブランチ nextwave-b137-draft、git identity 設定済み。push しない。
- 進捗: 抽出・完全性チェック・クローン完了。テスト期待値（トレースのみから）作成中。

## 完了記録
- 対象行数: 505（GEN-CLEAR 0行、HELD 10行は全て自明な getter/setter のため理由付きで実装に含む）
- 内訳: 実装 72 / 保留 433（行ごとの理由は step2-scratch-nextwave-b137/holds.tsv。主な理由: 未移植の呼び先依存、未同定の大域参照、例外送出、ヒープ割当、大規模セクション）
  - 配置先: vm-drafts/b137 の crates/fo3_gamebryo_core/src/b137_inits.rs（初期化・ストア 26行）、b137_loops.rs（ループ・走査 13行）、b137_values.rs（値計算・述語・転送・HELD 33行）、テストは crates/fo3_gamebryo_core/tests/b137_draft_tests.rs
  - トレース完全性: 不均衡候補 244行は原典本体（bodies/ に 502件回収）で確認。原典本体が無い 3行のうち 00bc1e30 はトレース完結のため実装、00bc8650・00bd78b0 は named-hold。
  - シーム記録: 乱数割合（00bc4b40）、時刻取得（00bd7720/7760）、ファイル削除/作成（00bcd140/00bce0e0）、大域スロット（00bc85e0/00bce5f0/00bc8600）、単一実体（00bccee0/00bd6800）、HELD getter の供給源（00bcf720-770/840）等は全て名前付き引数・クロージャとして分離。
  - 00bd8580 の負値→u16 変換は 2 の補数の下位 16 ビットとして実装（MSVC 変換の実挙動に合わせた仮定として記録）。
  - 00bc04d0 の正規化は呼び先メソッドの定義（長さで割る）として内包した。
- テスト実測: cargo check --offline --tests 成功、cargo test --offline（フィルタ指定は自テストファイルのみ、全件実行を確認）43 passed / 0 failed
- flock: 取得3回（総所要 944秒→1576秒→752秒、大半は他レーンとの競合待ち）。1回目はテスト名と実装関数名の衝突等34件のコンパイルエラーを一括修正、2回目は list_walk_2080 の期待値側の解釈誤り（次の要素のフラグの所属）を実装側で正し、3回目で全件通過。当初方針の再取得1回を超えた理由: 2回目はコンパイルではなくテスト期待値の意味論の誤りで、修正後の確認なしに報告できないため。
- 命名 grep: 自分の .rs 全体（b137_*.rs と b137_draft_tests.rs）で禁止パターン 0 件を確認
- プライベート CARGO_TARGET_DIR は実行後削除済み
- コミット: 3a807c958e9f305b8443607f66470fcfd444c855（vm-drafts/b137、ブランチ nextwave-b137-draft、push なし）
