# S2-RA-205 STATUS — f3blk_004e0000_o2.cpp 004f5750 独立再照合 (VV-199 最終形)

- 開始: 2026-12-08 16:21 JST
- 対象: VV-199 最終形 ~/workspace/openfallout3/vv-199/crate (weapon_present 修正済み主張)
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp @f3 0x004f5750 区間
- バイナリ md5 期待値: cca1519163124089e768cfe336c416a5

## 段階
- [ ] バイナリ md5 自分で確認・正典切り出し782行検証・プリアンブル読解
- [ ] 要素単位照合 (UB判断含む)
- [ ] テスト再実行・mutant弁別
- [ ] 判定

## 独自検証 (2026-12-08)
- md5: playercam-work/Fallout3.exe と step2-scratch-ra-n1/Fallout3_ref.exe 両方 cca1519163124089e768cfe336c416a5 を自分で確認。
- 正典: マーカー行51387〜次マーカー52169直前を自分で切り出し782行、VV-199 canon と diff 一致。
- バイナリ独自 objdump (0x4f5750-0x4f59f3): 全要素一致を確認。ret は fileoff 0xf4df3 で c2 04 00 (ret 4)。
- テーブル 0xf4eb6c: .data fileoff 0xb4cd6c (自分でPE解析)、LE先頭 1,2,3,4,4,5,6,5,7,8,9,10,11 一致。
- GetState呼出: 非プレイヤー状態経路で +0x1e4 を4回 (0x4f5850,5864,589b,58eb)、kind/tableは2回読 (5873,58ba movsbl [ebx+0xf4])。
- プレイヤー全局所 0x107a104: 0x4f57d8 で再ロード比較、0x4f5804 でメモリ直接再比較 = 2回再評価。
- GetRoot: 末尾 0x4f598e-59b0 で再インライン展開 (owner +0x24c / root +0x248 再読、holder this+0x5c 再読)。
- UB検証: リセット分岐 0x4f57b5 jne でポーズ時のみ回避、非ポーズ時は 0x4f57b7 mov 0x60(%edi) を edi=actor=0 でも無条件実行 → ヌルデリファレンス UB 確定。モデル分岐通知も 0x4f594c mov 0x60(%edi) 同様。下書きの actor ガードは定義済み経路 (actor非null全経路、および actor=null+ポーズ時=正典でもデリファレンスなし) のトレースに影響なし。
- 武器ヌルガード: 0x4f5902 test ebx,ebx; je 0x4f597d を確認。修正 (weapon_present) は正典一致。

## テスト再実行 (自分で実行, flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR, 終了後 target 削除済み)
- 最終形コピー (ra-205/crate-test): 12 passed / 0 failed (実ログ確認)
- 自作 mutant (ra-205/mutant, `else if s.weapon_present`→`else`): 10 passed / 2 failed
  失敗は弁別テスト2件のみ (absent_weapon_skips_attach_and_notify, absent_weapon_player_slot0_empty_skips_attach)、
  余分な attach_model/notify が再現。弁別性あり。VV-199 の実測と一致。

## 判定: PASS
- 実差異1件 (武器ヌルガード) の修正は正典/バイナリ (0x4f5902) と一致。
- UB判断 (差異2・3) は妥当: バイナリで裏付け済み (上記)。ガードは定義済み経路のトレースに影響なし。
- それ以外の全要素 (GetState 4回呼出と短絡、プレイヤー全局所2回再評価、末尾 GetRoot 再評価、
  kind/table 2回読、extra の null/value 二段チェック 0x4f59d1/59d5、定数 0x18/5/0x20、
  vtable +0x100/+0x1e4/+0x1e8/+0x22c/+0x450/+0x454/+0x464/+0x1c8) は正典本文とバイナリの双方で一致。
- VV-199 の根拠記述に誤りなし。

## 段階
- [x] バイナリ md5・正典切り出し782行・プリアンブル読解
- [x] 要素単位照合 (UB判断含む)
- [x] テスト再実行・mutant弁別
- [x] 判定 PASS (2026-12-08)
