# S2-WV-B06 STATUS — WV-B06 下書きレーン (canon f3blk_00420000_o2.cpp, wave-B-06)

## 既着地照合 (2026-12-07)
- 候補: 434 行 (step2-scratch-recount/wave-B-06.tsv)
- 既着地: 424 行 — 内訳 (wave内): reatk-b1-420000 base 98 / a 92 / b 64 / c 42 / d 21
  (各 MAPPING 着地節 + S2-REATK-B1-420000D-STATUS 表) + nextwave-b132 implemented.txt 107。
  相互重複 0。ファイル全体の着地記録 324 行 (reatk 5レーン合計, wave外含む) と整合。
- 確定対象: 10 行 → step2-scratch-wv-b06/targets.tsv

## 下書き着地: 10/10 行 (named-hold 0)
| VA | 下書き関数 (fo3_gamebryo_core::wv_b06) |
|---|---|
| 00422820 | ByteFlagHolder::set_lowest_flag (u8: if enabled |=1 else &=0xfe) |
| 00422840 | SecondBitOwner::second_bit ((flags>>1)&1) |
| 00422850 | ByteSecondFlagHolder::set_second_flag (u8: if set |=2 else &=!2) |
| 00422870 | ThirdBitStub::third_bit ((flags>>2)&1) |
| 004229d0 | ShortFlagOwner::set_lowest_flag (u16: if enabled |=1 else &=0xfffe) |
| 004229f0 | ShortHighFlagHolder::set_high_flag (u16: if set |=0x200 else &=!0x200) |
| 00423840 | ValueOwner::value_or_zero (data あれば value, 無ければ 0) |
| 00432c90 | WordFlagHolder::set_lowest_flag (u32: if set |=1 else &=!1) |
| 00432f50 | global_value_or_zero (グローバル所有者を引数シームでモデル化) |
| 0044edb0 | TexturePair::first_entry (first を返す; B132 の markerless hold を台帳記録で同定) |

- スクラッチ: step2-scratch-wv-b06/crate/ (wv_b06.rs + wv_b06_tests.rs, テスト10件)
- 命名 grep (逆コンパイル由来識別子): 配置先で 0 件。

## FIN配置
- クローン: vm-drafts/wv-b06 (branch wv-b06), コミット **986df85** 1件のみ
  (配置先 mod.rs はスクラッチ本体とバイト同一 + テストモジュール宣言行のみ追加、
  テストファイルは use 行のみモジュール階層に合わせて調整)。

## スコープテスト (1回のみ)
- `cargo test -p fo3_gamebryo_core` (flock 取得1回, CARGO_BUILD_JOBS=2,
  private target): **1023 passed / 0 failed** (うち本レーン 10 件)。
- テスト後 private target 削除済み。FULLTEST は回していない。
