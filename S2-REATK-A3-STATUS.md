# S2-REATK-A3 状態 (波A3: 0086ba60 / 0086b930 / 00bee190)

開始: 2026-12-06 18:37 JST / VM側のみ / PCアクセスなし

## 同定 (済)
- 0086ba60: f3blk_00860000_o2.cpp:3136, size 128, Manager::Free(void*) thiscall, 大域管理オブジェクト 0x1090a78 の解放側。バイナリ逆アセンブルで本体一致を確認 (null->ret, 非active->CRT free seam 0xc064b8, defaultHeap(+0x100)==null->同, pool=table[(p>>24)] の contains 0x86b870 -> pool release 0x86d930, 見つからなければ heap探索 0x86b7d0 -> vtable slot+0x0c Free(p,0), 無ければ CRT free)。
- 0086b930: 同ファイル:5879, size 281, CloneHeap::Alloc(unsigned) thiscall, 同一管理オブジェクト 0x1090a78 の割当側 (defaultHeap offset 0x100 が両ビューで一致 = 同一オブジェクトの根拠)。整列: <=8->8, 他は (n+3)&~3。flag+0x119 かつ aligned<=0x200 のとき size-class table[aligned>>2] を試行。TLS thread値で thread heap を選び、失敗時は default heap 再試行 -> 枯渇フック 0x006e2080 -> flag成立時のみ CRT alloc seam 0xc063f5、の無限リトライループ。
- 両者は同一ファイル・同一大域オブジェクト・alloc/free 対 = ヒープマネージャ。台帳 FUNCTION-INVENTORY では両者とも分類「現代化層」(memory_alloc 到達) と記録あり -> 現代化層シーム判定材料としてコーディネーターへ提出 (下書きはトレース忠実モデルとして作成し、判定は委ねる)。
- 00bee190: f3blk_00be0000_o2.cpp:38314, size 37, stdcall free関数 void(void* block, float, int)。バイナリ確認: owner=0x00bee080(block); if(owner) owner->0x00beb200(float, int)。台帳分類 ui_menus / 関数がない未実装 (現代化層ではない)。

## 関与行数 (上限値・複合阻害あり)
- 0086ba60: 241行 / 0086b930: 190行 / 00bee190: 106行 (cluster_a_edges.tsv 辺ベース)

## 配置先
- ヒープ対: crates/fo3_gamebryo_core/src/heap_manager.rs (Gamebryo基盤のメモリ管理。BASE実在確認済)
- 00bee190: crates/fo3_ui/src/tile_value_forward.rs (ui_menus 分類、fo3_ui 実在確認済)

## 進捗
- [x] 同定・バイナリ照合
- [ ] テスト期待値 (トレースのみから) -> scratch TEST-EXPECTATIONS.md
- [ ] クローン reatk-a3 / ブランチ reatk-a3-edge
- [ ] 下書き実装+テスト / cargo check+test (flock, --offline)
- [ ] 禁止識別子 grep 0件 / コミット

## フォールバック発動 (2026-12-06)
- clone の exec 結果に実行リスク通知が付着。brief のフォールバック条項に従い、クローン (vm-drafts/reatk-a3) 内では一切作業せず、独立 scratch クレート step2-scratch-reatk-a3/crate/ で完成させる。PLACEMENT.md / MAPPING.md を残す。コミットはフォールバックのため無し (配置はコーディネーター側で実施)。

## 結果 (完了)
- 下書き: step2-scratch-reatk-a3/crate/ (heap_manager.rs 254行 / tile_value_forward.rs 35行 / tests 12件)
- テスト実測: test.log の出力行で確認 — "12 passed; 0 failed"、ok行12件。初回並列競合 (共有カウンタ) をテスト側で分離+直列化して解消、実装側の欠陥ではなかった。
- 禁止識別子 grep: 自分の .rs 内で FUN_/DAT_/Cls_/GlobalObjectO2 は 0件 (16進アドレスのコメント記載のみ)。
- フォールバックのためコミット無し。配置は PLACEMENT.md / MAPPING.md 参照。
- flock 待ち: 実質なし (各回 1秒以内に取得)。
