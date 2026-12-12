# S2-VV-181-STATUS (f3blk_004c0000_o2 no-draft 7行 新規実装)

開始: 2026-12-08 14:03 JST
対象: VA `-`(DestroyInterpK), 004c35a0, 004d2b40, 004d3b30, 004d3b40, 004d3320, 004d9430
正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004c0000_o2.cpp (38505行)
バイナリ: ~/workspace/openfallout3/playercam-work/Fallout3.exe

## 進捗
- [x] バイナリ md5 確認
- [x] 正典本文の同定・全読 (7行)
- [x] 下書き不存在の自前確認
- [x] 実装 (vv-181/crate)
- [x] テスト + 弁別性確認

## 確認結果 (2026-12-08 14:05)
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (playercam-work/Fallout3.exe)
- 正典本文を自読 (f3blk_004c0000_o2.cpp):
  - DestroyInterpK: 1545-1548行 (マーカー無し)。同定根拠: 正典テキスト内で "DestroyInterpK" を全文探索し一致した唯一の定義。呼ぶデストラクタの対象型は 1541-1543行の構造体 (基底 KeyInterpBaseK + SmartPtr メンバ @+0x1C)。DecRefCount 本体は 1508-1518行 (RefObjK)。
  - 004d3320: 442-458行 / 004d3b30: 2387-2433行 / 004d3b40: 2692-2716行
  - 004c35a0: 10522-10542行 / 004d2b40: 12705-12772行 / 004d9430: 37862-37881行
- バイナリ照合 (objdump): 004d3b30 (mov al,[ecx+0x24]; shr 4; and 1), 004d3b40 (or 0x10 / and 0xEF @+0x24), 004d3320 (or 0x01 / and 0xFE @+0x24), 004d9430 (dtor 0x4d4540 無条件呼出 → flags&1 で heap(0x1090a78) Free(0x86ba60) → this 返却), 004c35a0 (RTTI cast 0xc0050a → null で 1; 0x454550 → 1; +0x18 から 0x98 バイト比較), 004d2b40 (cast → 0x454550 → +0x1C 3バイト比較 → specular +0x1F → word +0x18 → grass リスト +0x20 を next(+4) で同期走査) — 全て正典と一致。正典/バイナリの食い違いなし。
  - 0x004c4e90 (DestroyInterpK が呼ぶデストラクタ実体): +0x1C のポインタが非 null なら +4 の参照カウントへ InterlockedDecrement (import 0xd9b064)、結果 0 で vtable+4 (DeleteThis) 呼出、最後に基底デストラクタ 0x8b6c10。正典の要素列と一致。
  - 注意: VV-179 の verdicts 要約は 004d2b40 について specular/word18/grass 比較を省略していたが、正典本文とバイナリの両方に存在する。本実装は正典本文に従う。
- 下書き不存在の自前確認: vm-drafts 全体を rg で走査し、対象 VA 文字列 (004c35a0 等) と "DestroyInterpK" の一致はゼロ。汎用語 "scalar_deleting" の一致は他 VA 用ファイル (ni_runtime_dtors.rs 等) のみで、対象行のものではないことを中身で確認。

## 実装・テスト結果 (2026-12-08 14:1x)
- 実装: ~/workspace/openfallout3/vv-181/crate (lib クレート vv181_f3blk_004c、src/lib.rs)
  - 7行全て実装、hold なし。
  - 004d3320: FlagWordOwner::set_enabled_flag (flags|=1 / &=0xFE)
  - 004d3b30: FlagByteReader::flag_bit4_is_set ((byte24 & 0x10) != 0 を u8 で返却)
  - 004d3b40: FlagByteOwner::set_flag_bit4 (|=0x10 / &=0xEF)
  - 004c35a0: ImageSpaceRecord::differs_from (cast=None→true、base seam→true、+0x18 の 0x98 バイト memcmp 相当→true)
  - 004d2b40: LandTextureRecord::differs_from (cast→base seam→havok 3バイト→specular→word@0x18→grass リスト同期走査→残存ノードで true)
  - `-` DestroyInterpK: destroy_interp (data 非 null なら ref_count を decrement し結果 0 で delete seam、基底デストラクタはフィールド効果なし、解放はしない)
  - 004d9430: scalar_deleting_destructor (destroy seam 無条件→flags&1 で free seam→this 返却)
- テスト実測: cargo test (flock + CARGO_BUILD_JOBS=2 + 専用 target) で 17 passed / 0 failed。
- 弁別性: 変形4種 (setter マスク 0x10→0x20 / havok 比較長 3→2 / deleting 条件 flags&1→&2 / delete 条件 ==0→!=1) がいずれも対応テストを FAILED にすることを確認。復元後は 17/17 pass、復元ファイルが原本と同一であることを diff で確認。
- target は削除済み。台帳フリップなし、PC 未接触。
