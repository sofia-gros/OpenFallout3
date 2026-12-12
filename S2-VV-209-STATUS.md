# S2-VV-209 STATUS — 修正レーン 004e1370 (RA-203 差異 R1〜R7)

- 開始: 2026-12-08 16:18 JST。実装者 VV-209 ≠ 判定者 RA-203。台帳フリップなし、PC未接触、鍵素材未接触。作業は事前承認済み (2026-11-26)。
- バイナリ md5 自ら確認: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) — 一致。
- 正典: f3blk_004e0000_o2.cpp 行 50133–50919 (787行)。vv-200 scratch 写しで本文確認。
- バイナリ裏付け (自ら objdump): p分岐 Parent 再読 0x4e18b6 (+0x18 読→0x4d9410 比較)、IsActor 二重呼出 0x4e18ca/0x4e18de、内側 else 0x4e1925 (loading 再呼出→既定 actor ノード attach / detach 経路)、グラフ除去 0x4e18f3 の後 Parent 再読 0x4e18f8、fallback IsActor 別呼出 0x4e1952、末尾 VisitMap 破棄 0x4e19da→object Ptr 破棄 0x4e19eb→末尾 extra 再読 0x4e19f5 の順序。正典本文と一致。
- 手法: vv-200 の m05.rs / t05.rs を読み取りのみ。後継は ~/workspace/openfallout3/vv-209/crate に自前で書き起こし (単独クレート、workspace 依存なし)。
- 段階: [x] 基礎確認 [x] 実装 [x] テスト実測 [x] mutant 確認 [x] 最終報告
- 実装: vv-209/crate (単独クレート vv209_attach3d、src/m05.rs + tests/t05.rs を自前で書き起こし)。R1 visited 状態連携 (HashSet、mark で更新し map ゲートが参照)。R2 Parent 再読2点 (parent_at_p / parent_after_remove 入力、正典の短絡順序どおり)。R3 IsActor 呼出ごと評価 (結果キュー)＋内側 else 復元 (2回目 true→actor 既定ノード attach/detach)。R4 末尾は再読値 (tail_extra / tail_linked_reread) で判定。R5 pending_register→task_queue→graph_remove_3d の順で呼出列復元。R6 参照カウントモデル化: map 反復ごとの一時 Ptr 減算→0 で destroy_node、末尾前に visitmap_destroy→(refs 0 で) object_destroy の順。hold なし。R7 n 書戻し無条件化 (枯渇時 false)。補足: try イベントに obj:<識別子> を符号化 (プレイヤー差替後は player_object)。
- テスト実測 (実ログ vv-209/test-final.log): 修正形 **27 passed / 0 failed** (t05 全27件。VV-200 の「20件」は旧テスト数で、後継では旧20件相当＋新規7件=27件に確定)。実行は flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後 target 削除済み。
- mutant 確認 (実ログ vv-209/mutant.log): R1/R2a/R2b/R3/R4/R5/R6/R7/obj符号化 の9 mutant 全てで対象テストのみ FAILED (各 0 passed; 1 failed; 26 filtered out)。復元後に再実行し 27 passed を再確認、mutant 残滓なし (grep=0)。
- 再照合は別 RA レーン担当。本レーンでは台帳フリップなし。
