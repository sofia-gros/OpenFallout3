# S2-RA-226 STATUS — 004e3dc0 (f3blk_004e0000_o2.cpp, m06::add_to_cell) 独立再照合 (VV-236 最終形, N1/N2)

- 開始: 2026-12-08 16:58 JST / 完了: 2026-12-08 17:15 JST
- 判定: **PASS** （N1/N2 とも解消。D1/D2/D4/D5・panic等価は保存）
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ 自分で md5sum
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行26381–27296 = 916行を自分で切り出し (ra-226/canon_004e3dc0.txt)、vv-236 同梱分と完全一致。プリアンブル inline 定義 (RefList::FUN_0049fac0 / LinkList::FUN_006e9670 / Fade::FUN_00476ab0 / IsFlag40=(flags>>6)&1 / IsFlag4000=(flags>>14)&1 / CountsMatch=unkA8==unkAA / Get3D / GetWorld 等) 読了。
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。テスト用 target は全て削除済み。

## N1 確認 (water 第2取得の無ガード化) ✓ 解消
- 正典本文: `if (GetWorld()->unk2C) { W2C* w = FUN_004371b0()->unk2C; w->unk08 = true; }` — w 無チェック。
- バイナリ自分で objdump: 0x4e3e97 `cmpl $0,0x2c(%eax)` (第1取得の判定。je 0x4e3eab で書込全体を skip) → 0x4e3e9f call 0x4371b0 → 0x4e3ea4 `mov 0x2c(%eax),%eax` → 0x4e3ea7 `movb $1,0x8(%eax)`。第2取得に対する null テストは存在しない。
- 最終形 (vv-236/crate/src/logic.rs water ブロック): 第1取得側 `if h.world_unk2c().is_some()` は正典どおり不変。その内側で `let w = h.world2_unk2c().expect("canon dereferences world2 unguarded"); h.world2c_set_flag08(w);` — expect の発生位置は正典の null 参照位置 (第2取得直後・書込直前) と一致し、その間・前後に余分な呼出は無い。panic 時は後続 (interior 警告・dir 選択等) が実行されない点も正典のクラッシュと一致。それまでの呼出列 (tes_touch → 第1取得) は保存されている。他の無ガード箇所 (prim / portal / avobject / base_ty・base_flag40) と同じ expect 形。

## N2 確認 (名前 "BSX" の保持) ✓ 解消 — 3点とも自分で裏付け
1. 初期化関数 VA 0x00aa5f20 の逆アセンブル: 0xaa5f42 `push $4` → call 0x86b930 (確保) → 0xaa5f5e `push $0xe89948` → call 0x8242a0 (文字列プール化) → 0xaa5f68 `mov %eax,(%esi)` → 0xaa5f6d `mov %esi,0x116d6e0` (DAT_0116d6e0 へ格納)。
2. .rdata 実バイト: VA 0xe89948 = fileoff 0xa88348 (.rdata VMA 0xd9b000 / fileoff 0x999a00 で換算) の実バイト = `42 53 58 00` = "BSX\0" (python で自分で読取)。
3. 正典別ファイル f3blk_00aa0000_o2.cpp 行11341–11343: `DAT_0116d6e0 = new NameHolder("BSX");` の同定済み記録。
- 最終形: types.rs に `pub const GEOM_NAME: &str = "BSX";`、host.rs の seam が `geom_extra_flags(node, name: &'static str)` と名前引数を運び、logic.rs の正典呼出位置 (else 側末尾、`ref->v1d0()->FUN_00824a50(DAT_0116d6e0)` に対応する位置) で `h.geom_extra_flags(node, GEOM_NAME)` と渡している。hold コメントは撤去されている。

## 不変部分の保存確認 (D1/D2/D4/D5・panic等価)
- vv-208↔vv-236 の tree diff (自分で実行): 変更は N1 の expect 化、N2 の定数＋seam引数＋呼出、パッケージ改名、テスト2件追加のみ。他ファイル・他箇所は無変更。したがって RA-212 が合格とした要素はバイト単位で保存されている。加えて要素レベルで自分でも再確認:
  - D2 呼出回数 (自分の disasm ra-226/disasm_004e3dc0.txt): FUN_00501cc0 ×2 (0x4e3e53/0x4e3e61、通知→再取得→unk28=true の順も logic 側一致) / FUN_004120f0 ×2 (0x4e3f5b/0x4e403f) / FUN_00424ee0 再評価 ×2 (0x4e430a/0x4e433f、logic 側も check_a を2箇所で評価) / vtable+0x1d0 ×2 (0x4e43ff/0x4e441c、logic 側も geom_node 2回取得) / FUN_0076ff40 ×5 (0x4e44cd/44e1/44f5 = index0×3、0x4e452e/4542 = index1×2) / GetWorld (0x410f00) と FUN_004371b0 の別呼出分離。
  - D4: water 書式文字列 (fileoff 0x9cc448 の実バイトが WATER_FMT と完全一致、自分で読取) と引数順 (refID, cellID, v130()) / "Portal Shared Geometry" (fileoff 0x9cc42c 実バイト確認) / 割当サイズ push 値 0xEC@0x4e3fa1・0x10@0x4e3fcf・0xC4@0x4e4107・0xFC@0x4e4247 が SIZE_* と一致 / フェード格納群 (0x4e4609 flds 0xf4fa44、0xb4dc44 の実バイト 9a99993f = f32 1.2 = FADE_START を自分でデコード、0x4e4618/1f/26 で unkCE=0・unkCF=0・unkD0=1) / ノード側格納 (0x4e4597 flags30|=0x8000、0x4e45ab movl $6,0xc4) / else 側 fade 初期化引数 (0x4e45d4–45e3: DAT_0107a224->unkAC, fade) / G50 Pt2=(center.x, center.z) / G58 dest 格納の添字別分離 (portal_dest[i])。
  - D1/D5: logic.rs の分岐チェーン順序 (v100 → G4c → G54 → G58&&!flag4000 → G50 → G5c → check_a&&ty0x1e → check_a||prim の switch(0xe/default) → ty0xd → else 内 0x25/v224/0x1e-pred/geom → 設定 lookup → named(3))、短絡順序、後段 (check_b → type0x23 の head 格納＋notify64 → dir 付随処理) は正典本文と一致。inline 実体 (types.rs) もプリアンブルと一致。
  - panic 等価: 既存の expect 群 (prim/portal/avobject/base) は不変で、発生位置は正典 null 参照位置と一致し前段の呼出・副作用は保存。新規 N1 expect も同形。計算トレースとして等価と判定。

## テスト再実行の実測 (自分のスクラッチコピー ra-226/crate-test、flock -w 1800、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、終了後削除。実ログ ra-226/test-fixed.log)
- 修正形: **22 passed / 0 failed** (VV-236 の主張と一致。新規 water_second_fetch_null_panics / geom_name_arg_carried_to_call とも ok)
- 自分の mutant (スクラッチコピーのみ):
  - M-N1-own (water 第2取得を if-let ガード形に戻す): **21 passed / 1 failed** — water_second_fetch_null_panics が FAILED ✓ 弁別成立
  - M-N2-own (呼出位置の名前引数を "XXX" に差し替え): **21 passed / 1 failed** — geom_name_arg_carried_to_call が FAILED ✓ 弁別成立
- 判定根拠は上記要素トレース＋バイナリであり、テスト全緑は根拠にしていない。

## 過去レーン記録への訂正
- なし。RA-212 の N1/N2 の根拠記述 (アドレス・バイト・行番号) は自分の確認と全て一致した。VV-236 の修正主張 (変更箇所・テスト実測 22 passed・mutant 弁別) も自分の再実行・diff と一致した。
