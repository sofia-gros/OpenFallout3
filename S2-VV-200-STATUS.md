# S2-VV-200 STATUS — 004e1370 (f3blk_004e0000_o2.cpp)

- 開始〜完了: 2026-12-08。対象: 巨大本文行 004e1370、正典本文 787 行。台帳フリップなし、PC 未接触、下書きツリー無編集。
- バイナリ md5: cca1519163124089e768cfe336c416a5 を work/p3/Fallout3.exe で自ら確認（一致）。
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp の @f3 0x004e1370 区間 = ファイル行 50133–50919（787 行、自ら切り出し・計数。次マーカー 50920 = 0x004edf90）。同一区間内のプリアンブル（Ptr 代入意味論 dec旧→格納→inc新・同値時 no-op、Map 走査ヘルパ、List 走査）も読了。
- バイナリ裏付け（objdump）: 冒頭ガードで Get3D 仮想呼出 (vtable+0x1d0) が2回評価、base (+0x1c) を 0x1071658/0x1071654 と比較、Parent (+0x18) を 0x004d9410 結果と比較。enabled 判定は 0x432b00 → 0x40d980 → 型 switch ((type-42) u<=0x27 のジャンプテーブル)。VisitMap 構築は push 0 / push 0x25(=37) → ctor(37,false)。linked 段の try 呼出 0x4e0e30 の最終引数は push 0 (false 固定)。正典とバイナリの食い違いなし。
- 下書き所在（実在確認済み）: vm-drafts/reatk-b1-e0000f/crates/fo3_gamebryo_core/src/reatk_b1_e0000f/m05.rs::attach_3d（185 行）＋ tests/reatk_b1_e0000f_t05.rs。

## 照合結果: 差異 3 件（全て修正済み）。後継コピー = vv-200/crate（差分は m05.rs と t05.rs の2ファイルのみ）

- D1 (n フラグの意味論): 正典では n は try 被呼出 (0x4e0e30) が毎回書き込む out 引数で、plane/fallback 段は最終値でゲートされる。下書きは n_flag を事前設定入力とし try_attach が一切書かなかった → try が失敗しつつ n=true を書いた場合に下書きは plane 段へ進んでしまう。修正: n_results キューを追加し try_attach が毎回 n_flag へ書き戻す。
- D2 (プレイヤー時の作業オブジェクト差し替え欠落): 正典は ref がプレイヤー大域 (0x107a104) のとき作業オブジェクトを FUN_0076ff90 の結果へ差し替えてから linked/map の try へ渡す。下書きは is_player フィールドを持つが未使用で差し替えが存在しなかった。修正: enabled||force ブロック冒頭（visited 構築・linked 段より前）で object_from_player イベントを発行。
- D3 (2平面ヒット時の親デタッチのガード欠落): 正典はグラフ除去 (FUN_00ab46c0) は無条件だが、親デタッチ／ロード時の null デタッチ呼出は Parent() 非 null のときだけ。下書きは has_parent 入力がなく単一イベントに畳んでいた。修正: has_parent 入力を追加し、graph_detach_3d の後に has_parent のときだけ parent_detach（ロード時は detach_ref_null）を発行。

## 一致を確認した主要要素（修正なし）
- 冒頭2段ガード、enabled の除外型 {42,43,44,45,51,81} と短絡順序、linked 段の false 候補=試行前マーク／true 候補=試行後マークの非対称、リンク走査が成功後も継続し最後の try 結果が残る点、linked try の最終引数 false 固定 vs map try の skip 伝播、map 段の !enabled&&force&&!scene スキップ・owner 一致分岐・非 scene のキュー＋グラフ除去で success を立てない点、平面選択が「ちょうど1つ」条件で2つ以上は p 分岐かつ success 無条件 true、fallback の actor/非 actor 既定ノード差とロード時の切替、末尾 extra 除去の条件。
- 抽象として許容し hold にしないもの: getter/述語の snapshot 化（Get3D/Base/Parent/IsSceneNode/IsActor/末尾の linked 再読）はモデル内で値を変える副作用経路がなく不変。Ptr の参照カウント増減と VisitMap(37) の構築自体は下書きのイベントモデル全体で表現対象外（37 はバイナリで裏付け済み、容量は結果に影響しない）。

## テスト実測（flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み）
- 修正形: cargo test -p fo3_gamebryo_core --test reatk_b1_e0000f_t05 → 20 passed / 0 failed（実ログで計数。既存16件＋新規4件、two_containing_planes は期待値を新仕様へ更新）。
- mutant（スクラッチコピーのみ、各差異を旧形へ戻す）: D1 戻し → try_setting_n_flag_suppresses_plane_and_fallback のみ FAILED (19 passed/1 failed)。D2 戻し → player_reference_substitutes_working_object のみ FAILED (19/1)。D3 戻し → p_branch_without_parent_skips_parent_detach のみ FAILED (19/1)。いずれも弁別性あり。
- hold: なし。再照合は別 RA レーン担当。
