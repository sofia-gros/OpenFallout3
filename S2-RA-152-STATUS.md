# S2-RA-152 STATUS — 独立再照合 f3blk_006e0000_o2.cpp 2行（006f9560／006f9d30、VV-141修正形）

- 担当: RA-152（独立再照合、実装者ではない）
- 正典: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp
- バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（実測一致）

## 結果（完了）: 2行とも PASS

| VA | 判定 |
|---|---|
| 006f9560 | PASS |
| 006f9d30 | PASS |

判定根拠の全文: ~/workspace/openfallout3/ra-152/verdicts.tsv

## 独立検証の実測
- 文字列: VA 0x00de3790 → PEセクション解析で .rdata オフセット 0x9e2190 を自算出。LE u32ワード列から再構成し NUL(0x9e21d1)まで65バイト機械一致 = `Interface\Icons\Message Icons\glow_message_vaultboy_surprised.dds`（単一バックスラッシュ）。実装Rustリテラルを自前アンエスケープし機械比較 → 一致。旧vv138（48文字）は不一致も確認。ログ: ra-152/logs/binary_decode.txt, mechanical_compare2.txt
- 浮動定数: VA 0x00dbcbd0 → オフセット 0x9bb5d0、00 00 00 40、LE u32=0x40000000、f32=2.0
- 表示呼出の引数順: 自前objdumpのpush列から正典 FUN_0061b850(DAT_00f64e84,0,文字列,0,2.0) と一致を確認。条件部（active先行評価、busy→false、double比較）も一致
- 006f9d30: 自前objdump（ra-152/logs/disasm_006f9d30.txt）と正典で全分岐（first真／slot135真偽×Present・Missing・Absent／cond→slot104(0)）をトレースし修正形と全分岐一致。正典の括弧深度機械走査で if(r) ブロックが47728行で閉じることを確認
- 差分範囲: diff -r vv-138/crate vv-141/crate の src 差分は part03文字列1行＋part04コメント3行・cond分岐2行のみ、追加は tests/vv141.rs のみ。他src不変＝PASS 83行の範囲に変更なし（ra-152/logs/diff_vv138_vv141.txt）

## テスト（自分で実行、判定根拠にはしていない）
- flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/ra-152/target（実行後削除済み）、toolchain 1.99.1 直接パス
- 結果: smoke 4 passed + vv141 5 passed / 0 failed（lib 0、doc 0）。ログ: ~/workspace/openfallout3/ra-152/logs/cargo-test.log
