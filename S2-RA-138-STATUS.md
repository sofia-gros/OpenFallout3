# S2-RA-138 状態 — VV-128 実装22行 (f3blk_00520000_o2.cpp) の独立再照合

- レーン種別: 独立再照合（判定のみ。実装なし。台帳フリップなし）
- 正典: `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp`（読み取り専用）＋ バイナリ `work/p3/Fallout3.exe`（v1.7.0.3）。VV-128 のメモは主張として扱い、正典本文とバイナリから独立に要素トレースした。
- 成果物: `ra-138/verdicts.tsv`（22行全行）＋ `ra-138/canon/`（正典抜粋22行分）＋ `ra-138/test-log.txt`（自前実行のテスト実ログ）

## 判定結果: PASS 19行 / MISMATCH 3行

### MISMATCH (3行)

1. **0x00538eb0（最優先行）— 完了判定のモデル化が正典の計算と一致しない。**
   - 継ぎ替え自体は一致: head が次ノードの item/next を再利用、次ノードは next=0 化→destroy→pool-free の順、次が無ければ head の item を 0、object への enabled/apply フラグ更新と change 通知 0x80000000（バイナリ 0x538fd6 で push 0x80000000 を確認）、ループ後の head 自身の destroy→pool-free。
   - しかし完了判定: 正典は継ぎ替えの前後で毎回 `pending->FUN_00645c20()` を呼ぶ（バイナリ 0x538f4b とループバック 0x538fe1 の call を確認）。バイナリ 0x645c20 の実体は **`(node->next==0 && node->item==0)` というノードの現在フィールドから導出される判定** で、状態フラグではない。
   - 実装は独立した `QueueNodeState.done: bool` フィールドを保持し、継ぎ替え操作はこれを一切更新せず、同じ計算を行う生産者（シーム）も存在しない。done=false で開始すると正典が終了する入力でも実装は古いフラグを読み続けて item クリア後に panic し、done=true で開始すると正典が行う処理を飛ばす。実装側の唯一のテストは done=true を事前設定しており、この乖離を隠している。→ シーム折り畳み不成立、MISMATCH。
2. **0x00532550 — notify 経路の型が正典と違う。** 正典の axis は signed char で、バイナリ 0x53263d は notify (FUN_006f2050) へ渡す際に `movsbl`（符号拡張）し、値については 0x532642-0x53264f で float を load して `fstpl`（double へ昇格して格納）する。実装は axis を u8 で抽出し、notify クロージャも f32 を取るため、符号拡張も double 昇格も実装内で行われていない（0x00536aa0 では `value as f64` と明示していたのと対照的）。直接 apply 経路（unsigned char, float）は一致。差異はカウンタ>1 の notify 経路に限定。
3. **0x0052a230 — linked 経路の null 可能性が落ちている。** 正典の active 分岐は `actor = reinterpret_cast<BGSTalkingActivator*>(self->linked->base)->FUN_004a7c60()` で、戻り値が null の場合は `if (actor)` で speak を呼ばない。実装の `linked_base_actor` は素の usize を返し無条件に Some で包むため、正典が speak しないケースでも speak が呼ばれる。抽出戻り値の無視、非 actor / creature 分岐は一致。

### PASS (19行)

00525fa0 / 00527fb0 / 0052c610 / 0052cf70 / 0052fb00 / 0052fe90 / 005309c0 / 005334e0 / 00533540 / 00533840 / 00534a20 / 005355c0 / 00536740 / 00536aa0 / 00537e30 / 00539d20 / 0053b5e0 / 0053dd40 / 0053f390

- 型・精度の争点はバイナリで裏付け済み:
  - 00536740: バイナリ 0x5367f2 `fildl`（整数）→ 0x00dbeb78 の double 定数を `fldl`（LE バイト 0000000000e06f40 = **255.0** を機械デコード）→ `fdivr` → `fstps`（float 化）。実装の `(value as f64 / 255.0) as f32` は正典のキャスト位置と一致し、入力 0..255 全域で x87 拡張精度→float と Rust の f64→f32 に二重丸め差異が無いことを全数確認した。範囲判定の && 連鎖順序もバイナリで一致。
  - 00536aa0: バイナリ 0x536aed `flds` → 0x536afa `fstpl`（double 昇格）、定数 0x116c を push。実装の `value as f64` はこの昇格を再現している。
- VA と実装関数の対応は全行、正典ヘッダの VA と照合済み。

## 実測テスト結果（自前実行、実ログ ra-138/test-log.txt）

- 実行: VM 上で `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/ra-138/target`、rustup ツールチェーン 1.99.1 の cargo で `cargo test`（vv-128/crate）。
- 結果: **6 passed; 0 failed**（統合テスト6件、単体テスト0件、doc-test 0件）。VV-128 の申告と一致。テストの緑は判定根拠に使っていない（特に 00538eb0 のテストは done=true 前提で乖離を隠す）。
- テスト後に ra-138/target は削除済み。

## その他

- PC には触っていない。鍵素材には触っていない。/tmp は使っていない（作業は全て ra-138/ 内）。
- 台帳（ledger）は変更していない。
