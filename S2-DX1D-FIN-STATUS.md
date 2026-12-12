# S2-DX1D-FIN STATUS — DX1D 下書き6件の FIN 統合

役割: 統合レーン（ビルド／統合担当）。事前承認: オーナー指示 2026-11-26／2026-12-06 により git／ビルド／テスト実行は事前承認済み。リスク通知で停止しない。

## クローン検証（着手時）
- 統合先: ~/workspace/openfallout3/vm-drafts/dx1d
- HEAD = da77641cf698fe9289a6333d83c8ab726a6182ca（想定 da77641 と一致）
- ブランチ = dx1d、git status クリーン、identity = sofia-gros <sofiagros4@gmail.com>（想定通り）
- 配置先クレート crates/fo3_gamebryo_core は BASE に実在（自分でも確認済み）。ただし process_* ファイルは存在しない（DX1/DX1B/DX1C 着地分は各専用クローンのみで BASE には無いことを実測確認）。

## PLACEMENT 独立検証（grep 実測、配置前）
- 全モジュールが crate::model の Obj/Seam/seam_call を使用: 実測一致。ただし PLACEMENT の「全モジュールが vdispatch を使用」は実測と相違: k5_follow は vdispatch を import も使用もしていない（seam_call のみ、grep 0件）。実測を優先して開示（配置への影響なし）。
- tagged 使用: k4 のみ 0件、その他 k1/k2/k3/k5/k6 は使用あり — PLACEMENT と一致。
- drafted 関数同士の直接参照: src 本体の `crate::k` は 0件 — PLACEMENT と一致。
- crate::layout 参照はテスト内のみ（k1/k4/k5 は同一ファイル内 #[cfg(test)]、k2/k3/k6 は分離テストファイル内、layout_tests 内）— PLACEMENT と一致。
- 行集合の正本 drafted.tsv = 6件（00732110/k1_say, 0073f910/k2_use, 0072c840/k3_once, 0072c520/k4_activate, 00732bf0/k5_follow, 007337d0/k6_follow_target）。

## 配置方針（先例 DX1B-FIN／DX1C-FIN-RET と同一扱い）
- PLACEMENT は model/layout/tagged を「再配置不要」とするが、それは統合ツリーに DX1 着地分がある前提。本クローン（BASE 由来）には存在しないため、課題指示どおり共有ファイルも DX1D 配置分として一緒に配置する。先行クローン分との重複は統合ツリー／ステージング側で解消される事項として開示する。
- ファイル名は先例の命名に統一: model.rs→process_model.rs、layout.rs→process_vtable_layout.rs、tagged.rs→process_named_seams.rs、layout_tests.rs→process_layout_tests.rs、k1_say.rs→process_say.rs、k2_use.rs→process_use_package.rs、k2_use_tests.rs→process_use_package_tests.rs、k3_once.rs→process_once_package.rs、k3_once_tests.rs→process_once_package_tests.rs、k4_activate.rs→process_activate.rs、k5_follow.rs→process_follow.rs、k6_follow_target.rs→process_follow_target.rs、k6_follow_target_tests.rs→process_follow_target_tests.rs。
- 分割はファイル単位でクリーン（モジュール間直接参照 0件、共有シームは process_model/process_named_seams に集約）なため、PLACEMENT 通り fo3_gamebryo_core 1クレートへ配置する（追加の集約は不要）。
- 相互呼び出しは「データモデル化（既定）」のまま配線しない。実コードで呼び出し可能なシームは存在しない（drafted 同士の参照 0件を実測）ため、捏造配線は行わず、そのまま配置し検証フェーズへ申し送る。

## 配置結果
- 配置ファイル 13件、全件 sha256／cmp でスクラッチとバイト同一を検証済み（詳細は最終報告）。全ファイル 400行以下（最大 369行）。
- 禁止識別子 grep（FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_、コード＋コメント）: 配置ファイル 13件で 0件。BASE 既存コードは範囲外（未走査、開示のみ）。

## マーカー
- [x] 配置前検証完了
- [x] 配置（バイト同一コピー＋検証）
- [x] 配置コミット: 636a3ed（DX1D: place process drafts, 14 files, lib.rs 登録含む）
- [x] 調整コミット: 2d7247c（パス書き換え 26行／12ファイル、use 行のみ。crate::model→crate::process_model、crate::layout→crate::process_vtable_layout、crate::tagged→crate::process_named_seams、crate::k2_use→crate::process_use_package、crate::k3_once→crate::process_once_package、crate::k6_follow_target→crate::process_follow_target。分離テストモジュールと同一ファイル内 #[cfg(test)] の use 行を含む——配置先モジュール名で解決するために必須、先行先例と同扱い）
- [x] コミット前マーカー: ここまでテスト未実行。テストは両コミット完了後にのみ実行する。
- [x] テスト: 試行1回で成功（下記）

## テスト結果（試行1回のみ、失敗試行なし）
- 実行: flock -w 1800 ~/workspace/.cargo-build.lock を1回取得（requested 2026-12-06T21:48:13+00:00 / acquired 同時刻 / released 21:49:15+00:00、ログ vm-drafts/dx1d-fin-flock.log）。PATH は /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin を flock 内で固定、CARGO_BUILD_JOBS=2、私有 CARGO_TARGET_DIR=.dx1d-target（使用後削除済み）。
- `cargo check --offline --tests -p fo3_gamebryo_core` → CHECK_EXIT=0
- `cargo test --offline -p fo3_gamebryo_core` → TEST_EXIT=0、**1044 passed / 0 failed**（lib tests）。うち DX1D 新規31件（process_* テスト名で実測31件、全 ok）がスクラッチ側31件と一致。ログ: vm-drafts/dx1d-fin-test.log、実行スクリプト: vm-drafts/dx1d-fin-run.sh。
- Cargo.lock: yanked pin-project-lite には当たらなかったため兄弟クローン Cargo.lock の一時コピーは不要だった（フォールバック未発動）。cargo が生成した Cargo.lock は使用後削除し、クローンはクリーン（git status 空）に戻した。
- hk_string_ptr: 本クレートのテストログに該当テスト名は存在せず、失敗も 0件のため記録のみ（修正なし）。

## 申し送り（継承・検証フェーズへ）
- タグシーム50件（MAPPING §3、タグ1〜50）: 呼び先が名前のみ同定のシーム。検証フェーズで個別確認のこと。
- UB／保持事項（いずれも正典どおり保持、再現対象外・到達不能の記録）: 00732bf0 の package null 参照 UB、0072c520 の到達不能分岐（request 枝内 !reference 検査）、007337d0 の Disabled 内側検査の到達条件（Deleted 経由でのみ到達）、0073f910 の到達不能分岐（selected >= length）。
- named_holds 2件（00737460、00734b00）は本配置の対象外で DX1E の対象。
- 相互呼び出しは「データモデル化（既定）」のまま未配線（drafted 同士の直接参照は実測0件で、呼び出し可能なシームは実在しない）。配線が必要なら検証フェーズで個別に判断すること（本統合では捏造配線なし）。
- 共有ファイル（process_model／process_vtable_layout／process_named_seams／process_layout_tests）は DX1／DX1B／DX1C の各専用クローンにも同一内容（パス書き換え後の形で）存在する。統合ツリー／ステージング側で重複解消が必要（本クローンでは BASE に無いため配置した）。
- PLACEMENT の「全モジュールが vdispatch を使用」は実測と相違（k5_follow=process_follow は vdispatch 不使用）。実測優先で開示済み、配置への影響なし。

## 最終状態
- ブランチ dx1d、HEAD = 2d7247c（調整コミット）← 636a3ed（配置コミット）← da77641（BASE）。ワーキングツリー クリーン。プッシュはしていない（ローカルコミットのみ）。
