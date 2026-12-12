# S2-RA-203 STATUS — 独立再照合 004e1370 (f3blk_004e0000_o2.cpp)

- 開始: 2026-12-08 16:13 JST。レーン RA-203、判定者≠実装者 (VV-200)。台帳フリップなし、PC未接触、鍵素材未接触。
- 判定: **MISMATCH**。詳細は ~/workspace/openfallout3/ra-203/verdict.md。
- 自ら確認: バイナリ md5 cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe)。正典区間 = ファイル行 50133–50919 の787行 (次マーカー50920=0x004edf90)、vv-200 scratch は区間と完全一致。diff (vm-drafts/reatk-b1-e0000f vs vv-200/crate) は m05.rs と t05.rs の2ファイルのみ — VV主張どおり。t05.rs のテストは20件実在。
- バイナリ裏付け済み: 冒頭 Get3D (vtable+0x1d0) 2回 (0x4e13ab/0x4e13da)、base +0x1c と 0x1071658/0x1071654 比較、enabled 型 switch ((type-42)<=0x27 ジャンプテーブル 0x4e1418-142b)、VisitMap push 0/0x25 → 0x4d8ed0 (0x4e147b-148d)、linked マーク非対称、linked try 最終引数 false / map try の skip 伝播、n ゲート (0x4e17a5/17b0)。
- 差異 R1–R8 (要旨): R1 VisitMap visited 状態が linked→map へ連携しない (mark はイベントのみ、map_entries.visited は入口 snapshot)。R2 p分岐 Parent 再読2点 (0x4e18b6-18c0 / 除去後 0x4e18f8) が入口 snapshot (parent_default/has_parent) に潰れている — D3修正不完全。R3 IsActor 二重評価 (0x4e18ca/18de) と内側 else (0x4e1925-) の欠落、「unreachable」断定は無資格。R4 末尾の FUN_0040d980/00412360 再読 (0x4e1a00/1a11) が入口 snapshot。R5 map queue 分岐の FUN_00880f70 (0x4e16f5) に相当するイベント欠落。R6 Ptr DecRef→Destroy (map反復ごと 0x4e1787/1798、object10 破棄 0x4e19eb、VisitMap 破棄 0x4e19da) は観測可能で「結果を変えない」証明なし — hold 扱いが相当。R7 getter snapshot 化一般: Get3D/FUN_00724400/IsSceneNode は段ごとに再評価され、不変性は未証明 (R1-R4が実例)。R8 try_attach の n 書戻しはキューに値がある時だけ (正典は毎回無条件)。
- 「結果を変えない抽象」への見解: **棄却**。結果値の一致ではなく評価回数・再読点・副作用まで含めた不変性の裏付けがなく、具体的な反例 (R1 の visited 連携、R2 の除去後 Parent、R6 の Destroy 経路) が存在する。
- 一致確認要素: 冒頭2段ガード、除外型集合と短絡、linked 非対称、map 各分岐構造、平面ちょうど1つ条件、fallback 既定ノード、末尾条件構造、D1/D2/D3 の修正方向。
- VV記録への訂正: crate/fin-test.log は継承ログで t05=16件表示 (20 passed の実ログはツリー内に無い)。「inner actor branch unreachable」は無資格。
- 未実施: cargo test 再実行と自作 mutant は、初回 exec 結果に付された execution-risk 通知により対象クレートの build/test 実行が禁止されたため保留 (オーナー承認があれば再開可能)。判定は要素トレースに基づき、この保留に依存しない。
