# S2-RA-196-STATUS (f3blk_004c0000_o2 7行 独立再照合 RA-196)
開始: 2026-12-08 14:09 JST
対象: VA `-`(DestroyInterpK), 004c35a0, 004d2b40, 004d3b30, 004d3b40, 004d3320, 004d9430
実装: ~/workspace/openfallout3/vv-181/crate (vv181_f3blk_004c)
判定者: RA-196 (VV-181/VV-179 と別人)

## 進捗
- [ ] バイナリ md5 自前確認
- [ ] 正典本文 自読 (7行)
- [ ] バイナリ逆アセンブル
- [ ] 実装との要素比較
- [ ] テスト自前実行
- [ ] 判定確定

## 中間記録 (14:1x)
- バイナリ md5 自前確認: cca1519163124089e768cfe336c416a5 ✓ 一致
- 正典自読完了: DestroyInterpK 1545-1548 (全文探索で唯一の定義; 11076行の同名構造体は f3m_004c8c50 内の別型で候補でない), 004d3320:442-456, 004d3b30:2387-2433, 004d3b40:2692-2715, 004c35a0:10522-10541, 004d2b40:12705-12767, 004d9430:37862-37879
- バイナリ逆アセンブル完了 (ra-196/disasm.txt): 全7行+0x4c4e90 を自読

## 判定 (2026-12-08 14:2x JST) — 全7行 PASS

テスト自前実行: flock+CARGO_BUILD_JOBS=2+専用target (ra-196/target) で 17 passed / 0 failed を実ログで計数。target 削除済み。判定根拠はテストではなく下記要素トレース。

### `-` DestroyInterpK — PASS
- 正典: 全文探索で "DestroyInterpK" の定義は1545-1548行のみ (唯一)。11076行の同名 FUN_004c4e90 構造体は namespace f3m_004c8c50 内の別型 (unk1c/unk20 は素の uint、SmartPtr 無し) で候補ではない。
- 対象型: 1541-1543行 = KeyInterpBaseK (vptr+unk04..18 = 0x1C) + SmartPtrK<RefObjK> @+0x1C。DecRefCount は1508-1518行: InterlockedDecrement==0 で DeleteThis。SmartPtr dtor は1522-1526行: 非nullでのみ DecRefCount。
- バイナリ 0x004c4e90: esi=[edi+0x1C]; null ならスキップ; lea [esi+4] (refcount は vptr の次 +4) を押し call *[0xd9b064] (IAT: InterlockedDecrement, import表で確認); 結果≠0 でスキップ; ==0 で [esi] vtable の +4 エントリを ecx=esi で呼出 (DeleteThis); その後無条件に ecx=edi で 0x8b6c10 (基底dtor: vptr=0xe2d9b4 書込み→jmp 0x8d0ca0) を呼出。解放 (free) は無し。
- 実装 destroy_interp: data 非null→ref_count(-=1, i32, 新値を返す)→==0 で delete seam を同ポインタで呼出→基底dtor はフィールド効果なしとして無作用 (基底 vptr 書込みは実装型に vtable スロット自体が無く、モデル範囲外の定型 seam 扱い)。順序・条件・対象オフセット全て一致。「解放はしない」モデルはバイナリに free 呼出が無いことと一致し妥当。

### 004c35a0 — PASS
- 正典 10531-10541行: cast→!pcomp で true→FUN_00454550 で true→memcmp(this+0x18, pcomp+0x18, 0x98)!=0 で true→false。
- バイナリ 0x004c35a0: call 0xc0050a (RTTI cast, 型記述子 0xf47b68/0xf46078 を引数) →null で al=1 返却→call 0x454550→≠0 で 1→0x98 バイト比較を +0x18 から dword ループ+byte 残余で内蔵 (memcmp インライン展開、結果は setne で bool 化)。要素・順序・幅・オフセット一致。
- 実装: None→true、base seam 1回のみ評価→true、0x98 バイトを先頭から比較し相違で true、全一致で false。memcmp の !=0 判定と観測可能な結果・短絡は同一。

### 004d2b40 — PASS (VV-179 要約の省略要素も含め完全)
- 正典 12741-12767行を精読: cast→base(0x454550)→havok memcmp(sizeof=3)→specular→unk18→grass 同期走査→残存 theirs→残存 mine→false。要約が省略し得る要素は他に無い (本文の return true は上記7箇所のみ)。
- バイナリ 0x004d2b40: cast 0xc0050a (記述子 0xf49498) null→1; 0x454550≠0→1; havok は +0x1C から byte0,byte1,byte2 の順に減算比較し相違で memcmp 符号化→≠0 で 1; specular は byte @+0x1F 比較≠で 1; word は dword @+0x18 比較≠で 1; grass は +0x20 の両ノードから値 (dword @+0) 比較≠で 1、next は +4 で前進、一方 null でループ脱出後 theirs (0x4d2bf8) → mine (0x4d2c00) の順に残存チェックし残存で 1; 全通過で al=0。
- 実装: 順序・幅 (havok 3バイト/specular u8/word i32 の等値比較)・オフセット (+0x1C/+0x1F/+0x18/+0x20, next +4)・短絡位置・残存チェック順 (theirs→mine) 全て一致。

### 004d3b30 — PASS
- 正典 2430-2433行: return (unk24 & 0x10) != 0 (戻り型 unsigned char)。
- バイナリ 0x004d3b30: mov al,[ecx+0x24]; shr al,4; and al,1; ret — 0/1 の u8 で等価。
- 実装: ((storage[0x24] & 0x10) != 0) as u8。一致。

### 004d3b40 — PASS
- 正典 2709-2715行: bSet で unk24 |= 0x10、他は &= 0xEF (対象は int×9 の後 +0x24)。
- バイナリ 0x004d3b40: 引数 byte≠0 で orb $0x10,0x24(%ecx)、0 で andb $0xef,0x24(%ecx)。一致 (実装 set_flag_bit4)。

### 004d3320 — PASS
- 正典 450-456行: enabled で flags |= 1、他は &= 0xfe (flags は dword×9 の後 +0x24)。
- バイナリ 0x004d3320: orb $0x1,0x24(%ecx) / andb $0xfe,0x24(%ecx)。一致 (実装 set_enabled_flag)。

### 004d9430 — PASS
- 正典 37873-37879行: this->~Target() 無条件→flags&1 で g_heap Free(this)→return this。
- バイナリ 0x004d9430: call 0x4d4540 (dtor、無条件・最初) → testb $1, flags引数 → ≠0 のみ push this, ecx=0x1090a78 (ヒープ) で call 0x86ba60 (Free) → mov eax,esi で this 返却。
- 実装 scalar_deleting_destructor: destroy seam 無条件先行→flags&1 で free seam→this 返却。ガード化なし、順序・条件・返却一致。

## 結論
7行全て PASS、MISMATCH なし。正典/バイナリ間の食い違いなし。台帳フリップなし、PC 未接触。
