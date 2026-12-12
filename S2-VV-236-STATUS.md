# S2-VV-236 STATUS — 004e3dc0 (m06::add_to_cell) N1/N2 修正レーン

- 開始: 2026-12-08 16:49 JST
- 対象: VV-208 最終形 (~/workspace/openfallout3/vv-208/crate) に対する RA-212 差異 N1/N2 の修正
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ 自分で md5sum (2026-12-08)
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。vv-208 ツリー無編集、修正は vv-236/crate のみ。

## 裏付け結果 (自分で確認)
- N1 ✓ RA-212 の指摘どおり:
  - 正典 f3blk_004e0000_o2.cpp 行26381–27296 切り出し内の該当箇所: `if (GetWorld()->unk2C) { W2C* w = FUN_004371b0()->unk2C; w->unk08 = true; }` — w は無チェック。
  - バイナリ: 0x4e3e97 `cmpl $0,0x2c(%eax)` (第1取得の判定) → 0x4e3e9f call 0x4371b0 → 0x4e3ea4 `mov 0x2c(%eax),%eax` → 0x4e3ea7 `movb $1,0x8(%eax)`。第2取得への null テスト無し (objdump 自分で実行)。
- N2 ✓ 3点とも RA-212 の指摘どおり:
  - 初期化関数 VA 0x00aa5f20 の逆アセンブル: 4バイト確保 (call 0x86b930) → 0xaa5f5e `push $0xe89948` → call 0x8242a0 → 0xaa5f68 結果を格納 → 0xaa5f6d `mov %esi,0x116d6e0`。
  - .rdata fileoff 0xa88348 の実バイト: `42 53 58 00` = "BSX\0" (od で自分で確認)。
  - 正典別ファイル f3blk_00aa0000_o2.cpp 11343行: `DAT_0116d6e0 = new NameHolder("BSX");` の同定済み記録あり。
  - 対象関数側でも同グローバルが名前引き呼出の引数として渡されていることを切り出し内で確認。
- 指摘と異なる事実なし。修正に進む。

## 修正内容 (vv-236/crate のみ。vv-208 は無編集)
- N1 (src/logic.rs, water ブロック): `if let Some(w) = h.world2_unk2c()` のガード形を廃し、他の無ガード箇所と同じ expect 形にした: `let w = h.world2_unk2c().expect("canon dereferences world2 unguarded"); h.world2c_set_flag08(w);`。第1取得側の条件判定は変更なし。
- N2:
  - src/types.rs: `pub const GEOM_NAME: &str = "BSX";` を新設。
  - src/host.rs: seam を `geom_extra_flags(&mut self, node: Id, name: &'static str) -> Option<u8>` に変更し、hold 前提のコメントを削除。
  - src/logic.rs: 呼出を `h.geom_extra_flags(node, GEOM_NAME)` に変更。
  - パッケージ名は vv236_add_to_cell に改名 (テストの import も追随)。

## テスト実測 (flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、終了後 target 削除済み。件数は実ログ計数)
- 修正形 (vv-236/test-fixed.log): **22 passed / 0 failed** (従来20 + 新規2)。新規テスト:
  - `water_second_fetch_null_panics` (should_panic): 第1取得 Some・第2取得 None で panic を確認 … ok
  - `geom_name_arg_carried_to_call`: 呼出ログに名前引数 "BSX" が運ばれることと定数値自体を assert … ok
- Mutant M-N1 (vv-236/mutant-n1、スクラッチのみ。water 第2取得をガード形に戻す): **21 passed / 1 failed** — `water_second_fetch_null_panics` が FAILED ✓ (弁別成立)
- Mutant M-N2 (vv-236/mutant-n2、スクラッチのみ。呼出位置の名前引数を落とす): **21 passed / 1 failed** — `geom_name_arg_carried_to_call` が FAILED ✓ (弁別成立)
- D1/D2/D4/D5 の一致確認済み要素は変更していない。再照合は別 RA レーン担当。

## 段階
- [完了] 1. 裏付け
- [完了] 2. 修正
- [完了] 3. テスト
- 完了: 2026-12-08 17:00 JST 頃
