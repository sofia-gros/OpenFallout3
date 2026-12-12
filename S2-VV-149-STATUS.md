# S2-VV-149 状態（精度残差修正）
対象: f3blk_00600000_o2.cpp VA 0061a9e0 の1行（RA-159 MISMATCH）
正典: f3_decomp/src/f3staging/f3blk_00600000_o2.cpp L7828-7831
バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（自分で実測一致）

## 所在の食い違い（要報告）
-  brief は対象を reatk-d/big_b.rs としていたが、実測では問題の行
  `provider() / frame_height as f32` は wv-b09 クレート
  src/counters_aspect.rs の cached_ratio（L110）にのみ存在する。
  reatk-d/big_b.rs は 0061fef0（PASS確定）側で当該行を含まない。
  よって修正は wv-b09/counters_aspect.rs の cached_ratio 1行に閉じる。
  後継コピーは vv-149/ に wv-b09＋reatk-d 両クレートを作成（reatk-d は不変確認用）。

## 自分の裏付け（実施済み）
- [x] objdump 0x61a9e0: 0x61aa1c call 0x61e2a0 → 0x61aa21 fstps 0x4(%esp)
  （provider戻りを32bit格納）→ 0x61aa25 flds → 0x61aa29 fidivl 0xf4cc50
  （除数 int32 を丸めず拡張精度へ）→ 0x61aa2f fstps 0x1075af8（f32格納）
- [x] provider 本体 0x61e2a0: 全格納 fstps（戻り f32）。正典 L7830 の
  double 宣言とはバイナリ優先で f32 が正（RA-159 主張と一致を自証）
- [x] 定数機械照合（.rdata: VA-RVA 0x99b000/fileoff 0x999a00）:
  double 1280.0 @VA 0xe03440 fileoff 0xa01e40 LE 0000000000009440
  float 960.0 @VA 0xe03784 fileoff 0xa02184 LE 00007044
- [x] 反例の有理数/機械計算: provider=3209.258056640625(f32), h=152298089
  新形 (f64/f64)->f32 = 2.1072215531603433e-05 bits 0x37b0c43d
  旧形 provider/(h as f32) = 2.107221371261403e-05 bits 0x37b0c43c → 弁別あり

## 修正（vv-149/wv-b09-crate/src/counters_aspect.rs、cached_ratio）
- 旧: `let v = provider() / frame_height as f32;`
- 新: `let v = (provider() as f64 / frame_height as f64) as f32;`
  （provider は f32 のまま f64 へ正確に拡張、除数 int32 も f64 へ正確に
  変換＝fidivl の拡張精度ロードと一致、商は fstps 相当の f32 格納）
- 同関数の doc コメントを fidivl トレースに合わせて更新。
- 境界テスト追加: cached_ratio_large_height_uses_unrounded_divisor
  （provider=3209.258056640625, height=152298089 → 新形 bits 0x37b0c43d、
  旧形 bits 0x37b0c43c と弁別を同一テスト内で assert）

## テスト実測（裏付けのみ、判定根拠は要素トレース）
- wv-b09: 22/22 passed（従来21＋新規1）。ログ vv-149/test-wvb09.log
- 弁別確認: 同テストを旧形に戻したスクラッチコピーへ当てると FAILED
  （left 0x37b0c43c ≠ right 0x37b0c43d、exit 101）。ログ vv-149/test-discrim-oldform.log
- reatk-d（不変コピー）: 34/34 passed。ログ vv-149/test-reatkd.log
- 実行条件: VM、flock -w 1800 ~/workspace/.cargo-build.lock、
  CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、実行後 target 3件とも削除済み。
  cargo は rustup toolchain 1.99.1 の絶対パスで起動（PATH 未登録のため）。

## diff 範囲
- vv-147→vv-149 のソース差分は counters_aspect.rs のみ:
  doc コメント（同関数）＋コード1行＋追加テスト1件。
- reatk-d は src 完全一致（diff なし）→ 0061fef0／big_b.rs 不変。
  00606fa0 側（misc_small.rs 等）も diff なし → PASS確定行は全て不変。

## 進捗
- [x] 資料・所在確認、正典・バイナリ独立確認
- [x] vv-149 へコピー、1行修正＋境界テスト追加
- [x] テスト実行（VM, flock, 専用 target、後削除）
- [x] diff 範囲確認（対象行＋テストのみ、他行不変）
台帳フリップなし、PC 未接触。完了。
