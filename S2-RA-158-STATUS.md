# S2-RA-158 状態（独立再照合: f3blk_00600000_o2.cpp、VV-146 の match 195行）

- 最終更新: 2026-12-08（再照合完了）
- 判定済み: **195 / 195（全行完了）**
- 内訳: **PASS 187 / MISMATCH 8**
- 成果物: `~/workspace/openfallout3/ra-158/verdicts.tsv`（全195行: VA／判定／根拠）
- 正典: f3_decomp/src/f3staging/f3blk_00600000_o2.cpp（本体は ra-158/canon_full/<VA>.cpp に全数保存）
- バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（自分で確認済）

## MISMATCH（8件）
1. **00600070**: AlphaProp への `unk18 |= 1`（初期値 0xec は canon ctor 実読で確認）が下書きでは局所変数 alpha_flags の dead store 化し、オブジェクトへ届く生産者がない。
2. **00601de0**: sized delete のサイズ 184（バイナリ実測 0xb8、正典 sizeof とも一致）が下書き held_dtors のサイズ集合 {24,32,68,80,88,160,180,224,268,276,592} にない。
3. **00603740**: サイズ 188（バイナリ実測 0xbc）が同上集合にない。
4. **00603c60**: Virt98 相当呼出が正典2回 vs 下書き touch() 4回。
5. **00605d50**: Hermite y 成分が正典 double 蓄積 vs 下書き f32 計算。
6. **00605ed0**: 末尾代入 `unk18=-1; unk1C=-1; unk40=false;` が下書きに欠落。
7. **00606bc0**: hermite_weights の end_point が f32 演算（正典は double 演算→float cast）。正典ループ内の `parameter = t;` ストアも欠落。
8. **0061bd10**: 書式分岐 %.0f/%.1f（.rdata LE 実測: DAT_00e035c0='%.0f'、DAT_00dc0cd0='%.1f'）、"--"（DAT_00e035c8）、"%s (%i/%i)"（DAT_00e035cc）を下書きが再現せず、format!("{}", wg) 統一・"none"・"{} {} {}" に置換。

## 方法上の確定事項
- 監査の場所欄がヘルパを指す行が4件あり、同一ファイル内の実本体で判定した: 00603400（stream_read_00603400 が本体→PASS）、00606bc0（hermite_segment_length が本体→別理由で MISMATCH）、0060d6e0（height_interpolate が本体→PASS）、0060d9f0（sphere_detour が本体→PASS）。
- バイナリ実測で確定した判定: 00600aa0（0x600af5 fmull m64 + DAT_00dc8040=double 0.6000000238418579→PASS）、00609b20（逆数を fstps で f32 格納後に3成分へ乗算→PASS）、006197c0（Step1/2/3 個別 enabled ゲート＋Step4 の gate 先行・else 入力対・flag=0→PASS）、00602d40（push 0x10c=268→PASS）、006181f0（DAT_00db7de8=double 0.5、f32 でも正確→PASS）。
- 正典内ヘルパ/関連本体の実読で確定: Aggregate 定義（0061ac60→PASS）、FUN_00616350 本体（00616d40→PASS）、FUN_00616490 構築子（00616490→PASS）、FUN_006155c0 構築子（006155c0→PASS）、registry_add_inner / describe_with_three_words / average_window / report_edge / alpha_apply_inner / release_blocks / compare_optional_text / Point3::scaled の各ヘルパ実読（いずれも対象行は PASS）。

## 実測テスト（判定根拠には不使用、ログ実読済み）
flock -w 1800 で直列化・CARGO_BUILD_JOBS=2・専用 CARGO_TARGET_DIR（実行後削除）・toolchain 1.99.1（/home/hatch/workspace/.rustup/toolchains/1.99.1-*/bin/cargo）で対象クレートの `cargo test` を自分で実行:
- step2-scratch-wv-a: 0 passed / 0 failed（テストなし）
- step2-scratch-wv-b09: 19 passed / 0 failed
- step2-scratch-reatk-b1-600000a: 42 passed / 0 failed
- step2-scratch-reatk-b1-600000b: 51 passed / 0 failed
- step2-scratch-reatk-b1-600000c: 27 passed / 0 failed
- 合計: **139 passed / 0 failed**
- ログ: `~/workspace/openfallout3/ra-158/test-logs/`（wv-a.log, b09.log, b1a.log, b1b.log, b1c.log）

## 規則遵守
台帳フリップなし、コード修正なし（再照合のみ）、PC 接触なし、鍵素材接触なし、作業ファイルは ~/workspace/openfallout3/ 配下のみ（/tmp 不使用）。
