# S2-RA-141 状態 — VV-132 処理5行 (f3blk_00520000_o2.cpp) の独立再照合と争点確定

- レーン種別: 独立再照合 (判定のみ、実装なし)。RA-136 の指摘・VV-132 の反証は全て主張として扱い、正典テキスト実読とバイナリ機械語で独立検証した。
- 検証個体: Fallout3.exe md5 `cca1519163124089e768cfe336c416a5` (RA-136 / VV-132 と同一個体)。正典: `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp` 実読。
- 成果物: `ra-141/verdicts.tsv` (5行全行)、`ra-141/test_ra141.log` (自前実行のテストログ)。

## 判定結果

| VA | 判定 | 要点 |
|---|---|---|
| 00529ae0 | **PASS** | バイナリ 0x529b0c で親 +0x0C の32ビット読み→値スロット格納→0x529b19 評価 worker 呼出を確認。修正実装は Option<u32> でフィールド値を代入してから評価する形になり一致 |
| 0052aae0 | **バグ修正済み確定可** | 印字値は設定後の値 (gold & 0xFFFF) に修正され通常差異は解消 (setter 0x44f8e0 の +0x3A 16ビット書込み、本体 0x52ab87 の設定後 movzx 読みを自ら確認)。残差異は npc==null 時のクラッシュ経路回避のみ: 0x52ab2c→0x52ab6f→TLS 通過時 0x52ab87 で VA 0x3A 読みのアクセス違反という正典由来クラッシュ (種別「クラッシュする」) を正典側証拠で確認済みのため、特殊扱い確定可 |
| 0052b400 | **PASS (争点確定: VV-132 が正しい)** | 正典1行文の括弧対応を機械確認: 印字は if(actor){...} の内側。バイナリ 0x52b457 test esi,esi; je 0x52b4a4 で actor==null なら TLS 検査 (0x52b484)・印字 (0x52b49c) ごと飛ばすことを確認。RA-136 の「actor の有無によらず出力」は誤り。現行実装 actor_present && tls_debug が正典・バイナリ双方と一致 |
| 00534140 | **PASS** | バイナリ 0x5341aa でフォーム本体を push し ecx=actor で worker 0x551350 呼出、戻りは 0x5341b8 fild で double 化を確認。修正実装はフォーム本体識別子を運び reaction(対象, フォーム本体) を取る形で、実経路に生産者あり |
| 00536b30 | **PASS** | バイナリで vtable+0x100 (可否, actor のみ) / +0x490 (ランク取得, perk push) / +0x488 (追加, perk と u8 截断ランク+1)、最大ランク perk+0x3A 比較を確認。修正実装は対象本体・特典本体を引数に取りダミー 0 を廃止、wrapping_add が cl 演算と一致 |

## 差分範囲の確認

- `diff -rq vv-132/crate-original vv-132/crate`: 変更は part04.rs / part09.rs / part11.rs の3ファイルのみ。0052b400 のある part02.rs は無変更 (VV-132 の「コード変更なし」主張と一致)。対象5行以外の行への影響なし。

## 実測テスト結果

- 実行: VM、`flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/ra-141/target`、rustup 1.99.1 の cargo で `cargo test --offline` を自前実行しログ `ra-141/test_ra141.log` を実読。テスト後 target は削除済み。
- 結果: **26 passed; 0 failed** (単体26件、doc-test 0件)。VV-132 の報告と同数。テストの緑は一致の証拠ではなく回帰確認としてのみ扱った (判定は全て要素トレースによる)。
- 台帳フリップはしていない。PC には触っていない。鍵素材には触っていない。/tmp は使っていない。

## STATE: DONE
- 5行全行判定済み: PASS 4行 (00529ae0, 0052b400, 00534140, 00536b30)、バグ修正済み確定可 1行 (0052aae0)。MISMATCH 0行。
