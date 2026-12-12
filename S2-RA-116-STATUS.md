# S2-RA-116 STATUS — VV-106 修正3行の独立再照合 (f3blk_004a0000_o2.cpp)

開始・完了: 2026-12-08 03:03 JST 指示
判定者: RA-116 (VV-106 とは独立。VV-106 の修正内容・テスト結果・記録は主張として扱い根拠にしていない)
正典: f3_decomp/src/f3staging/f3blk_004a0000_o2.cpp (読み取り専用)
バイナリ証拠: ~/workspace/openfallout3/work/p3/Fallout3.exe を objdump で自分で逆アセンブル
出力: ~/workspace/openfallout3/ra-116/verdicts.tsv

## 判定結果 (全3行)
- 004bbc10: **PASS** — sqrt_table [u32; 256] 化。添字到達範囲 0..=255 を bits 加工順序 (mask 0x7FFFFF → 奇数指数で 0x800000 を OR → >>16) から独自再導出。バイナリ 0x4bbc47/51/60/66 で and/or/テーブルポインタ 0x108f4a8/shr を確認。
- 004ac9e0: **PASS** — flags は owner+0x18 (Owner4ac 宣言順算術: 6ワードの次 / バイナリ 0x4acc77 testb $0x10,0x18(%edi))、bound 選択は arg+0x20 (Arg4ac 宣言順算術: 8ワードの次 / バイナリ 0x4acbb4 mov 0x20(%edx))。r は Bound4ac +0x0c。
- 004a2160: **PASS** — (input.x as f64).acos() as f32。丸め位置 = 商の f32 格納 (0x4a218a fdivs + 0x4a218e fstps) → 倍精度 _CIacos (0x4a2196, 0xc042f0) → fstps 狭化 (0x4a219b)。正典本文の型宣言とバイナリ格納幅は一致 (食い違いなし)。

## 方法メモ
- if の範囲は全件括弧対応で機械的に確認 (004bbc10 の単一文 if、004ac9e0 の3代入ブロック)。
- 対象コードの現 HEAD が指定コミット (b136 266ed08 / wv-d 88d7267 / wv-f4a 9cdd117) と一致し作業ツリー clean であることを git log/status で実測。
- テストは判定根拠にしていない。RA-116 自身はテストを実行していない (未実測)。

## 命名監査
- 対象3ファイル (nw_b136_random.rs / wvd3_d.rs / wv_f4a_g3.rs) 全体および3コミットの追加行に、逆コンパイル由来の識別子 (FUN_ / DAT_ / Cls_ 等) は **なし**。
- 既存の und_<VA> 関数名と VA 付き doc コメントは下書き群全体の従来命名であり、VV-106 の修正で新たに導入されたものではない (指摘対象外として記録のみ)。
