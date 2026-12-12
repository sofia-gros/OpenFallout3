# S2-VV-161 状態 — f3blk_00620000_o2.cpp RA-172 MISMATCH 11行修正
- 開始: 2026-12-08 12:02 JST
- バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5 (自分で確認済)
- 作業コピー: ~/workspace/openfallout3/vv-161/crate/ (vv-159/crate の後継コピー、元ツリー無編集)
- 修正済み: 11/11 (コード反映済み、テスト検証中)

## 自分で確認した証拠 (裏付け済み)
- 定数 (LE デコード): 0xe033d8=960.0, 0xe03440=1280.0, 0xdb7de8=0.5, 0xe038d8=0.6544984579086304
- 00620be0 バイナリ 0x620c98 fdivrp → 0x620c9a fmull [0xe033d8]、fstps は最後のみ (0x620cae)。0x620cef/0x620cf1 も同形 (1280.0)
- 006218a0 バイナリ 0x621b59 fdivrp → 0x621b5b fmull [0xe033d8]、途中 fstps なし。base は 0x621b6d fstps で f32 格納後、flds→fmull 0.5→fstpl (f64)、sin は (float)sin (0x621b8a fstps)、0x621b92 fdivrl で (base*0.5)/sin_f32、fstps。cos も (float)cos 後 fmuls
- 00629280 正典本文: PoolDelete(m13c) と PoolDelete(pool_c) は無条件呼出 (PoolDelete 自体が内部で null チェック)。pool_b の if ガードは正典にもある
- 0062cd50 正典本文: 0x402 分岐で bk が null でも call は b の存在のみでガードされ、bk 無条件で渡される
- 00633290 正典: case18 は `if (!selected) v10(check?1:0);` の後 `selected->...` を使う。v10(0)/v10(1) は case0/case1 相当のディスパッチで selected を確定させる
- 0063ab60 正典: case15 は v10(16,0)/v10(17,0) の後、切替後の selected で find と tiles[9] への (selected != &left)+1 を書く
- 00638b80 正典: GetFont 2回 — 1回目 unk44 の 0xfb9 (lineHeight 用)、2回目 unk60 の 0xfb9 で取得し layout へ渡す。rows 式は unk60 の 0xfbc − unk44 の 0xfb0/lineHeight (現行は tile index 2/1 で対応済みか要確認→済: get_f32(2,0xfbc), get_f32(1,0xfb0) は unk60/unk44 に対応)
- X87 add 欠陥の機序: (m as u128)<<64 同士の和が 2^128 を超えると u128 が巻き戻る (bm+sm overflow)。div 欠陥: q|1 sticky が tie 判定を壊す

## 進捗
- [x] 1. X87 add/div: add は 256bit 窓へ整列し正確な和/差を1回丸め (u128 巻き戻し解消)、div は剰余と除数の比較で tie/sticky を厳密判定 (q|1 解消)
- [x] 2. 二重丸め w4 MenuWidth/Height (00620590): X87 div→mul→to_f32 の単一丸めへ
- [x] 3. 二重丸め w11 glyph (006218a0): base は X87 連鎖、glyph は (base*0.5 f64)/sin_f32 を X87 除算、cos は f32 化してから f32 乗算
- [x] 4. 選択切替 w5 (00633290/0063ab60): v10 を同一ハンドラへの再帰ディスパッチとして実装し、切替後の selected で find/tiles[9] を処理
- [x] 5. 無条件呼出 w2 (00629280): m13c/pool_c の pool_delete を無条件化。w6 (0062cd50): 0x402 で bk=None でも open_book を呼ぶ (引数を Option 化)
- [x] 6. フォント取得 w7 (00638b80): unk60 (tile 2) の 0xfb9 で2回目の取得を追加し layout へフォントを渡す
- [x] テスト実行 (独立モデル突合含む) — 下記参照

## テスト実測 (裏付けとしてのみ)
- 実行: VM、flock 直列化、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (vv-161/target、実行後削除済み)
- 最終: 46 passed / 0 failed (ログ: vv-161/test-final.log)
- 独立モデル突合 (x87::tests::model_crosscheck_random_and_structured): 動的リム列による有理数モデル (加算は最小指数へ整列、除算は 2^256 拡大して剰余を厳密保持、丸めは落下ビット+剰余の厳密比較) と状態 (neg/m/e) レベルで突合
  - ランダム 60,000 反復 (各演算 有効件数 50,000 以上を assert で保証): add/sub/mul/div 不一致 0
  - 構造的: 仮数6種×6種×指数差14種 (0,1,2,63,64,65,66,100,127,128,191,192,193,260) ×符号4組合せ = 2,016 組合せ × add/mul/div 不一致 0、subnormal f32 入力 (bits 1, 0x7fffff, 0x800000 等) でも不一致 0
  - RA 反例: 3+3.0=6、1.5+1.5=3、div 状態例 m=11130505372349818956、0063f530 例 → 0x4d80ac9e、0063f510 例 → 3、すべて一致
- 弁別確認: 旧 X87 実装に戻すと f510/f530 の RA 反例テストが落ちることを実測 (vv-161/test-oldform.log、2 failed)。復元後に再実行し全緑を確認
- 途中の失敗と修正: add 窓の最上位桁上がり落ちを2回検出して修正 (窓を320bit化し予備リムを確保)。失敗ログは vv-161/test1.log, test2.log に残置

## 差分範囲
- 変更ファイルは x87.rs, w1.rs (テスト追加のみ), w2.rs, w4.rs, w5.rs, w6.rs, w7.rs, w11.rs の8件のみ。w3/w8/w9/w10, lib.rs, Cargo.toml は無変更 (diff -rq で確認)。各ファイル内の変更も対象関数とそのテスト内に限定
- 台帳フリップなし・PC未接触・鍵素材接触なし
- 完了: 2026-12-08
