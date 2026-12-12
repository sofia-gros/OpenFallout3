# S2-NEXTWAVE-B036-DRAFT STATUS
更新: 2026-12-06 13:45 JST 開始（VM側のみ、PC接続なし）

- scratch: step2-scratch-nextwave-b036/ rows.json / traces.txt / byfile/*.txt 抽出完了
- 対象: typefamily.tsv bundle=B036 の ledger:line 集合 72行（typefamily側を正、B019方式）
- GEN-CLEAR除外: 0行（本バンドル全行 family=HAND、held欄も空）
- 内訳: 各9行×8ファイル
  - src/gamebryo2.2/corelibs/niparticle/nipsysspawnmodifier.cpp (G073:13,14,15,16,17,18,20,21,92)
  - src/gamebryo2.2/corelibs/nisystem/nifile_iso_variant.cpp (G074:31-39)
  - src/havok/animation/animation/rig/hkaskeletonutils.cpp (G082:2-10)
  - src/havok/common/base/math/matrix/hkmatrix3.cpp (G091:3,4,10,11,13,16,18,19,21)
  - src/havok/physics/collide/agent/compoundagent/shapecollection/hkpshapecollectionagent.cpp (G170:4-12)
  - src/havok/physics/collide/agent/convexagent/gjk/hkpgskbaseagent.cpp (G174:3-8,26,27,28)
  - src/havok/physics/collide/agent/convexagent/gjk/hkpgskfagent.cpp (G174:12,13,14,15,17,18,29,30,31)
  - src/havok/physics/collide/agent3/machine/1n/hkpagent1nmachine.cpp (G194:2-9,17)
- clone: vm-drafts/b036 branch nextwave-b036-draft HEAD da77641、git identity設定済み
- 状態: トレース精読中（検証は後段、本レーンはPASS自己認証しない）
- 14:00 実装8モジュール着地（gamebryo_core: b036_spawn/b036_nifile、physics: b036_skeleton/b036_matrix3/b036_shapecollection/b036_gskbase/b036_gskf/b036_agent1n）、lib.rs登録済み。G174:3（自己再帰する破棄ディスパッチャ）は未定義動作として保留予定。その他は中核計算＋名前つきシームで着地。cargo test 実行へ。
- 完了: コミット 05d8870（branch nextwave-b036-draft、push なし）
- テスト: スコープ済み cargo test（flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、scratch内プライベート target、使用後に削除）
  - fo3_gamebryo_core b036: 10 passed / 0 failed
  - fo3_physics b036: 30 passed / 0 failed（初回 norms テストの期待値配列ミス1件を修正し、b036_matrix3 5/5 で再確認。合計 40 passed / 0 failed）
  - 触ったファイルの警告 0（既存 mopp 等の警告は対象外）
- 行別結果:
  - 実装 68行: G073:13,14,15,16,17,18,20,21,92 / G074:31-39 全9行 / G082:2,3,4,5,6,7,8,9,10 / G091:3,4,10,11,13,16,18,19,21 / G170:4,5,6,7,8,9,10,11,12 / G174(base):4,5,6,7,8,26,27 / G174(f):12,13,14,15,17,29,30,31（8行） / G194:2,3,4,6,7,8,9,17
  - 部分 3行: G174:28（1接点確定の後半=接点位置調整を名前つきシームとして残置）、G174:18相当は gskf の receive_task_field_order として順序のみ着地（G174.tsv:18）、G194:5（詰め替えはエントリ単位の中核＋容量416規則まで、バイト列変換はシーム）
  - 保留 1行: G174.tsv:3 — 原典本体が「自分が非ヌルなら自分を真で再帰呼び出し」する形で、非ヌル時は無限再帰＝未定義動作のため対象外（オーナー決定 2026-12-05）
- 未解決定数は推測で埋めず名前つきシーム/定数パラメータとして保持（スポーン作業の定数群、TOI定数群、GSK既定値等）。検証（RA）は後段フェーズ、本レーンはPASS自己認証しない。
