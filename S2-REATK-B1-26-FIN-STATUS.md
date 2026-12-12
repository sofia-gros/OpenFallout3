# S2-REATK-B1-26 FIN STATUS (統合担当)

対象: B1-26 / f3blk_00bc0000 全8 VA
- VA: 00bd4200 / 00bd69e0 / 00bd9e60 / 00bd8f90 / 00bd9640 / 00bdabf0 / 00bdb390 / 00bdba40
- drafted.tsv が権威。named_holds 空（全件下書き済み）を確認。

## 段階1: 着手実測 (2026-12-07)
- 統合クローン ~/workspace/openfallout3/vm-drafts/reatk-b1-bc0000: HEAD da77641, branch reatk-b1-bc0000, clean, identity sofia-gros <sofiagros4@gmail.com> — 実測確認済み。
- 配置先クレート fo3_gamebryo_core は BASE crates/ に実在（ls 実測）。BASE に専用 audio クレート無し（PLACEMENT 主張と一致）。
- 下書きファイル12件、全て400行以下（最大 wave_load 358行）。

## PLACEMENT 参照主張の grep 実測照合
- common::{Vec3,Atten,attenuation,SeamLog}: target_update / position_update が `use crate::common::{attenuation, Atten, SeamLog, Vec3}` — 一致。
- 他モジュールは SeamLog のみ — 概ね一致。ただし実測では msg_dispatch / msg_dispatch2 / msg_dispatch3 / msg_dispatch_tests も Vec3 を使用（PLACEMENT の「all other modules (SeamLog)」は Vec3 を省略していた。実測を正とする、軽微な記述差）。
- msg_dispatch2 は msg_dispatch::* を使用し msg_dispatch3::dispatch_rest2 を呼ぶ — 一致（msg_dispatch2.rs:347）。
- msg_dispatch は msg_dispatch2::{play_sequence, fade_dispatch, dispatch_rest} を呼ぶ — 一致（msg_dispatch.rs:248,274,285,286）。
- manager_update は msg_dispatch をコードで呼ばない — 一致（grep 0件）。
- テスト数: #[test] 合計84件（clone_buffer 11, common 3, manager_update 9, msg_dispatch_tests 16, position_update 6, prepare_buffer 9, stream_update 12, target_update 7, wave_load 11）— スクラッチ実測 84 passed と一致。

## パス書き換え判断
- 下書き内の全参照は `crate::...` 形式で、旧クレート名 fo3_reactk_b1_bc0000 の文字列は src 内に 0件（grep 実測）。
- 配置先でもモジュールはクレートルート直下に同名で置くため、モジュールツリー形状が保存され、`crate::` パスはそのまま解決する。よってパス書き換えは不要（書き換え対象ゼロ）。クレート内テストモジュールは `super::*` 使用で不変。
- lib.rs へのモジュール登録のみが統合側の変更（調整コミットとして分離・開示）。

## 相互呼び出しの配線判断
- PLACEMENT 通り「データモデル化（既定）」を維持し、書き換えなし。
  - manager_update → dispatcher: seam-log エントリ `dispatch:<type>` のみ（manager_update.rs:100,105 実測）。実コードの呼び出しシームへは配線しない（manager_update 内に dispatcher への実入力保持呼び出しは存在せず、配線は捏造になるため）。
  - wave_load → prepare_buffer、dispatcher 内部ヘルパ呼び出しも同様にデータモデル化のまま。
- 根拠: 下書きは呼び出し可能な実シームを持たず、ログ記録形式で書かれているため。

## 禁止識別子 grep（配置前）
- 下書き src: FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = 0件。
- 配置先 fo3_gamebryo_core/src 既存: 0件。

## 段階2: 配置・コミット
- 配置先: crates/fo3_gamebryo_core/src/ 直下に12ファイル（common, target_update, position_update, stream_update, prepare_buffer, wave_load, clone_buffer, manager_update, msg_dispatch, msg_dispatch2, msg_dispatch3, msg_dispatch_tests）。
- 全12ファイル cmp 一致（バイト同一）を確認、sha256 記録済み。
- 配置後 禁止識別子 grep: 配置ファイル内 0件。
- 配置コミット: 6d64dbb (12 files, 3372 insertions)
- 調整コミット: 2c375a4 — lib.rs へ12モジュール登録のみ。パス書き換えはゼロ件（上記判断参照）のため、書き換え専用コミットは無し。
- コミット後にテスト実行（flock 前にローカルコミット済み）。

## 段階3: テスト結果
- 試行回数: 1回のみで成功（失敗試行なし）。
- flock: 要求 2026-12-06T19:22:48Z / 取得 同時刻 / 解放 19:23:51Z。CARGO_BUILD_JOBS=2、PATH は flock 内側で設定、私有 CARGO_TARGET_DIR=.fin-target（使用後削除）。生成された Cargo.lock も使用後削除、作業ツリー clean。
- cargo check -p fo3_gamebryo_core --offline: exit 0。
- cargo test -p fo3_gamebryo_core --offline: exit 0 — クレート全体 1097 passed / 0 failed（doc-tests 0件）。
- 自レーン分内訳: 84 passed / 0 failed（clone_buffer 11, common 3, manager_update 9, msg_dispatch_tests 16, position_update 6, prepare_buffer 9, stream_update 12, target_update 7, wave_load 11）— スクラッチ実測 84/0 と完全一致。
- hk_string_ptr の失敗: なし。
- 警告は BASE 既存コード由来のみ（fo3_esm 等）。配置ファイル由来の新規警告なし。

## 申し送り事項（UB記録・癖、下書きからの引き継ぎ）
1. UB: attenuation/fade 経路で float→u16 変換結果が [0, 65535] 範囲外の場合、原典は UB、移植は Rust `as` の飽和で処理（テストは該当入力を回避）。
2. UB: stream_update state 2 で wrap=0 の除算（原典 UB、未再現）。
3. UB: wave_load / clone_buffer でサンプルレート <1000 のとき samples-per-ms=0 除算（原典 UB、未再現）。
4. 癖（意図的に保持）: message type 41 の条件 `(flags && 0x2000000) || (flags && 0x4000000)` は論理ANDであり、`flags != 0` として再現済み。
- その他シーム（値）: target_update の位置スケールと曲線 fraction/gate、stream_update の sync gate f64、wave_load/clone_buffer の GUID 選択とエラー文字列、prepare_buffer の effect GUID とパラメータ定数、msg_dispatch の設定値・現在時刻源・乱数範囲結果。シーム（呼び出し）: 仮想サウンド呼び出し、OS マルチメディア/DirectSound、割り当て、管理ヘルパは全て seam log に原典順で記録。

## 完了
- ローカルコミットのみ（push なし）。PC 未接触。鍵・認証情報未接触。
- 最終 HEAD: 2c375a4、作業ツリー clean。
