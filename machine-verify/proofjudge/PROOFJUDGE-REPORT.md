# PROOFJUDGE-REPORT — 易クラスの証明の量産（クリーン作業域）最終報告

実施: 2026-12-11 11:52〜（JST)、VM のみ。`gen8/calib-tl/work/` には一切触れていない（資産は gen8 本体・calib-tl ルート直下ファイルから個別複製）。

## 結果サマリ

| 仕事 | 結果 |
|---|---|
| 1. 生成済み 681 行の differ 判定 | **実施不能（不足資産を実測で確定）**。原典側の実行記録が存在しないため判定できない。捏造はしていない |
| 2. DIFF 7 行の修正・再証明 | **4 行が PASS になり台帳反転済み**。3 行は生成コードが正典と一致しており、差分は測定系の限界と分類（反転しない） |
| 3. VA 不一致 17 行の修復・反転 | **完了**。17 行全ての台帳 VA キーを修復（verdict は proofmass が反転済みだった）。監査記録あり |
| 4. emit 失敗行への対応付け適用 | **前進ゼロを実測で確定**。対応付け成果は emit 失敗の原因（extern struct 競合）に対処せず、locate 段の易 52 行へのカバーも 0 件 |

**本レーンで新規に証明できた累計: 4 行**（005b4fe0 / 0061a050 / 00b719c0 / 00b9b7f0、いずれも differ PASS・全ケース一致）。
台帳センサス（proofjudge の数え方: 全 chunks の col4 == 合格）: 12,570 → **12,574**。

## 仕事1: なぜ 681 行を判定できないか（実測）

- 681 行の集合自体は確定: triage の易 2,542 行 × rerun で生成成功（stage=ok) 777 行 − 判定済み 96 行 = **681 行**（`work/unjudged681.json`)。
- differ 判定には原典側の実行記録（VS2005 ドライバを原典ユニットで走らせた結果）が必須。その記録は `gen8/calib-tl/final_results/`（134 ファイル）に **233 VA 分しか存在せず、全て校正標本 268 行の内側**。681 行との重なりは **0 件**。他の保管場所（calib-tl/results、results_pc）にも無い。
- 新規記録の作成は Windows + VS2005 (cl.exe) の実行が必須で、VM では作れない（g++ 代替は FPU／コード生成意味論が変わり証明にならない）。PC はオーナー指示でビルド禁止＋到達不能、CI は認証未解決。
- 結論: 681 行の判定は「原典側記録が Windows 環境で生成されるまで」進められない。これは proofmass レーンの棚卸し結論とも一致する。

## 仕事2: DIFF 7 行

### 修正して PASS（4 行、台帳反転済み）

再証明の方法: calib-tl の組立済み crate を `proofjudge/work/crate` に複製し、修正を適用して genharness を再構築（flock + CARGO_BUILD_JOBS=2、約16分）、対象行のケースだけを再実行し、ROW ブロックを差し替えて differ_tl.py を再実行。**268 行中ちょうど 4 行だけが変化し、残り 264 行は判定・diff_dims ともベースラインと完全一致（回帰ゼロ）**。全体: PASS 141→145 / DIFF 43→39。根拠: `work/verdicts_fix1.jsonl`、監査 `work/diff4_flip_audit.json`、バックアップ `work/ledger-backup-diff4/`、修正差分 `work/fixes/gen_rows_fixed.diff`。

1. **005b4fe0**（free, f64; 正典 `return value > minimum ? value : minimum;`) — 生成モジュールは正しく、欠陥は生成器のアダプタ生成側にあった: (a) f64 引数を `Arg.u`（下位32bit）の複写で復号、(b) f64 返値を RET 行に記録していなかった。**生成側を修正**: `gen8/gen.py` の両エミッタ（free/method）で引数復号を `io.args[i].d`（main.rs が格納する完全な f64 ビット）へ、f64 返値に `f64={:016x}` 記録分岐を追加。再証明: 46/46 ケース PASS。
2. **00b719c0**（free, f64; 正典 `return dA < dB ? dA : dB;`) — 同上のアダプタ欠陥（両引数 f64）。同じ生成側修正で再証明: 44/44 ケース PASS。台帳キーが索引 VA (00af4610) だったためシンボル VA へ修復のうえ反転（衝突なし）。
3. **0061a050**（free, bool; 正典 `return DAT_010769ac != 0;`) — 生成器の系統的誤り: 値比較のグローバル読取を `env.gptr(0)`（0→PTR_NULL 変換付き）で出力し、式が常時 true になっていた。モジュールを `env.g::<u32>(0) != 0` へ手修正（計算トレースは不変）: 1/1 ケース PASS。※同種の gptr 誤用が他の生成行にもあり得る。生成器側の恒久対策（値として読む文脈では gptr を使わない）は生成機レーンへの申し送り。
4. **00b9b7f0**（method, void; 正典 `FUN_00b9b400((unsigned int)DAT_011f9410); m_2b8 = 1;`) — 生成器が呼出先への呼出を脱落させていた（呼出先関数自体はモジュール内に生成済みだが未呼出）。モジュールを手修正し、セル 189 (= DAT_011f9410) の値を渡して呼出を復元: 12/12 ケース PASS。台帳キー修復（00b0cb40→00b9b7f0）込み。

### 測定系の限界と分類（3 行、生成コードは正典と一致、反転しない）

5. **00c04d60**（method, int; 正典 `if (m_0x60 && !_DAT_011F941E) return 1; return 0;`) — 生成コードは正典とトレース一致。全 14 ケースで原典ドライバが `_DAT_011F941E` を SET できず (SETERR)、ドライバ常駐値（非ゼロ）のまま実行され全ケース 0 を返した。ケース入力は 00 で、Rust 側は入力どおり 0 を読む。差分はケース入力を適用できない原典ハーネス側の失敗に起因する。
6. **00c24e90**（free, char**; 正典 `return &g_01202680_arg1;`) — 正典はスタブ領域のポインタを返す。differ の `ptr_match` には stub クラスと一致する規則が存在せず（ptrmodel の解剖でも stub は 9 件全 DIFF)、Rust 側のどの値でも構造的に一致不能。differ 側の拡張（stub 対応規則）が前提。
7. **00c43d60**（method, InitSelfPointer; 正典 `m_pSelf = (int)this; return 1;`) — 生成コードは意味的に同一。自己ポインタ書込の WR バイト／ラン比較が実アドレス値に依存するため一致不能（ptrmodel が記録した自己ポインタ書込クラスと同種）。

## 仕事3: VA 不一致 17 行

- 17 行の verdict は proofmass が索引 VA 経由の同一性確認で 合格 に反転済みだった。本レーンは **col0 の VA キーを索引 VA → シンボル埋め込み VA へ修復**（全 17 行）。
- 修復前の検証: 全 17 行に校正 PASS（diff_dims 空）があり、シンボルが対象 VA を埋め込み、17 個のシンボル VA をキーに持つ既存行は無し（衝突なし）。修復で合格センサスは不変（12,570、キーだけの変更）。
- 監査: `work/va17_repair_audit.json`（行ごとにファイル・行番号・旧キー・新キー・シンボル・根拠）。バックアップ: `work/ledger-backup-va17/`（対象 14 ファイル）。

## 仕事4: emit 失敗 1,698 行と対応付け

- proofjudge の数え方では emit 失敗の易は **1,706 行**（引き継ぎ値 1,698 との差 8 は後述の数え方の差と同系）。
- 対応付け成果（correspond_out.jsonl、20,011 件の推定）が def_va でカバーするのは 337 行。しかし失敗理由の分布はカバー有無で変わらない（両群とも extern struct conflict が最多群）。emit 失敗の原因は対応付けではなく型モデルの extern 宣言競合。
- 対応付けが効くはずの locate 段の易 52 行については、カバー **0 件**。
- さらに、仮に生成が進んでも判定は仕事1と同じ原典記録不足で不可能。対応付けレーン自身の報告も「生成への投入前に無作為標本で誤り率を測るべき」としている。
- 結論: 現存の対応付け成果から生成→判定へ進められる行は **0 件**（実測）。記録: `work/job4_assessment.json`、`work/emit_easy.json`。

## 数え方の差異（調整事項として申し送り）

合格センサスが資料間で ±8 ずれる: proofeasy 報告 12,453 / proofmass 報告 12,562 / proofjudge 直接数え 12,570（VA-17 修復前後で不変、本レーンの 4 反転後は 12,574)。emit 失敗数も 1,698 vs 1,706 で同量の差。VA の重なり・重複行の数え方の違いとみられるが、本レーンでは原因を特定していない。コーディネータ側での突合せを推奨。

## 生成器への申し送り

- `gen8/gen.py` の f64 アダプタ欠陥 2 点は本レーンで修正済み（両エミッタ、構文検証済み）。旧系統のコピー `gen/gen.py`（330 行・622 行付近）にも同じ欠陥が残っている（本レーンのパイプライン外のため未修正）。
- gptr の値読取文脈での誤用（0061a050 型）と、呼出脱落（00b9b7f0 型）は生成器側の欠陥クラスとして記録した。恒久修正は生成機レーンの担当。
- differ 拡張の前提条件（ptrmodel の 4 件に加えて）: stub クラス対応規則、SETERR グローバルを抱えるユニットのケース入力適用、自己ポインタ書込のアドレス変換。この 3 件が揃うまで、該当クラスは PASS を出せない（コード側では直せない）。

## 成果物

- `proofjudge/STATUS.md` — 経過記録
- `proofjudge/differ/` — differ 一式＋ベースライン verdicts（268/268 再現済み）
- `proofjudge/work/verdicts_fix1.jsonl` / `differ_fix1_stdout.txt` — 再証明の differ 出力
- `proofjudge/work/diff4_flip_audit.json` / `va17_repair_audit.json` — 台帳変更の監査記録
- `proofjudge/work/ledger-backup-diff4/` / `ledger-backup-va17/` — 変更前 chunks のバックアップ
- `proofjudge/work/fixes/gen_rows_fixed.diff` — crate 側修正の差分
- `proofjudge/work/unjudged681.json` / `emit_easy.json` / `job4_assessment.json` — 棚卸しデータ
- crate の target は削除済み（VM 容量規則）。
