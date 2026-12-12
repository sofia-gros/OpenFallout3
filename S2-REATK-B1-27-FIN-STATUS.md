# S2-REATK-B1-27-FIN STATUS (統合担当)

対象: B1-27 (f3blk_00720000, 全2 VA: 0072b280, 0073a860)。named_holds 空。
スクラッチ: ~/workspace/openfallout3/step2-scratch-reatk-b1-720000/ (drafted.tsv が権威)
統合クローン: ~/workspace/openfallout3/vm-drafts/reatk-b1-720000

## 着手時実測 (2026-12-07)
- 統合クローン: HEAD da77641, branch reatk-b1-720000, clean, identity sofia-gros <sofiagros4@gmail.com> — 指示通り実測確認。
- 下書き側テスト: test.log に 13 passed / 0 failed (#[test] 実数: target_predicate 8 + high_process_ctor 5 = 13 と一致)。

## PLACEMENT 主張の grep 実測照合
- 「BASE fo3_combat/src/lib.rs 45行目に pub mod ai_process;」→ 実測: 45行目に実在 ✓
- 「新規 pub 名 (target_predicate, ProbeWorld, ProbeOutcome, high_process_construct, HighProcessInit, CtorSeams, CtorOutcome) は BASE 全クレートに同名定義なし」→ 実測: grep 全件 0 ヒット ✓ 衝突なし
- 「2モジュール間の相互参照なし」→ 実測: 両方向とも 0 ヒット ✓
- 「テストは各 src モジュール内 #[cfg(test)] mod tests で super::* 完結」→ 実測: 両ファイルとも `use super::*;` のみ、crate:: 参照なし ✓ → クレート内テストモジュールとしてバイト同一配置、パス書き換え不要。
- 配置先 fo3_combat / 新規モジュール target_predicate, high_process_ctor は実在クレート・未使用名で両立 ✓ 分割集約の必要なし。

## 部分着地照合 (要素レベル)
### 0073a860 (HighProcess コンストラクタ)
- BASE ai_process::HighProcessState はレイアウト+アクセサのみの部分着地。下書き HighProcessInit のスカラ字段 96 件と要素突合:
  - 型完全一致 20 件 (2c0 f32, 2e4 i16, 2f0, 308, 328, 32c, 334, 344, 370, 3a4, 3a8, 3b4, 3b8, 3bc, 3c0, 3cc u32, 3dc u32, 408, 40c u32, 440)。
  - 表現差 25 件: BASE が bool 字段を u8、u32 字段を i32 で表現 (値水準では代入定数 0/-1/-2 等と両立するが型は不一致)。下書きの型が正典準拠。
  - BASE に名前付き字段が無い (pad 内/欠落) 51 件超: 0b4, 028, 268, 28c, 290, 294, 295, 298, 29c, 2a0-2dc 多数, 330, 338, 33c, 360, 374, 37c, 380, 39c, 3a0, 3ac, 3b0, 420 (=2 を代入、BASE では _pad_0x418 内) 等。下書き側にのみ存在。
  - **BASE Default の不足 (検証フェーズ申し送り)**: HighProcessState::default() は mem::zeroed の全ゼロ。正典初期化列 (f_334=20.0, f_420=2, f_32c=1.0, f_2a8=1.0, f_37c=1.0, f_3dc=1, f_0b4=-1, f_2e0=-2, f_2e4=-1, f_408=-1.0, f_438=-1.0, f_3d0=counter%12 + 書戻し counter+1, リスト確保順 254/25c/260/258/264, 乱数2回) を一切再現しない。MiddleHighProcessState::default() も同様に全ゼロ。
  - 結論: 下書きは 113 文全件を要素完全モデル化しており正。**下書きをバイト同一で独立モジュールとして配置**し、BASE 側への統合 (Default 是正・字段統合) は検証フェーズの申し送りとする。盲目マージ禁止に従い ai_process.rs は無改変。

### 0072b280 (対象述語)
- self.f_2e4 (i16) は BASE HighProcessState.field_0x2e4: i16 と型・オフセット一致 ✓
- self.f_13d (u8) は BASE に名前付き字段として**存在しない**: MiddleHighProcessState では _pad_0x13d [u8;7] の先頭バイト、HighProcessState の範囲外。→ self の実型は未確定。下書きの入力字段モデル (self_mode_word: i16 / self_sub_byte: u8) が現時点で正しく、実フィールド差し替えは検証フェーズ申し送り。

## 相互呼び出しの配線判断
- 両 VA とも正典呼び出しは全てシームとしてデータモデル化（既定）で書かれており、実コードで入力が保持された呼び出し可能なシームは BASE に実在しない (0072b280 の self 実型未確定、0073a860 の乱数/確保/カウンタはグローバル実体の接続先未確定)。→ **配線なし (データモデル化のまま)**。書き換えは捏造になるため行わない。判断根拠は上記の通り個別記録済み。

## 禁止識別子 grep
- 配置前 (下書き): FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ → 0 件 ✓

## 配置 (完了)
- 配置先: crates/fo3_combat/src/target_predicate.rs (0072b280, 281行), crates/fo3_combat/src/high_process_ctor.rs (0073a860, 387行)。PLACEMENT 指定通り fo3_combat の新規モジュールとして分割配置 (集約不要)。
- バイト同一検証: cmp 一致、sha256 target_predicate=270a74c2c729679ad9cb72bafa32dac239084b21c27fcd3f514c0efc6d06cc9c / high_process_ctor=529f342d0579a79b2c35708eb68ab0d5e7ba857950747a07870bbcabc5f7986d (スクラッチと一致)。
- パス書き換え: なし (両ファイルとも crate:: 参照なし、テストは super::* 完結のためバイト同一のまま)。lib.rs モジュール登録のみが調整。
- 禁止識別子 grep 配置後: 新規2ファイル 0 件 ✓ (BASE 既存 lib.rs の doc コメント内の FUN_ 言及は従来由来で対象外・開示のみ)。
- コミット (flock テスト前にローカルコミット済み、push なし):
  - 配置コミット 63dbf27 (2ファイル バイト同一配置)
  - 調整コミット 88a6eb6 (lib.rs に pub mod high_process_ctor; / pub mod target_predicate; 登録)

## テスト (完了)
- 試行回数: 1回で成功 (失敗試行なし)。ログ: ~/workspace/openfallout3/S2-REATK-B1-27-test.log (flock 要求 2026-12-06T19:32:53Z / 取得 同秒 / 解放 19:33:25Z)。
- 方式: flock -w 1800 ~/workspace/.cargo-build.lock 内で PATH export (1.99.1) + CARGO_BUILD_JOBS=2 + 私有 CARGO_TARGET_DIR=.target-fin-b127 (使用後削除)。cargo check --offline -p fo3_combat → exit 0。cargo test --offline -p fo3_combat → exit 0。
- Cargo.lock: 新規クローンに無く、オフライン解決は yanked pin-project-lite 0.2.17 に当たらず自己生成で成功 (兄弟ロックコピー不要)。生成された Cargo.lock は使用後削除済み。
- 結果 fo3_combat: ユニット 162 passed / 0 failed、統合 tests/golden_real_data 3 passed / 0 failed、doc 0。**自レーン分: 13 passed / 0 failed** (target_predicate 8 + high_process_ctor 5、全 ok — スクラッチ側 13/0 と一致)。hk_string_ptr の失敗なし。残り 149 件は BASE 既存分で全通過 (回帰なし)。

## 申し送り事項 (検証フェーズ)
1. **BASE Default の不足 (0073a860)**: ai_process::HighProcessState / MiddleHighProcessState の Default (mem::zeroed 全ゼロ) は正典コンストラクタ初期化列 (f_334=20.0, f_420=2, f_32c=1.0, f_2a8=1.0, f_37c=1.0, f_3dc=1, f_0b4=-1, f_2e0=-2, f_2e4=-1, f_408=-1.0, f_438=-1.0, f_3d0=counter%12・書戻し counter+1 wrapping, リスト確保順 254/25c/260/258/264, 乱数範囲2回) を再現しない。統合時は本下書き high_process_ctor を正として Default 是正/字段統合すること。BASE に名前付き字段が無い下書き字段 51 件超 (420 含む) と、bool→u8 / u32→i32 の表現差 25 件も要素レベルで要照合。
2. **0072b280 の self 実型未確定**: f_2e4 (i16) は HighProcessState.field_0x2e4 と一致するが、f_13d (u8) は BASE の名前付き字段に無く MiddleHighProcessState の _pad_0x13d 先頭バイトに相当。self 実型の確定と実フィールド差し替えは検証フェーズ。
3. **シーム接続**: 両 VA のシーム (関係チェック/レコード取得/モード取得/スケール値/乱数範囲/リスト確保/グローバルカウンタ/初期位置定数ほか) はデータモデル化（既定）のまま未接続。接続工程は検証フェーズ。
4. **UB 記録 1件 (一致対象外・記録のみ)**: 0072b280 でレコード取得の2回目だけが null を返す場合、正典は null 参照 (未定義動作) となる。MAPPING の前提通り本下書きは2回とも同値を前提とし、このケースは 100% 一致対象外として記録のみ (オーナー決定 2026-12-05 の UB 扱いに従う)。モード取得の2回目相違も同種の前提でモデル化済み。

## 状態
完了。ローカルコミットのみ (push なし)、PC 未接触、鍵・認証情報未接触。統合クローンは clean。
