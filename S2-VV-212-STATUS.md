# S2-VV-212-STATUS — VV-212 修正レーン

対象: f3blk_004e0000_o2.cpp 巨大本文行 004f9c50（正典本文1055行）
ベース: VV-202 最終形（vv-202/crate の m07.rs::set_animation）
修正: RA-208 の M1 のみ（D1〜D6・UB hold 5件は変更しない）

## 段階
- [x] 開始 2026-12-08 16:35 JST / ステータス作成
- [x] バイナリ md5 確認: cca1519163124089e768cfe336c416a5（期待値と一致、自分で md5sum 実行。対象は ~/workspace/openfallout3/work/p3/Fallout3.exe）
- [x] M1 裏付け（自分で確認済み）:
  - 正典: 自分で切出した本文1055行（vv-212/work/canon_mine.txt）が RA-208 の切出しと完全一致。本文中の当該呼出は1回のみ（本文873行目 = ファイル28390行目 `activated = FUN_0044dc70(this, open, 1);`）。直後は sequence 検索へ直行し、`activated` の読みは「sequence 無し」分岐の `if (!activated)`（本文908行目）のみ。真の場合に追加される呼出・ストア・イベントは正典に無い。
  - バイナリ: 自前 objdump（vv-212/work/disasm_mine_slice.txt）。0x004fa1cb `call 0x44dc70`（引数 push $0x1 / open / this）1回のみ、0x004fa1d3 で結果をローカル [esp+0x23] へ格納するだけ。次は Idle/SpecialIdle 検索（0x004fa1f5 / 0x004fa22d の呼出）へ直行。ローカルの次の読みは 0x004fa258 の `if (!activated)` 相当の比較のみ。
  - 結論: M1 は実在。最終形の "activate" イベントには正典・バイナリ双方に対応物なし。3行削除が正しい。
  - t07 確認: "activate" 完全一致の参照は m07.rs:137 のみ。t07 は "activate_check:…" のみ参照 → テスト変更不要（RA-208 の主張と一致）。
- [x] 後継クレート vv-212/crate 書き起こし＋M1 削除（3行のみ）:
  - ツリー丸ごとコピーはしていない。全22ファイルを読み取り、自分で書き起こした（m07 以外はバイト数まで元と一致）。
  - 削除内容: vv-202 m07.rs 136–138行目 `if activated { s.events.push("activate".to_string()); }`。`activated = s.activated_result;` は残存し、後段の `if !activated` 分岐（mgr_flag8_on / play_seq0）は従来どおり駆動する。
- [x] 差分範囲確認: `diff -r vv-202/crate vv-212/crate` の差分は m07.rs の当該3行削除のみ（他全ファイル完全一致）。→ RA-208 が合格とした D2〜D6 の修正・UB hold 5件のモデル化は一切壊れていない。
- [x] テスト実行・実ログ計数: 自分で実行（flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=vv-212/target、rustup 1.99.1 絶対パス、終了後に target と target-probe を削除済み）。実ログ vv-212/work/test_mine.log: **130 passed / 0 failed**（exit 0）。内訳 t01=7, t02=8, t03=8, t04=9, t05=16, t06=15, **t07=31/31**, t08=14, t09=10, t10=12。期待値（全体130・t07 31）と一致。
- [x] 削除前後のイベント列差分: 自作プローブ（vv-212/work/probe、同一シナリオを vv-202 / vv-212 双方で実行し出力を diff）。結果は probe_old.txt / probe_new.txt:
  - シナリオA（activated=true・sequence 無し）と B（activated=true・Idle 有り）: 差分は "activate" 1行の除去のみ（diff 出力 `10d9 < activate`、`25d23 < activate`）。
  - シナリオC（activated=false）: 完全一致（差分なし）。
  - すなわち削除前後でイベント列は "activate" の有無だけが変わり、それ以外（activate_check、mgr_play0 の回数、flag8 on/off、play_seq 等）は不変。
- [x] 最終報告（本ファイル＋親への報告）。再照合は別 RA レーン担当。

## 記録
- 事前承認: プロジェクト自身のコードの編集・ビルド・テストはオーナー 2026-11-26 事前承認済み（レーン指示に明記）。
- 手法: ツリー丸ごとコピーはしない。対象ファイルを読み取り、後継ファイルを自分で書き起こす。
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。
- 途中1回、実行サービス再起動でプローブ初回ビルドが中断したが、成果物なしの状態から再実行し正常完了（記録として残す）。
