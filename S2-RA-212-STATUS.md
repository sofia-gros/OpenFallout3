# S2-RA-212 STATUS — 004e3dc0 (f3blk_004e0000_o2.cpp) 独立再照合 (VV-208 最終形)

- 開始: 2026-12-08 16:33 JST / 完了: 2026-12-08 16:47 JST
- 判定: **MISMATCH** (差異2件。下記 N1/N2。それ以外は要素トレース一致)
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ 自分で md5sum
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行 26381–27296 = 916行 ✓ 自分で切り出し (ra-212/canon_004e3dc0.txt)。プリアンブル (RefList::FUN_0049fac0 / LinkList::FUN_006e9670 / Fade::FUN_00476ab0 / IsFlag40 / IsFlag4000 / CountsMatch / Get3D / GetWorld 等 inline 定義) 読了。
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。テスト用 target は削除済み。

## 差異 (修正レーンがそのまま直せる粒度)

### N1. [D3 残存] water ブロックの world 再取得 unk2C への書込がガード化されている
- 正典 (canon 行内): `if (GetWorld()->unk2C) { W2C* w = FUN_004371b0()->unk2C; w->unk08 = true; }` — w の null チェックなし。
- バイナリ裏付け: 0x4e3e97 `cmpl $0,0x2c(%eax)` (第1取得の unk2C 判定) → 0x4e3e9f call 0x4371b0 → 0x4e3ea4 `mov 0x2c(%eax),%eax` → 0x4e3ea7 `movb $1,0x8(%eax)`。第2取得の unk2C に対する null テストは存在しない。null なら正典はクラッシュする。
- VV-208 (src/logic.rs, water ブロック): `if let Some(w) = h.world2_unk2c() { h.world2c_set_flag08(w); }` — null の場合に黙ってスキップし後続 (interior 判定・dir 選択等) を続行する。正典のクラッシュ経路と分岐する。
- 修正方法: 他の無ガード箇所と同じく expect 化 (panic) するか、world2_unk2c の seam 戻り値を Id (非 Option) に変える。第1取得側の `world_unk2c().is_some()` は正典の条件そのものなので変更不要。
- 弁別性: 既存テストに world2=None のケースは無く、この差異はテストでは検出できない (自分の mutant M-RA2: expect 化しても 20 passed のまま)。判定根拠は要素トレース+バイナリ。

### N2. [hold 撤回・D4 残存] ジオメトリ名前グローバル DAT_0116d6e0 の値は静的に確定できる ("BSX")。VV-208 は名前引数をどこにも保持していない
- VV-208 の seam `geom_extra_flags(node)` は node id のみで、正典が `ref->v1d0()->FUN_00824a50(DAT_0116d6e0)` で渡す名前引数がクレート内に一切現れない。hold 理由「.data 未初期化で静的デコード不能」は誤り:
  - グローバル格納セル自体は確かに BSS (.data VA 0xf46000, vsize 0x23579c > rawsize 0x126800; VA 0x0116d6e0 の fileoff 0xd6b8e0 は raw 範囲外)。しかし初期化子が .text に静的に存在する。
  - バイナリ: 初期化関数 FUN_00aa5f20 (VA 0x00aa5f20) が 4バイト確保 (DAT_01090a78.FUN_0086b930) → push VA 0xe89948 → call FUN_008242a0 (文字列プール化、0x8242a0 は strlen+複製) → 結果をセルへ格納 → 0xaa5f6d `mov %esi,0x116d6e0` でグローバルへ格納。リテラル VA 0xe89948 (.rdata fileoff 0xa88348) = "BSX"。
  - 正典側の同定済み記録: f3_decomp/src/f3staging/f3blk_00aa0000_o2.cpp の @f3 0x00aa5f20 区間: `DAT_0116d6e0 = new NameHolder("BSX");`
  - FUN_00824a50 本体 (0x824a50) は引数の先頭ワードを char* として読む (`mov (%eax),%ecx`) — NameHolder 意味論とも整合。
- 修正方法: 名前定数 "BSX" を FUN_00824a50 位置の引数として保持する (例: `pub const GEOM_NAME: &str = "BSX";` を作り geom_extra_flags(node, GEOM_NAME) の形にする)。hold は解消可能。

## 一致を確認した要素 (判定根拠)
- D1: 全呼出が seam として正典位置で呼ばれる形に復元されている。inline 定義 (IsFlag40=(flags>>6)&1、IsFlag4000=(flags>>14)&1、CountsMatch=unkA8==unkAA、AddValueToHead の空なら格納、LinkList head 挿入+count++、Fade::apply_fade_params の flags30|=0x4000/unkB4=unkB8=1.0) は types.rs に実体実装され、正典プリアンブルと一致。
- D2 呼出回数 (バイナリでも確認): サブオブジェクト取得 FUN_00501cc0 ×2 (0x4e3e53 / 0x4e3e61、通知→第2取得→unk28=true の順序も一致) / G54 portal FUN_004120f0 ×2 (0x4e3f5b / 0x4e403f)、v1f4 ×2 / FUN_00424ee0 再評価 ×2 (0x4e430a / 0x4e433f) / v1d0 ×2 (0x4e43ff / 0x4e441c の vtable+0x1d0 呼出) / player FUN_0076ff40 index0 ×3 (0x4e44cd / 0x4e44e1 / 0x4e44f5)、index1 ×2 (0x4e452e / 0x4e4542) / GetWorld と FUN_004371b0 の別呼出分離。
- D3 (N1 以外): G54 prim・G54 portal・G58 prim・G58 フォールバック他参照・非player の FUN_00424eb0 結果・base 無ガード参照 (base_ty/base_flag40) は全て無ガード再現されている。
- panic 再現の見解: **計算トレースとして等価 (この観点は PASS)**。expect/panic の発生位置は正典の null 参照位置と一致し、それまでの呼出列と副作用は保存されている (例: 非player では attach_a/attach_b 呼出の後に panic — バイナリでも 0x4e4560/0x4e4567 の呼出後に 0x4e4571 call 0x424eb0)。panic の巻き戻しで失われるのは正典でもクラッシュで失われる後続処理のみ。should_panic テスト2件も実測で通過。
- D4: water 書式文字列 (.rdata fileoff 0x9cc448 の実バイト列が正典文字列と完全一致、自分でデコード) と引数順 (refID, cellID, v130()) / "Portal Shared Geometry" (fileoff 0x9cc42c) / フェード格納群 (バイナリ 0x4e4609 `flds 0xf4fa44`、0x4e4618/1f/26 で unkCE=0・unkCF=0・unkD0=1。0xb4dc44 = 9a99993f = f32 1.2 を自分で確認) / ノード側格納 (flags30|=0x8000、unkC4=6 — バイナリ 0x4e45ab `movl $6,0xc4` 含む) / G58 dest 格納の添字別分離 (バイナリ 0x4e41e6 unkFC / 0x4e41ee unk100、head 挿入呼出 0x4e41dd call 0x6e9670 が格納に先行する順序も一致) / G50 Pt2=(center.x, center.z) / 割当サイズ (バイナリ push 値: 0xEC @0x4e3fa1、0x10 @0x4e3fcf、0xC4 @0x4e4107、0xFC @0x4e4247) / else 側 fade 初期化引数 (DAT_0107a224->unkAC, fade — バイナリ 0x4e45d4-45e3)。
- D5: 分岐チェーン順序・短絡順序・dir 選択順・type0x23 の後段処理順は正典・バイナリと一致。

## テスト再実行の実測 (自分のスクラッチコピー ra-212/crate-test、flock -w 1800、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、終了後削除)
- 修正形: **20 passed / 0 failed** (VV-208 の主張と一致)
- 自分の mutant:
  - M-RA1 FADE_START 1.2→1.0: fade_branch_stores_values FAILED ✓
  - M-RA3 avobject をガード化 (expect→return): nonplayer_unguarded_avobject_panics FAILED ✓
  - M-RA4 サブオブジェクト2回目取得を再利用に変更: flag40_sub_obj_fetched_twice_in_order FAILED ✓
  - M-RA2 world2 を正典形 (expect) に変更: 20 passed のまま → N1 はテストで弁別不能 (上記のとおり判定はトレース依存)
  - 復元後: 20 passed / 0 failed ✓

## VV-201 / VV-208 記録への訂正
- VV-201 の「DAT_0116d6e0 は静的デコード不能」および VV-208 の hold 判断は誤り (N2)。正しくは「格納セルは BSS だが、初期化子とリテラルから値は静的に確定できる ("BSX")」。
- VV-208 の「D3 対応済み」は過大申告: water の world 再取得書込 (N1) が漏れている。
- VV-208 のテスト実測 (20 passed、mutant M1〜M4) の主張自体は自分の再実行・mutant と整合し、誤りなし。
