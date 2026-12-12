# S2-RA-150 状態 — f3blk_006e0000_o2.cpp 5行 独立再照合 (VV-137 修正形)

- 対象: 006f2050 / 006e0670 / 006e06d0 / 006e0750 / 006e18e0
- バイナリ md5 cca1519163124089e768cfe336c416a5 一致を自分で確認
- 正典・バイナリ(objdump)・文字列(.rdata バイト列) を自分で実読済み
- 復号 006d6cd0: 0x800000 ビット無しでは表引き 006cdfb0 (map 引き、ミス時 0、
  FUN_0043be40(value>=0xff000000) はこの経路では値域上 常に偽) を返すことを
  正典+バイナリで確認 → decode_ref_id の恒等写像は観測可能な差異
- 進行中: 差分範囲確認、テスト実測

## 結果 (完了)
- 006f2050 PASS / 006e0670 MISMATCH / 006e06d0 MISMATCH / 006e0750 PASS / 006e18e0 PASS
- MISMATCH 2件の原因は共通: decode_ref_id が表引き 006cdfb0 を欠く恒等写像で、
  read_ref_id / read_ref_id_flag の戻り値・出力・信号が非マーカー値で正典と異なる
- 差分範囲: 実 diff で確認 — crate 側は m05.rs のみ、BASE fo3_save 側は buffer.rs のみ
  (BASE workspace の最小化に伴う Cargo.toml/lock 差分と他クレート欠落は VV-137 の申告どおり構成差)。
  既存テスト本体の変更なし (追加のみ) を patch で確認
- 自分で実行したテスト (flock 直列化、CARGO_BUILD_JOBS=2、専用 target、実行後削除済み):
  crate 全緑 (5+10件) ra-150/logs/crate-test.log、fo3_save 全緑 (25+5件) ra-150/logs/base-test.log
  ※緑は判定根拠にしていない (MISMATCH 2件のテストは恒等写像を期待値にしているため緑でも不一致)
- 台帳フリップなし。PC 未接触。
