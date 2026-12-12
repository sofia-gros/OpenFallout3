# VM 側 全数再実行 STATUS

開始: 2026-12-11 08:16 JST（VM 時刻表示 2026-12-10 23:16 UTC 系）
理由: オーナーの PC が 2026-12-11 08:14 頃に落電し回線も不通。オーナー指示「VM使うしかない」を受けて VM 側で独立に継続する。PC 側の結果（08:02 時点で 3,273 行まで到達）は PC のディスクに残っており、復旧後に VA 主キーで合流させる。

## 構成

- パイプライン: 凍結スナップショット `rerun/snapshot/` の作業コピー（`vmrun/gen8/`）。スナップショット本体と gen8 live ツリーは未編集。
  - 作業コピーへの変更は VM 適応のみ: `work/adapter.py` の BASE を PC パスから VM パス（`~/workspace/openfallout3`）へ戻した1行。
  - スナップショットに無いモジュール（extract.py／defindex.py／demangle.py／cfg.py／work/xindex.py）は live ツリーからコピー（入力として読むだけ）。
  - 行リスト: `vmrun/gen2/out/coverage_remaining.jsonl`（17,396 行、live gen2 のコピー）。
  - wiring 資産: スナップショット同梱分を `vmrun/wiring/` へコピー。
  - venv: live gen8 の venv をシンボリックリンクで使用（libclang.so）。
- ランナー: `work/fast_full_gen.py`（PC 側と同一形式。再開可能・行キャップ 45 秒・stage 記録）。
- 設定: GEN8_WORKERS=2、GEN8_ROW_CAP=45、PYTHONUTF8=1。
- 出力: `vmrun/gen8/out/full/results.jsonl`（`vmrun/results.jsonl` はこれへのシンボリックリンク）。モジュールは `vmrun/gen8/out/full/modules/`。
- 起動: nohup で切り離し済み（本体 PID 5330、ワーカー 2）。ログは `vmrun/run.log`。
- スモーク確認済み: 起動前に1行を attempt し、パイプラインが VM で最後まで動作することを確認（その行は emit 段の既知理由で失敗＝生成機の正常動作）。

## 進捗

- 08:16 起動。population=17396 already_done=0 todo=17396。
- 08:21 実測: 400 行処理済み、ok=92（23.0%）、速度 約1.44 行/秒（ランナーログ elapsed=277s）。残り 16,996 行をこの速度で割ると約3.3時間＝**完走見込み 11:40 JST 前後**（見込み。ユニット構成で速度は変動しうる）。PC 側の途中実測（約1.4行/秒・ok率 約20%）と同程度の速度が VM でも出ている。

## 注意

- 生成成功は合格ではない（判定はハーネスの仕事）。
- PC 復旧後の合流と最終集計（FULL-RERUN-REPORT.md）は別レーン担当。本レーンは VM 側の完走（または完走見込みの確立）まで。
- VA 重複について: PC 側 results.jsonl には重複 VA の存在が確認されている（前任レーン記録）。VM 側は独立ファイルのため、合流時に VA で突き合わせること。
