# S2-REATK-B1-28-FIN STATUS (統合担当)

対象: B1-28、1行ファイル4件・全4 VA
- 00a7e7f0 (f3iso_00a7e7f0_od 由来) → gjk.rs + vec4.rs
- 00b9be60 (f3blk_00b80000_o2_2 由来) → inflate.rs + inflate_run.rs + inflate_modes.rs + inflate_modes2.rs + fixed_tables.rs
- 00b1e2f0 (blk_00b80000_od_o2_nood_variant 由来) → frustum.rs
- 004db3e0 (f3blk_004c0000_o2_2 由来) → localmap.rs
named_holds: 空（実測: ヘッダのみ）

## 着手時実測
- 統合クローン vm-drafts/reatk-b1-singletons: HEAD da77641、ブランチ reatk-b1-singletons、clean、identity sofia-gros <sofiagros4@gmail.com> 設定済み（実測確認済み）
- スクラッチ側テスト: test2.log で 16 passed / 0 failed（test1.log は途中経過 13 passed / 3 failed、最終は test2）

## PLACEMENT 主張の grep 実測照合
- 主張「src モジュールは crate:: 内部参照のみ」: 実測一致。src 内 use は全て crate::（gjk→vec4、inflate 系相互、inflate_modes/modes2→inflate/inflate_run）。外部クレート参照なし。
- 主張「tests は b1_singletons:: パス」: 実測一致（tests.rs 先頭5行 + 本体内の完全修飾2箇所）。
- 主張「対象4関数間の相互呼び出しはデータモデル化のみ」: 実測一致。各関数はシーム trait（SupportSeams / FrustumSeams / InflateSeams / MapSeams）経由で、4 VA 間の実コード呼び出しは存在しない。
- 配置先クレートの同名モジュール衝突: なし（fo3_physics/fo3_vfs/fo3_render の src を実測）。

## 相互呼び出しの配線判断
- 全4 VA ともデータモデル化（シーム trait）で書かれており、実コードで入力が保持された呼び出し可能なシームは実在しない → 配線なし（書き換えは捏造になるため）。根拠: PLACEMENT の "No real seam wiring possible classification" 記録 + 上記 grep 実測。

## 禁止識別子 grep（配置前）
- スクラッチ src + tests: FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = 0 件（実測）

## 配置結果（コミット前記録→確定）
- 配置コミット: e7541f0（src 9ファイル バイト同一、cmp 全件 OK、gjk.rs sha256 一致確認）
  - fo3_physics/src: gjk.rs, vec4.rs, frustum.rs + lib.rs 登録
  - fo3_vfs/src: inflate.rs, inflate_run.rs, inflate_modes.rs, inflate_modes2.rs, fixed_tables.rs + lib.rs 登録
  - fo3_render/src: localmap.rs + lib.rs 登録
- 調整コミット: 76a36d7（tests 分割 + use パス書き換え）
  - tests/tests.rs をセクション単位で3ファイルに分割（各クレート tests/b1_28_singletons.rs）。セクション連結が原文とバイト一致することをスクリプトで検証済み。書き換えは use 行のクレート名プレフィックスと inflate セクション内の完全修飾パス2箇所のみ。
- 禁止識別子 grep（配置後・配置ファイル対象）: 0 件。
- 配置ファイルは全て400行以下（最大 inflate_run.rs 387行）でリポジトリ規範（AGENTS.md 400行上限）に適合。

## テスト試行記録
- 試行1: flock 取得 2026-12-06 19:50:11 UTC（要求と同時刻）。check -p fo3_physics 成功（warnings のみ、50.79s）。test -p fo3_physics 実行中にサービス再起動で中断（失敗理由: 実行基盤の再起動、コード起因ではない）。Cargo.lock は cargo が自動生成（yanked pin-project-lite には当たらなかった）。
- 試行2: flock 要求/取得 2026-12-06 19:51:47 UTC、完了 19:54:55 UTC。3クレートとも check 成功。
  - fo3_physics: test 全体 50 passed / 0 failed。自レーン分 (b1_28_singletons) = 7 passed / 0 failed（GJK 4 + frustum 3）。
  - fo3_vfs: 自レーン分 (b1_28_singletons) = 7 passed / 0 failed（inflate 6 + fixed_tables 1）。既存 dump_dialog_menu.rs が 4 passed / 3 failed — BASE 由来の既存失敗（Windows 実機パス A:\SteamLibrary\... を直書きし本 VM に存在しないため panic。配置変更とは無関係、BASE コミット da77641 から未変更）。記録のみ、直さない。
  - fo3_render: test 全体 75 passed / 0 failed / 1 ignored。自レーン分 (b1_28_singletons) = 2 passed / 0 failed（localmap 2）。
  - 自レーン合計: 16 passed / 0 failed（スクラッチ側 16/16 と一致）。
  - hk_string_ptr の失敗: 出現なし。
- 後処理: 私有 CARGO_TARGET_DIR (.fin-target) と cargo 自動生成 Cargo.lock を削除。git status clean。push なし（ローカルコミットのみ）。

## 申し送り事項
- GJK 支持写像シーム群: SupportSeams（support_for_direction / commit_support / support_along / triangle_weights / fallback_direction / triangle_constant）はデータモデル化のまま。実シーム配線は支持写像の実コードが保持された形で現れた時点で行う。
- inflate シーム: InflateSeams の build_table（表構築）/ crc32 / adler32 / fast_path はデータモデル化のまま。特に build_table の動的成功パスは下書きテストでも未踏（テスト側 double は常に Err(1) を返す）。
- 0x2000 の CRC 条件の癖: ゲーム変種では CHECK と inf_leave が check = 0 を代入しペイロード checksum を蓄積しない（canon 行 `strm->adler = state->check = 0L;`）。将来の実配線時にこの癖を落とさないこと。

## 配置方針
- src 9ファイルは PLACEMENT 指定どおり3クレートへバイト同一配置（コミット1）。
- tests/tests.rs は3クレート混在の単一ファイルのため、セクション単位で3ファイルに分割し use 行（および本体内の完全修飾パス2箇所）を各クレート名へ書き換える（調整コミットとして分離・開示）。テスト本体のコードはバイト同一を維持する。
