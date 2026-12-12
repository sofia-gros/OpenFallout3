# S2-RA-160 状態（独立再照合）
対象: f3blk_00600000_o2.cpp 1行 VA 0061a9e0（VV-149 修正形）
正典: f3_decomp/src/f3staging/f3blk_00600000_o2.cpp
バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（自分で実測一致）

## 進捗
- [x] 開始、RA-159／VV-149 記録の読解（主張として扱う）
- [x] バイナリ md5 自分で確認（一致）
- [x] 正典テキスト確認: L7828-7831（SmallRatio、double 宣言／int DAT_00f4cc50、static float DAT_01075af8）、provider 正典 L14149-14153（float 戻り）
- [x] 自前 objdump: 0x61aa06 test guard 0x1075afc／0x61aa1c call 0x61e2a0／0x61aa21 fstps（f32格納）／0x61aa25 flds／0x61aa29 fidivl 0xf4cc50／0x61aa2f fstps 0x1075af8。provider 0x61e2a0 は全格納 fstps、定数 fmull 0xe03440・flds 0xe03784（ra-160/my-61a9e0.txt, my-61e2a0.txt）
- [x] 定数機械照合（.rdata VMA 0xd9b000/fileoff 0x999a00）: double 1280.0 @VA 0xe03440 fileoff 0xa01e40 LE 0000000000009440、float 960.0 @VA 0xe03784 fileoff 0xa02184 LE 00007044
- [x] VV-149 修正形: cached_ratio の `(provider() as f64 / frame_height as f64) as f32`（wv-b09/src/counters_aspect.rs）。diff vv-147→vv-149 は同ファイルのみ（doc＋1行＋追加テスト1件）、reatk-d は diff なし → 00606fa0／0061fef0 不変
- [x] 全値域検討: 反例を有理数で再計算（q=13145121/623812972544、round24(round53(q))=round24(q)=0x37b0c43d=2.1072215531603433e-05、旧形 0x37b0c43c）。有理数 sweep 104,225件（ランダム全域＋境界＋中点敵対）＋subnormal 11,000件で round24(round53)=round24(直接)=round24(round64) 不一致0件 → PC=53/64 どちらの fidivl 解釈でも一致。Rust 実測で境界意味論も一致（H=0: ±inf、0/0→0xffc00000、inf、±0、i32::MIN、subnormal 最小）
- [x] テスト自分で実行・実読: wv-b09 22/22、reatk-d 34/34（flock、専用 target、実行後削除。ログ ra-160/test-wvb09.log, test-reatkd.log。判定根拠には不使用）
- [x] 判定記録: **0061a9e0 = PASS**（ra-160/verdicts.tsv）。VV-149 修正形 (provider() as f64 / frame_height as f64) as f32 は fidivl 経路と全値域で要素トレース一致。
台帳フリップなし、PC 未接触。完了。
