# S2-REATK-B1-12-FIN STATUS

対象: f3blk_00500000 の13行 (00513100, 005112a0, 00512500, 00513f50, 00514180, 00511a60, 00511060, 00510bf0, 005138d0, 00511e00, 00510520, 00514030, 00514400)、モジュール measured_a.rs / measured_b.rs、配置先 crates/fo3_script
スクラッチ正本: ~/workspace/openfallout3/step2-scratch-reatk-b1-500000/ (PLACEMENT.md/MAPPING.md/drafted.tsv)
クローン: ~/workspace/openfallout3/vm-drafts/reatk-b1-500000、ブランチ reatk-b1-500000

## 初期確認
- git status: clean (porcelain 出力なし)
- HEAD: da77641 "VM draft base: snapshot tree of INI2 commit 8cd9ea5c..." (BASE da77641 系と一致)
- git identity: sofia-gros <sofiagros4@gmail.com> 設定済み確認
- PLACEMENT.md 指定: 配置先 fo3_script、モジュール measured_a.rs/measured_b.rs、lib.rs が両方を re-export。配置時書き換え記載: `crate::measured_a::*` / `crate::measured_b::*` → `fo3_script::measured_a::*` 等（それ以外書き換え不要）

## 検証フェーズへの申し送り (下書きレーン引き継ぎ、そのまま記録・配置時に直さない)
- 値未同定の定数シーム3件 (0x00dc0768、0x00db38b8、0x0108c3f4)。値は発明されていない。
- 00510520 の静的キャッシュのモデル化 (MAPPING.md に詳細、FactionCache 構造体としてモデル化)。
- 下書きレーン実績: 中間チェック点一発 green (型エラー再取得0回)、テスト期待値起因の再取得なし (W123 強化版導出表を適用し、テスト作成前に表だけからの再計算で自己検証済み)。スクラッチ側テスト 12 passed / 0 failed (下書きレーン実測)。

## 配置結果
- 配置ファイル: crates/fo3_script/src/measured_a.rs (129行), crates/fo3_script/src/measured_b.rs (211行) — スクラッチ crate/src/ からバイト同一コピー
  - measured_a.rs sha256: 1b54f38fba71ccaa4d8a5f2ed17295936278f3e4847d82799e00dccd2a3d4467 (元/先一致、cmp OK)
  - measured_b.rs sha256: ceff0f5f9cc5803a2ec567c9172175a7037aebe7e3e601fc8002ea63cf5b68cd (元/先一致、cmp OK)
- モジュール登録: crates/fo3_script/src/lib.rs に `pub mod measured_a; pub mod measured_b;` 追加
- 配置コミット: 0980d86 (テスト実行前にコミット済み)
- 調整コミット (PLACEMENT.md 記載の書き換えを分離): d276168 — テストファイル crates/fo3_script/tests/measured.rs を配置し、冒頭2行の import を `use reatk_b1_500000::measured_a::*;` / `measured_b::*` から `use fo3_script::measured_a::*;` / `measured_b::*` へ書き換え (diff はこの2行のみ)。モジュール本体には crate:: 参照が無く書き換え不要だった。
- 命名 grep: 配置ファイル全体 (measured_a.rs / measured_b.rs / tests/measured.rs) で FUN_/DAT_/Cls_/GlobalObjectO2 および fun_/dat_ は 0件 (偶然一致の判断対象もなし)

## マーカー
- [完了] 配置完了
- [完了] コミット完了 (配置 0980d86 / 調整 d276168)
- [完了] テスト結果 (下記)

## テスト
- flock: 要求 1796573735 (2026-12-06T16:15:35+00:00) / 取得 同時刻、待ち時間 0秒。取得は1回のみ (試行1回、一発 green、失敗理由なし、再取得なし)
- コマンド: flock 内で `cargo check --offline --tests -p fo3_script && cargo test --offline -p fo3_script` (CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR=クローン配下 .fin-target、使用後削除済み)
- Cargo.lock: クローンに無かったため兄弟クローン reatk-b1-460000 の生成済み Cargo.lock を一時コピーし、使用後削除済み (コミットされていない、git status clean)
- 結果 (ログ S2-REATK-B1-12-FIN-test.log の test result: 行からのみ採用):
  - lib ユニットテスト: 42 passed / 0 failed
  - tests/measured.rs (本レーン分、13行分を12テストでカバー ※005112a0と00512500は合体テスト): 12 passed / 0 failed
  - Doc-tests: 0 passed / 0 failed
  - 対象クレート合計: 54 passed / 0 failed、check も成功
- 試行回数: 1回。失敗: なし。
- 最終 git 状態: clean、HEAD=d276168 (調整) / 0980d86 (配置) / da77641 (BASE)。push なし (ローカルコミットのみ)
