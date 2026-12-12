# S2-VV-239 STATUS (f3blk_004e0000_o2.cpp mismatch Q3, RA-216 MISMATCH 6行の修正・VV-238 後継フィニッシャー)

- 開始/完了: 2026-12-08 17:08–17:2x JST
- 対象: RA-216 が MISMATCH と判定した6行 (004ed2c0 / 004ef030 / 004ef3e0 / 004ef470 / 004ef8f0 / 004f1750)
- 後継クレート: ~/workspace/openfallout3/vv-239/crate (対象ファイル m05.rs / m03.rs / refops.rs / m05b.rs / m06.rs の対象関数のみを含む。他の PASS 47行のファイル・関数は含めていない)
- 手法: ツリー丸ごとコピーはしていない。対象ファイルをテキストとして読み取り、後継ファイルは全て本レーンが書き起こした。下書きツリーと vv-192/crate は無編集。
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe、課題指定値と一致)
- 台帳フリップなし。PC 未使用。鍵素材未接触。/tmp 不使用。

## 工程1: 裏付け (正典本文 + バイナリ逆アセンブルで本レーンが再確認) — 6件すべて RA-216 / VV-238 の指摘どおり
正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp
1. 004ed2c0: 正典 L10986 の && 連鎖で述語呼出の後にロック確認呼出が評価される。最終形は bool snapshot 入力だった。
2. 004ef030: 正典 L14383-14388 で changes 取得→caps 取得 (引数 0xF) の順で、count と entries は同一 changes 由来。最終形に changes 取得 seam が無かった。
3. 004ef3e0: 正典 L44893 で kind 引数 5 の取得呼出と children 呼出が再帰を駆動。最終形は両方 snapshot 入力だった。
4. 004ef470: 正典 L33327-33333 の case 0x2b でも actor 判定→仮想呼出の順。最終形 0x2b 分岐は actor 判定を再評価していなかった。
5. 004ef8f0: 正典 L12087 で計算呼出の戻りは bool 宣言、L12094 の格納先も bool。バイナリ @4ef934 の呼出後 @4ef93c で `mov %al,0x24(%esi)` (バイト格納) を本レーンが再確認。最終形は i32 / Option<i32> だった。
6. 004f1750: 正典 L19403-19404 の短絡評価。バイナリ @4f17a2 `test %ebp,%ebp` → @4f17a4 je 退出の後にのみ @4f17ae で対象取得呼出を本レーンが再確認。最終形は無条件評価だった。

## 工程2: 修正内容 (行ごと)
1. 004ed2c0 (m05.rs `link_child`): `child_locked: bool` 入力を `mut child_locked: impl FnMut() -> bool` の seam に替え、`!child_excluded()` の後でのみ `!child_locked()` を評価。
2. 004ef030 (m03.rs `count_caps`): `get_changes: impl FnMut() -> u32` seam を container 分岐内 (caps 取得の前) に追加し、そのトークンを `count_for_caps(changes)` と `entries_empty(changes)` の両方へ渡すよう変更 (両 seam の引数をトークン付きに変更)。
3. 004ef3e0 (refops.rs `set_controller_values`): `extra_chain: &[u32]` を `get_extra_chain: impl FnMut(i32) -> Vec<u32>` seam に替え own 鎖書込の後に引数 5 で呼ぶ。`n_children: usize` を `get_children: impl FnMut() -> Vec<usize>` seam に替え extra 鎖書込の後に呼び、返った列の順に再帰 seam へ渡す。書込順序・値伝播・再帰順序は従来どおり。
4. 004ef470 (m05b.rs `action_for`): case 0x2b 分岐で `vfn22c()` の前に `is_actor()` を評価する行を追加 (0x16/0x2a 分岐と同形)。
5. 004ef8f0 (m05b.rs `compute_result`): `call_compute: impl FnMut() -> i32` / 戻り `Option<i32>` を `impl FnMut() -> bool` / `Option<bool>` に変更。
6. 004f1750 (m06.rs `ref_check`): 種別 8/9 分岐で `get_sub_obj()` を `lookup_cell()` の結果が Some の内側でのみ呼ぶよう変更。他の分岐は無変更。

## 工程3: テスト実測 (実ログ計数)
- 修正形: `flock -w 1800 ~/workspace/.cargo-build.lock` + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (~/workspace/openfallout3/vv-239/target、終了後削除済み) で cargo test。
- 結果: tests/t239.rs 21件 全て ok (実ログ test-fixed.log の `test ... ok` 行を計数して 21)。lib 単体テスト 0件、doc-test 0件。合計 21 passed / 0 failed。
- ログ: ~/workspace/openfallout3/vv-239/test-fixed.log

## mutant 弁別 (スクラッチ側コピーのみで実施、成果物ツリーには無適用・残渣なしを確認済み)
- M1 (locked seam を無視): DISCRIMINATED (2件 FAILED)
- M2 (entries へ別トークンを渡す): DISCRIMINATED (2件 FAILED)
- M3 (children seam の結果を捨てる): DISCRIMINATED (1件 FAILED)
- M4 (0x2b の is_actor 行を削除): DISCRIMINATED (2件 FAILED)
- M5 (compute の bool を反転): DISCRIMINATED (2件 FAILED)
- M6 (sub 取得を無条件化): DISCRIMINATED (2件 FAILED)
- ログ: ~/workspace/openfallout3/vv-239/scratch/mutant-summary.log ほか mutant-M*.log
- mutant 適用後の確認: 成果物 crate/src に mutant 文字列の残渣がないことを grep で確認し、修正形テスト 21件合格は成果物ツリーそのもので取得済み。

## hold
- hold なし。6行全て修正・テスト・mutant 弁別まで完走。
- 再照合は別 RA レーンの担当 (本レーンでは台帳フリップなし)。
