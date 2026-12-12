# S 同族・生成物置き換え判定レポート（2026-12-10）

生成器の S テンプレート生成物を、量産ハーネスの正典側全行実行結果と突き合わせて
全次元判定した結果。**公式台帳は変更していない**（flip はマネージャーの仕事）。
数字はすべて実測。生成成功を合格とは数えていない。

## 結論

| 対象 | 行数 | 一致 | 不一致 | 未実行 |
|---|---|---|---|---|
| ca（初期化子＋vtbl 登録形） | 1,305 | **1,304** | 0 | 1 |
| f4（float 設定登録形） | 422 | **416** | 6 | 0 |
| 合計 | 1,727 | **1,720** | 6 | 1 |

- 下書きが全行不一致だった S 同族について、生成物は **1,720/1,727 行（99.6%）が
  全次元一致**。下書きの不一致次元（vtbl 定数の取り違え・cleanup の一括登録形状）は
  生成物では全行で解消している。
- 不一致 6 行はすべて f4 で、失敗次元は identity（既定値）のみ。原因は生成器側の
  exe 読み取り欠陥（後述）で、修正は機械的。
- 未実行 1 行（0x00cb8d10）は生成自体が失敗した行で、判定材料がない。

## 方法

- **正典側**: 量産ハーネス（driver2）の全行 sweep 出力を再利用
  （`sreplace/canon/out_sweep_ca.txt` 1,305 ROW / `out_sweep_f4.txt` 422 ROW、
  PC の `A:\Project\openfo3-harness\harness\` から取得）。再実行はしていない。
- **生成物側**: 生成器（`gen/` の 13:12 時点コピー。メソッド拡張レーンの
  bind_global 修正後。試作で判定通過した 18 行の生成関数が試作出力と
  バイト単位で同一であることを確認済み）で同族全行を生成
  （`genharness_s/src/gen_s.rs`、1,726 関数生成成功 / 1 失敗）。
  PC の `A:\Project\openfo3-harness\sreplace\genharness_s` でビルド・実行し、
  試作と同じ観測モデル（SEnv）で全行の REGISTER／OBJ／ATEXIT を記録
  （`sreplace/results/results_gen_sweep_{ca,f4}.txt`、1,727 行全件応答、
  NO-GENERATED-ROW は 0x00cb8d10 の 1 件のみ）。
- **判定次元**（2026-12-10 裁定どおり）:
  - executed: 正典側が例外なく実行され、生成物側に登録があること
  - shape: ca = ENSURE→REGISTER→ATEXIT が各 1 回（初期化子ごとの atexit 形状）、
    f4 = 登録→ATEXIT が各 1 回
  - identity: 登録名と既定値ビット列の一致（ca は正典 OBJ 読み戻し、
    f4 は原典 exe の静的値＝manifest を正とし、実行トレースで交差確認）
  - vtbl（ca のみ）: 対応で比較。正典 OBJ の vtbl と生成物のアダプタトークンが
    ともに 0x00db3a94 であること（下書きの誤定数 0x00db8684 ではないこと）
  - cleanup: 正典側 _atexit 登録がちょうど 1 件（対象 VA を記録）、
    生成物側 ATEXIT が removed=true で対応すること。cleanup 本体は正典ユニット
    内部関数のため生成物側では実行観測できない（試作 18 行と同じ判定基盤）
- **判定器**: `sreplace/differ_sreplace.py`。行単位結果は
  `sreplace/sreplace_verdicts.tsv`（次元別 OK/NG と備考つき）。

## 特殊行の扱い

### sweep で未実行だった 7 行（ca）

正典側ドライバがセル解決に失敗した 7 行のうち 6 行は、正典ソースの thunk 本体が
指すセル（ソース命名セル）を原典 exe から直接読むことで identity／vtbl を回復し、
生成物側と照合できた。**6 行とも全次元一致**:

| VA | 設定名 | 値 | 備考 |
|---|---|---|---|
| 0x00ca6b70 | fDispTargetFactionRankBase | 3f800000 | セル 00f5e424 |
| 0x00cab040 | fCombatDetectionDialogueIdleMaxElapsedTime | 41200000 | セルはソース表記 DAT_f5f9f0 = 0x00f5f9f0 |
| 0x00cb9cd0 | fFatigueCastBase | 41700000 | 正真正銘の双子行（別セル・別 BSS） |
| 0x00cbedd0 | fFatigueCastBase | 41700000 | 同上。cleanup は両行とも FUN_00d90390 |
| 0x00cbaf90 | iPCStartSpellSkillLevel | 0000001e | |
| 0x00cbb050 | iPCStartSpellSkillLevel | 0000001e | |

- **0x00cb8d10 は未実行（判定不能）**。生成器も生成に失敗
  （`KeyError: 'VA 3f000000 not in any section'`）。原典 exe 上、ソース命名セル
  0x00f61528 の内容は [00def220][00db3a94][3f000000] の繰り返しパターンで、
  0x00def220 の文字列は `fStatsHealthLevelMult`。標準レイアウト
  （vtbl／値／名前ポインタ）での抽出が正典 sweep・生成器の双方で成立しない行。
  観測できた事実はここまでで、値の推測による判定はしていない。

### 不一致 6 行（f4、identity のみ）

対象: 0x00c8d120 / 0x00c8d210 / 0x00c8d300 / 0x00c97b50 / 0x00ce60d0 / 0x00ce6190
（fLightLODStartFade:Display ほか LOD／地形系の float 設定）。

- 生成物の登録値が、正典 exe の静的値 **00000000** と食い違う
  （生成値は 206c6564 等の文字列断片状ビット列）。
- 原因: これら 6 行の既定値セルは .data セクションの**ゼロ初期化末尾領域**
  （virtual size > raw size）にある。原典 exe ファイル上の内容は 0 で、
  中立な PE パースでも 00000000 を確認した。
- 生成器の exe 読み取り（gen/extract.py）はこの領域の VA を誤って対応付け、
  別領域の文字列バイトを読んでいる。**生成器の読み取り側の欠陥**であり、
  修正（vsz>rawsz の範囲は 0 を返す）は機械的。
- なお正典側ドライバの実行トレースも生成物と同じ誤値を示した
  （再コンパイル済み正典ユニットのデータ再構成が同じ対応付けを共有しているため）。
  「バイナリが勝つ」原則により正典値＝exe 静的値 00000000 を採用し、不一致とした。
  **この汚染は正典ドライバ側にも存在する**ため、今後 .data ゼロ末尾セルに依存する
  正典実行は同じ誤値を拾う点に注意（量産レーンへの申し送り）。

## 台帳への含意（マネージャー向け、flip は未実施）

現在の公式台帳（合格 10,676／残り 19,231）に対して:

- **合格へ戻せる行: 1,714 行**。内訳は、11:25 に取り消された試作 18 行と、
  12:45 に取り消された 1,702 行のうち 1,696 行。いずれも生成物の実行判定で
  全次元一致が実測された行。
- **取り消しのまま残る行: 6 行**（上記 f4 identity 不一致）。生成器の読み取り
  修正後に再生成・再判定すれば合格側へ動く見込みだが、現時点では未実測。
- **現行合格のまま生成物判定で裏付けが取れた行: 6 行**（sweep 未実行だった回復行）。
- **0x00cb8d10 は現行合格のままだが、生成物側の判定材料がない**。
  旧方式の合格根拠しかない行として、扱いはマネージャー判断に委ねる。

## 成果物

- 行単位判定: `phase2/sreplace/sreplace_verdicts.tsv`（1,727 行＋ヘッダ）
- 判定器: `phase2/sreplace/differ_sreplace.py`
- 正典側入力: `phase2/sreplace/canon/out_sweep_{ca,f4}.txt`
- 生成物実行結果: `phase2/sreplace/results/results_gen_sweep_{ca,f4}.txt`
- 生成物ソース: `phase2/sreplace/genharness_s/src/gen_s.rs`（PC 側にも同一物）
