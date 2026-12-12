# S2-RA-123 状態 (RA-123 / 0065e9f0 VV-114 修正の独立再照合)

- 実施: 2026-12-08。判定者≠実装者。VV-114 の修正内容・テスト結果・記録は主張として扱い根拠にせず、正典本文と修正後コードから独立に再判定した。
- 対象: 0065e9f0 (quick_menu_cycle)。正典 `f3_decomp/src/f3staging/f3blk_00640000_o2.cpp` 27701–27737行、実装 `vv-112/crate/src/m5.rs` quick_menu_cycle。

## 判定: PASS
- 詳細根拠は `~/workspace/openfallout3/ra-123/verdicts.tsv` の 0065e9f0 行。
- 要点: 対象大域は float 宣言 (本文27687行)＋隣接大域とのアドレス差4バイトで格納幅を二重に裏付け。括弧対応を機械確認し 27721行が単文 if であることを確認。修正後コードは double 和→float 格納→その格納値で >1.0 判定・-1.0 を行い、prop.f7c へは加算前の float 値を書く形で正典と要素一致。独立数値シミュレーションでも正典形の判別値 (0.9f→格納1.0、10回蓄積→2^-23) を再現し、実装の式が同形であることを確認。
- 命名監査: m5.rs (およびクレート src 全体) に FUN_/DAT_/Cls_ 由来識別子は 0件。

## テスト (判定根拠ではなく裏付けのみ)
- 自分で実行: `flock -w 1800 ~/workspace/.cargo-build.lock`、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/ra-123/target (終了後削除済み)、cargo は rustup toolchain 1.99.1 の bin を PATH に追加、`cargo test --offline quick_menu`。
- 結果: 2 passed / 0 failed (48 filtered out)、終了コード0。実ログ: ~/workspace/openfallout3/ra-123/test-quick.log を実読。実行後 cargo プロセスの残存なし (正常終了)。
- FULLTEST は実行していない。PC側ツリー・凍結ペイロード未接触。作業ファイルは ra-123/ 配下のみ、/tmp 未使用。
