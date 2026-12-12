# CI 原典記録生産 第3バッチ STATUS

開始: 2026-12-11（継続レーン）。VM + GitHub Actions のみ。オーナー PC 不使用。公式台帳は変更しない。判定は拡張 differ（diffext/differ_ext）を使う。台帳反映はしない（判定と証跡まで）。

## 目的

1. 第2バッチで UNEXECUTED だった method 行 266 件について、fixture／ドライバ生成の被覆を広げる。
2. 被覆が広がった行＋生成機の改良（gencover +79 行・前進約500行）で新たに生成できた行を対象に、CI で原典記録を生産し拡張 differ で判定する。

## 第2バッチ除外 266 件の内訳（実測、batch2/calib/skipped_m.jsonl）

- screen genfail 152（生成側の transpile 失敗が大半。live gen8 で再screen して拾える分を測る）
- no mangled symbol (dem) 48 — 全件 units.json に VA 自体が不在（実測）。正典ユニットのクラス宣言テキストから dem／シンボルを合成して回復を試みる。うち screen ok は 18 件のみ（30 件は screen 側でも skip）
- reads pointer field（fixture モデル外）約57 — モデル拡張なしには対象外のまま
- owner struct unresolved 2（00ba1a50 / 00bb0850、ともに f3blk_00ba0000）— ユニットテキストのクラス宣言からレイアウト抽出（diffext §7 の申し送り）。ただし両件とも screen genfail が先行
- owner size 超過 2（8361 / 2308 バイト。ドライバの SETFIX バッファ 2048 上限）
- scope が通常識別子でない 2、resolution mismatch 等 数件（dtor 00ab4cd0 は dem 名の ~ 規約差）

## 判定対象内 UNEXECUTED 90 件のうち LNK2019 起因（実測）

stage2 でリンク失敗したドライバ = method 10 ユニット + free 2 ユニット。その全 casemeta 行が canon-missing:
- method 52 行（f3blk_005a0000 の 22 行ほか）
- free 4 行（007f9990、blk_00e40000 の 3 行）

### LNK2019 の根本原因（実測で特定）

- method: ドライバ側の宣言がシンボルと不一致。例 005ad730: 正典ユニットは `namespace f3m_005ad730` 内で非 virtual 定義（シンボル `?FUN_005ad730@FUN_005ad730_Owner@f3m_005ad730@@QAEXH@Z`）だが、ドライバは dem の scopes=[] / is_virtual=true から大域スコープ・virtual で宣言（`@@UAEXH@Z`）していた。→ **シンボルから scopes／virtual を復元して dem を作り直す**（シンボルが正）。
- free: 対象関数がユニット内で `static`（内部リンケージ）定義（007f9990、00e48470）。gen_unitsyms が static=False 固定だったため素通り。→ PC 校正で実績のある **staticfree 変形**（対象関数の `static` だけを外したユニット変形をコンパイル。リンケージのみ変更、本文はバイト同一）を CI パッケージに組み込む。

## 作業計画

- [ ] A-LNK: シンボル忠実な宣言で method ドライバ再生成（batch2 calib データ流用）+ free 2 ユニットの staticfree 化 → CI 再走 → differ_ext で再判定（Rust 結果は batch2 のものを流用）
- [ ] A-DEM: screen ok な dem 不在行に dem／シンボル合成 → ドライバ・ケース生成 → CI → Rust 実行 → 判定
- [ ] A-CTOR/UNRES: レイアウト抽出と個別対応（00ba37a0 / 00e39400 / 00ab4cd0 / 00ba1a50 / 00bb0850）
- [ ] C: 266 件を live gen8 で再 screen し、新規に通る行を回収
- [ ] B: gencover 4 クラスタ 573 行を live gen8 で regen → 成功行を通常パイプラインへ
- [ ] 集計: PASS／EXC-ONLY／DIFF／UNEXECUTED（DIFF は理由別）→ BATCH3-REPORT.md

## 制約の再確認

- 偽の合格は絶対禁止。判定を緩める変更はしない（必要になったら実施せず報告に明記）。
- GitHub API の 403／レート制限が出たらその試行では再試行しない。書き戻し push は [skip ci]＋workflow_dispatch のみ（再トリガーしない形を維持）。
