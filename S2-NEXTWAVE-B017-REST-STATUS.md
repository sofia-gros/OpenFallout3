# S2-NEXTWAVE-B017-REST STATUS
完了 2026-12-06 / VM下書き / 対象67行 (rows.json idx0-66, sincos4行除外)
コミット: 545ce8d (branch nextwave-b017-rest-draft, clone vm-drafts/b017r, base da77641)
内訳: 実装46 / 部分11 / 保留10 (詳細は最終報告の行別表)
テスト: cargo test -p fo3_physics --lib b017r (flock, CARGO_BUILD_JOBS=2, scratch内プライベートtarget, 実行後削除) = 15 passed / 0 failed。触ったファイルの警告0 (b017r_* に警告なし)。原典識別子混入なし、全ファイル400行以下。
新規: b017r_agents.rs / b017r_shapes.rs / b017r_solver.rs / b017r_rest.rs / b017r_tests.rs、lib.rs 登録。
