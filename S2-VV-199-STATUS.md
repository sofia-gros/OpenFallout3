# S2-VV-199 STATUS — f3blk_004e0000_o2.cpp 004f5750 専任照合

- 開始: 2026-12-08 16:07 JST
- バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5 (playercam-work/Fallout3.exe, step2-scratch-ra-n1/Fallout3_ref.exe 両方一致)
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp
- 正典区間: VV-189 canon_segments.tsv によれば行 51387–52168 (782行)。自分で @f3 マーカーから切り出し再計測する。
- 下書き: vm-drafts/reatk-b1-e0000f/crates/fo3_gamebryo_core/src/reatk_b1_e0000f/m04.rs::equip_weapon (m04.rs 全82行, equip_weapon は32行目)
- VV-189 一次監査: hold (巨大本文のため専任レーン推奨, 要素照合未実施)

## 段階
- [x] 所在確認・md5確認
- [ ] 正典切り出し・行数再計測・プリアンブル読解
- [ ] 要素単位照合
- [ ] 後継コピー修正・テスト・mutant

## 照合結果 (2026-12-08)
- 正典区間: マーカー行 51387 〜 次マーカー 52169 の直前 = 782行を自分で再計測し一致。
- バイナリ実体 (0x4f5750–0x4f59f3, ret 4) を objdump で全行トレースし、正典本文と全要素一致を確認:
  - GetRoot forceinline: TLS root +0x248 / owner +0x24c, holder は this+0x5c, holder->root +0x14
  - IsActor = vtable +0x100 / process は actor+0x60 / IsReady +0x450 / Reset +0x454 (引数 actor,0)
  - プレイヤー全局所 0x107a104 との比較は2回再評価 / GetEquipped +0x1e8
  - プレイヤー分岐: FUN_0076cd20(1) → 装備実行 → FUN_0076cd20(0) 再読 → FUN_0061aaf0(&weapon->sound), sound 偏移 +0x1a4
  - 状態分岐: GetState +0x1e4 を4回呼出, active 偏移 +0xd8, kind は movsbl [weapon+0xf4],
    テーブル 0xf4eb6c (.data, ファイルオフセット 0xb4cd6c, LE 先頭値 1,2,3,4,4,5,6,5,7,8,9,10,11),
    FUN_0054b730(0, tbl[kind], 0x18, false) → FUN_0045d680, 短絡後に IsBusy(1) (+0x22c),
    FUN_004f5730(1,0,tbl[kind]) → FUN_0042d160 (全局所 0x106ca70) → FUN_004646a0
  - モデル分岐: FUN_00471ef0(weapon, weapon+0x3c, 5, this, 0), flags は [weapon+0x100] の 0x20 ビット,
    Notify は process vtable +0x1c8, 引数 (flag, 0, GetState(), actor)
  - 末尾: FUN_00701ab0(1) は !equipped 時のみ, FUN_00701b40(GetRoot 再評価), FUN_00722a10,
    FUN_006fc700(1), FUN_00449ee0(weapon) の value 偏移 +4 非零で process->Refresh(1) (vtable +0x464)
- 正典本文とバイナリの食い違い: なし。

## 差異
- 差異1 (実差異・要修正): モデル装着分岐の weapon ヌルガード欠落。
  正典/バイナリ (0x4f5902: test ebx,ebx; je 末尾) は equipped が空でも weapon が null なら
  装着・通知を丸ごとスキップする。下書きは weapon の有無を表す入力が無く無条件に attach_model を出す。
- 差異2 (UB領域・修正対象外): リセット分岐で下書きは actor ガードを追加しているが、
  正典/バイナリ (0x4f57b7: mov 0x60(%edi)) は actor を無条件デリファレンスする。
  actor=null かつ非ポーズ時は正典側ヌルデリファレンス = 未定義動作で一致対象外。下書き doc 明記済み、現状維持。
- 差異3 (UB領域・記録のみ): モデル分岐内の actor 経由の呼出 (0x4f592f 以降) も actor=null 時は正典 UB。
  actor 非 null の通常経路では下書きと一致。
- 上記以外の全要素 (条件順序・短絡・呼出順序と回数・定数 0x18/5/0x20/1/0) は一致。

## 段階
- [x] 所在確認・md5確認
- [x] 正典切り出し・行数再計測・プリアンブル読解
- [x] 要素単位照合 (バイナリ実体で裏付け)
- [ ] 後継コピー修正・テスト・mutant

## 修正 (後継コピー ~/workspace/openfallout3/vv-199/crate, 下書きツリーは無編集)
- 差異1 のみ修正: EquipState に weapon_present: bool を追加し、モデル装着分岐を
  `else if s.weapon_present` に変更 (src/lib.rs)。他の要素は下書きのまま (照合で一致確認済み)。
- テスト: 下書き t04 の9件を移植 (既定で weapon_present: true) + 差異1の弁別テスト3件 = 計12件。

## テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR, 終了後に target 削除済み)
- 修正形: 12 passed / 0 failed (実ログで確認)
- mutant (スクラッチ側コピーで `else if s.weapon_present` を `else` に戻したもの):
  10 passed / 2 failed — 失敗は弁別テスト2件 (absent_weapon_skips_attach_and_notify,
  absent_weapon_player_slot0_empty_skips_attach) のみで、期待どおり旧形の余分な
  attach_model/notify が再現した。弁別性あり。

## hold
- 差異2・差異3 は正典側の未定義動作 (ヌルデリファレンス) 領域のため一致対象外として記録のみ。
  正直に一致させられない部分は他に無し。再照合は別 RA レーン担当。

## 段階
- [x] 後継コピー修正・テスト・mutant — 完了 (2026-12-08)
