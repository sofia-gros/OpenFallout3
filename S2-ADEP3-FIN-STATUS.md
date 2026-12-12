# S2-ADEP3-FIN STATUS (統合担当レーン)

対象: A-DEP3 47 VA (drafted.tsv 権威、実測 47件)
- 006195d0 依存24件、00600960 依存5、006cd570 依存5、00766020 依存3、
  00517950 依存1、00510230／00510390／00510520／00683780／006cfef0／
  005ad6b0 依存 各1、004338f0 依存2、00433910 依存1
- **00bee190 は A4 データでは単独阻害0件（関与11件は全て複合阻害）の
  ため寄与0件**（下書きレーン STATUS から引き継ぎ）
- named_holds: 0件 (実測: ヘッダ行のみ)
- 既着地照合: 完全0・部分0、全件新規下書き (下書きレーン報告)

## 着手時実測
- 統合クローン ~/workspace/openfallout3/vm-drafts/adep3: HEAD
  da77641cf698fe9289a6333d83c8ab726a6182ca、ブランチ adep3、clean、
  git identity sofia-gros <sofiagros4@gmail.com> — 想定通り (実測確認済み)
- 下書き側テスト: 18 passed / 0 failed (test.log 実測、#[test] 18件)

## PLACEMENT 主張との照合 (配置前 grep 実測)
1. 配置先 fo3_script／fo3_esm／fo3_save は本クローンに実在 (crates/ 実測)。
   lib.rs は `pub mod` 登録方式。
2. 相互参照の主張「相互呼び出しはデータモデル化」は**実測と一致**:
   scratch src 4モジュールには `use` 文・`crate::`・他モジュール名への
   参照が一切ない (grep 実測 0件)。全呼び先は名前つきシーム (クロージャ)。
3. **分割とバイト同一配置の両立不可**: tests/trace_tests.rs (単一ファイル)
   が4モジュール全てを `adep3_drafts::` 経由で import する。PLACEMENT の
   3クレート分割 (fo3_script／fo3_esm／fo3_save) ではこの単一テスト
   ファイルが複数クレートにまたがり、バイト同一配置と両立しない。
   → 確立済み先例 (手順3) に従い **fo3_script へ1クレート集約**する。
   根拠: script_queries.rs が 47件中33件を占める最大モジュールであり、
   集約先として自然。fo3_script/src に同名ファイル (script_queries.rs /
   containers.rs / saveload.rs / form_queries.rs) は無く衝突なし (実測)。
   src 内 #[cfg(test)] モジュールは 0件 (grep 実測) のため、クレート内
   テストの `crate::` 保持問題は発生しない。
4. 実コードで呼び出し可能なシームの実在確認: 下書きの呼び先
   (console_print 006195d0 等) は本クローン内に実コードとして着地して
   いない (A5/A6 等の着地は本 BASE スナップショットに含まれない、
   A-DEP2 FIN と同型)。→ PLACEMENT の「データモデル化 (既定)」通り
   **配線しない (書き換えない)**。検証フェーズへ申し送る。

## 禁止識別子 grep (配置前)
- スクラッチ src + tests: FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = 0件 (実測)

## 配置 (完了)
- 配置先: crates/fo3_script/src/ (1クレート集約、上記照合3項の通り) —
  script_queries.rs (261行, sha256 6f16a57c…), containers.rs (116行,
  96ed228b…), saveload.rs (79行, 7bbbe426…), form_queries.rs (59行,
  6cff00bb…) の4ファイルを **バイト同一** 配置 (cmp + sha256 一致を実測)。
- lib.rs に pub mod containers / form_queries / saveload /
  script_queries を登録。
- 禁止識別子 grep (配置後, 新規4ファイル): 0件。
- リポジトリ規範 (400行上限): 配置4ファイル・テストファイル (346行)
  ともに上限内。

## 調整コミット
- dfc537d — crates/fo3_script/tests/adep3_trace_tests.rs を配置。
  スクラッチ版との差分は use 行4行の `adep3_drafts::` → `fo3_script::`
  のみ (diff 実測で当該4行のみ)。禁止識別子 grep (テストファイル): 0件。
- src モジュール側の書き換えは一切なし (パス書き換え不要だった)。

## テスト (完了)
- flock: S2-ADEP3-FIN-flock.log に要求/取得タイムスタンプ記録。
  CARGO_BUILD_JOBS=2、PATH は flock 内側で export、私有
  CARGO_TARGET_DIR (.target-adep3、使用後削除済み)。
  Cargo.lock は生成されず、yanked pin-project-lite 問題なし
  (兄弟クローンからのコピー不要だった)。
- 試行1: **失敗** — flock 内側の PATH が誤り (cargo の実パスは
  ~/.rustup/toolchains/1.99.1-…/bin で、~/.cargo/bin ではない)、
  CHECK_EXIT 127 / TEST_EXIT 127 (cargo: command not found)。
  コード起因ではない。
- 試行2: PATH を修正して再実行。cargo check --offline --tests
  -p fo3_script = CHECK_EXIT 0。cargo test --offline -p fo3_script
  = TEST_EXIT 0。
  - lib ユニットテスト: 42 passed / 0 failed
  - **adep3_trace_tests (自レーン分): 18 passed / 0 failed**
    (スクラッチ側 18 と一致)
  - doc: 0
  - **fo3_script 合計: 60 passed / 0 failed**
  - 警告2件 (unused import `Read`、unused_mut) は fo3_esm 既存由来。
- hk_string_ptr 失敗: なし (対象クレート外でもある)。
- 作業ツリー: テスト後 clean (生成物は全て削除済み)。push なし。

## 申し送り事項 (下書きレーン MAPPING/STATUS から継承)
- シーム一覧: 全ての未着地呼び先は名前つきシーム (クロージャ) として
  データモデル化済みで、FIN では配線していない。対象: console_print
  (006195d0, A5 着地だが本クローンに含まれない)、element-reset
  (00600960, A6)、debug-log (006cd570, A6)、forwarded getter
  (00766020, A6)、parse-params (00517950, A1)。前方行
  (005105d0/005105f0/00510600) は着地済み内側クエリへ、parse_flag_command
  は 00517950 へ、いずれもクロージャシーム経由のみ。検証フェーズの
  シーム接続工程で接続判断が必要。
- UB 記録 (原典の UB は再現せずデータモデル化のまま保持):
  (1) 0050ff10: 原典は ref->form を無チェック参照 (null 時 UB)。
      移植側は Option を取り None を 0.0 扱い。FIN で無チェック参照に
      戻してはならない。
  (2) セーブロードのリーダー群: 原典は境界無チェック。移植側は直接
      インデックス (UB の代わりに panic) — シーム判断は検証フェーズ。
  (3) 00510490: 原典はポインタ同一性でキャッシュ、移植側は u64 id。
- 正典の癖の保存箇所 (書き換えていない):
  (1) 006e0840: rec.fourth フィールドは両分岐で代入される原典の癖を保存。
  (2) 005eb2f0: リサイズ時の move 件数引数 (len-1) をシームイベントに記録。
  (3) 005a3d30: kind シームは非ゼロ経路で2回呼び出される。
  (4) 00513650: (int) 切り捨てを `as i32` でモデル化 (乖離は原典 UB
      範囲のみ、オーナー規則により対象外)。
- 00bee190 寄与0件の事実は冒頭の通り。

## 段階記録
- [x] 配置前照合
- [x] 配置
- [x] コミット前 (配置コミット 0cf774d、調整コミット dfc537d)
- [x] テスト (60 passed / 0 failed、自レーン分 18/18)
