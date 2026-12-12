# S2-RA-109 STATUS — 独立再照合 f3blk_004a0000_o2.cpp (VV-98 一致 264行)

開始: 2026-12-08 01:20 JST 指示
正典: src/f3staging/f3blk_004a0000_o2.cpp (読み取り専用)
方法: 一次記録を主張として扱い、正典本文で自分の要素トレースを作成。if 範囲は文単位・括弧対応で確認。精度は正典型宣言＋バイナリ格納幅で裏付け (本文とバイナリが食い違えばバイナリ優先)。seam 化は同一計算の生産者が実経路上にある場合のみ一致とした。

## 判定結果 (完了: 264/264)
- **PASS 261 / MISMATCH 3 / 保留 0**
- 判定根拠の全行分: `~/workspace/openfallout3/ra-109/verdicts.tsv`
- 内訳: B136 107 (PASS 106 + MISMATCH 1) / wv-d 3 (PASS 2 + MISMATCH 1) / reatk 12 PASS / cparent rest 7 PASS / wv-f4a g1〜g11 135 (PASS 134 + MISMATCH 1)
- records 系: 004b5010 は正典ロードボディとの構造比較を自分の目で行い一致 (チャンクループ、DATA の二重 swap 相殺、DNAM 上位半分、BMDT version<11 旧/新分岐、両分岐後の unk78 &= 0xef)。VV-98 の divergent 10 行との切り分けは妥当と確認。

## MISMATCH (独立判定で VV-98 の一致を覆したもの)
- 004bbc10 (B136 random normalize_point): 添字 (bits>>16) は bits への 0x800000 OR 後で最大 0xFF (バイナリ 0x4bbc51-6c で確認)。正典テーブルは 0x108f4a8 (units.json: ?g_sqrtTableBBC@@3PAIA) 経由の実行時初期化で 256 要素前提だが、下書きは &[u32; 128] で 128..=255 がパニックする定義済み経路がある (例: |p|^2=2.0 で指数奇数→添字 0x80)。修正仕様: テーブル型を [u32; 256] (または長さ 256 以上のスライス) に変更。
- 004ac9e0 (wv-d und_4ac9e0): 正典 flags は owner+0x18 (バイナリ 0x4acc77: testb $0x10, 0x18(%edi)) だが下書きは owner.word(0x00) & 16。bound セレクタも正典は arg+0x20 のポインタ有無 (バイナリ 0x4acbb4) だが下書きは arg.word(0x00)。修正仕様: flags は +0x18、bound 選択は arg+0x20 相当で判定。
- 004a2160 (wv-f4a g3 angle_from_z): 正典は (float)acos(x) (バイナリ: 商を f32 格納後、倍精度 _CIacos 0xc042f0 を呼び fstps で狭化)。下書きは f32::acos で演算型が異なる (1 ulp 差が出うる)。修正仕様: (input.x as f64).acos() as f32 に変更。

## スコープテスト (自分の手で実行し実読、flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、--offline、実行後 target は削除済み)
- wv-f4a クレート: **61 passed / 0 failed**
- reatk (b1_25_4a0000): **15 passed / 0 failed** (VV-98 の主張 14 とは異なるが、こちらが実測)
- cparent: **65 passed / 0 failed** (VV-98 の主張 64 とは異なるが、こちらが実測)
- b136 fo3_esm: **420 passed / 0 failed** (10 スイート合計: 358+9+1+25+6+8+5+6+2+0)
- wv-d fo3_gamebryo_core: **1200 passed / 0 failed**
- 実行経緯: 当初は共有 flock を他レーン (VV-100 等) が長時間占有し、flock 待ちタイムアウト (1800 秒) が 3 回発生したが、占有解消後に全クレートを実行完了した。ログ: `ra-109/testlogs/`
- テストは参照情報であり、判定根拠には使っていない (全緑でも一致の証拠にはならない)。
