# S2-DX1-FIN STATUS (統合レーン: ビルド/統合担当)

## 着手検証
- 統合先クローン ~/workspace/openfallout3/vm-drafts/dx1: HEAD=da77641cf698fe9289a6333d83c8ab726a6182ca (想定 da77641 と一致), ブランチ dx1, git status クリーン。
- 配置先クレート crates/fo3_gamebryo_core はクローン内に実在を確認。
- drafted.tsv = 71件 (+ヘッダ), named_holds.tsv = 32件 (+ヘッダ, 本配置対象外=次群 DX1B)。

## PLACEMENT 独立検証 (grep 実測)
- 全モジュールが crate::model を使用: 実測一致 (g1-g9, layout)。
- layout.rs が crate::model::VtableLayout を使用: 一致。
- g9_complex.rs が crate::g7_lists::Arena を使用: 一致 (型参照のみ, 関数呼び出しなし)。
- **g8_complex.rs も crate::g7_lists::Arena を参照するという PLACEMENT の主張は実測と相違**: g8_complex.rs に Arena / g7_lists 参照は 0件。実測を優先して記録する (配置への影響なし)。
- drafted 関数の相互呼び出しは「データモデル化（既定）」のまま配線しない (PLACEMENT/MAPPING 注記を継承)。実コードで呼び出し可能なシームの新規配線は行わない。
- 配置形態: PLACEMENT の分割は単一クレート fo3_gamebryo_core 内のファイル分割であり、ファイル単位でクリーンなため集約は行わず PLACEMENT 通りに配置する。

## D1 着地分との関係
- **vtable_layout.rs / task_data_slots.rs は本クローンの fo3_gamebryo_core/src に存在しない** (src 全件およびクレート全体を走査して 0件)。BASE da77641 時点で D1 着地分はこのツリーに含まれていないため、DX1 の layout.rs (= process_vtable_layout.rs) との重複・衝突は発生しない。開示事項として記録する。

## FIN 照合: 007399d0 pending バイト位置
- scratch (g2_refs.rs) の主張: current=0x3f0, saved=0x3e8, pending byte=0x3f8。
- 配置時の実コード確認: 正典ボディ body_007399d0.cpp の Owner 構造体宣言を機械的に数えた (先頭 Table* を 0x0 とし unsigned=4バイト, bool=1バイトで順に加算; unkNNN 名と計算オフセットは全件一致)。
  - 結果: saved=0x3e8 (scratch と一致), **current=0x3f8 (scratch の 0x3f0 と相違)**, **pending=0x404 (scratch の 0x3f8 と相違)**。
  - すなわち pending=0x3f8 は構造体宣言順序の機械導出では確認できず、導出値は 0x404 であった。
- 対応: バイト同一配置の原則によりコードは変更しない。本件は検証フェーズへの申し送りとする (下記「申し送り」参照)。

## 命名 grep (配置前, scratch src 全件)
- 禁止識別子 FUN_/DAT_/Cls_/GlobalObjectO2 および小文字 fun_/dat_: **0件**。

## マーカー
- [x] 配置前検証完了
- [x] 配置: 12ファイルを PLACEMENT の新名でバイト同一コピー (cmp 全件一致, sha256 先頭16桁はコミット df1a6d1 時点で検証)
  - model.rs→process_model.rs, layout.rs→process_vtable_layout.rs, g1_dispatch.rs→process_dispatch_a.rs, g2_refs.rs→process_refs.rs, g3_actor.rs→process_actor.rs, g4_save.rs→process_save.rs, g5_cache.rs→process_cache.rs, g6_misc.rs→process_serialize.rs, g7_lists.rs→process_lists.rs, g8_complex.rs→process_decisions_a.rs, g9_complex.rs→process_decisions_b.rs, layout_tests.rs→process_layout_tests.rs
  - 配置コミット: df1a6d1
- [x] コミット前 (調整コミット): f62d2ba
  - lib.rs 末尾へ pub mod process_* 11件 + #[cfg(test)] mod process_layout_tests; を追加
  - パス書き換え (配置コミットと分離して実施, 全件開示): crate::model→crate::process_model (全ファイル), crate::g7_lists→crate::process_lists (process_decisions_b.rs の型参照+テスト内), layout_tests の use crate::layout::*→crate::process_vtable_layout::*, g1 内テストの use crate::layout;→use crate::process_vtable_layout as layout; (layout::BASE_PROCESS 参照を維持するため as 別名)
  - 相互呼び出しの配線は行っていない (データモデル化（既定）のまま)
- [x] テスト (試行1回で成功)
  - flock 1回取得 (要求 2026-12-06T21:20:02Z / 取得同秒 / 解放 21:21:09Z, ログ: vm-drafts/dx1-fin-flock.log) の中で cargo check --offline --tests -p fo3_gamebryo_core → CHECK_EXIT=0, cargo test --offline -p fo3_gamebryo_core → TEST_EXIT=0
  - 結果: **1050 passed / 0 failed** (うち DX1 配置分 process_* テスト 37件が ok = scratch 側 37件と一致)。ログ: vm-drafts/dx1-fin-test.log
  - Cargo.lock: 新規クローンに無かったがオフライン解決は成功し yanked pin-project-lite には当たらなかったため、兄弟クローンの lock コピーは不要だった。cargo が生成した Cargo.lock と私有 CARGO_TARGET_DIR (.dx1-target) は使用後削除し、クローンはクリーンな状態に戻した。
  - hk_string_ptr の失敗: なし (失敗 0件のため該当なし)。

## 命名 grep (配置後, 配置ファイル全件)
- process_*.rs + lib.rs 追加行について禁止識別子 (FUN_/DAT_/Cls_/GlobalObjectO2, 小文字 fun_/dat_ 含む): **0件**。
- 参考: BASE 既存ファイル側も同識別子は 0ファイル (レガシー混入なし)。

## 申し送り (検証フェーズ / 次群へ)
1. **FIN 照合結果 (007399d0)**: pending バイト位置 0x3f8 は構造体宣言順序の機械導出では確認できなかった。body_007399d0.cpp の Owner 宣言の機械カウントでは saved=0x3e8 (一致), current=0x3f8, pending=0x404。配置コード (process_refs.rs の reset_current_via_table_apply) は scratch のまま (current=0x3f0, pending=0x3f8) で変更していない。検証フェーズで要再照合。
2. シーム分離事項 (MAPPING 継承): 相手オブジェクトの vtable が Process 系でないディスパッチと未同定の非仮想メンバーは target 0 の named seam のまま。実コードで呼び出し可能なシームが無いものの配線は行っていない (データモデル化（既定）)。
3. PLACEMENT の g8_complex Arena 参照の主張は実測 0件だった (上記開示済み)。
4. D1 着地分 (vtable_layout.rs / task_data_slots.rs) は BASE da77641 に未着地のため未照合。D1 が着地したツリーでは process_vtable_layout.rs との重複・補完の再確認が必要。
5. named_holds.tsv 32件は次群 DX1B の対象 (本配置の対象外)。

## コミット
- 配置: df1a6d1
- 調整 (lib.rs 登録 + パス書き換え): f62d2ba
- HEAD: f62d2ba, ブランチ dx1, ワークツリークリーン
