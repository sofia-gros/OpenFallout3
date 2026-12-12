# S2-VV-97 STATUS — RA-107 MISMATCH 4行の修正

開始: 2026-12-08 00:26 JST
仕様: ra-107/verdicts.tsv / S2-RA-107-STATUS.md
編集先: VV-96 の 680000 系統スクラッチ群 (step2-scratch-reatk-b1-680000c / 680000d)
方法: 仕様適用前に各行を正典本文 (f3_decomp/src/f3staging/f3blk_00680000_o2.cpp) で自己確認。if の範囲は文単位・括弧対応で機械的に確認。

## 正典自己確認 (自分の目で実施、仕様と正典の食い違いなし)
- 00697f00: 正典ファイル行34289–34292 は braces 無しの独立した単文 if ×2 (if (m_spKnob2) rotate; if (m_spKnob3) rotate;)。RA-104 の入れ子 basis は誤読で、正典優先 (RA-107 と一致)。
- 006969b0: 正典行16330–16338 の case2 後方走査ループで、!node->next 腕が対象オブジェクト代入に続けて value0f8 を更新する (kind==1 かつ頭部エントリあり→その値、それ以外→末尾エントリの先頭部位)。見つかった腕 (行16339–16345) と同規則。
- 006931c0: 正典行31554 で状態3タイムアウト分岐の done 走査後・補完ループ前に準備呼び出し (e370 相当) がある。lit 解除分岐は行31520–31526: lit=false → 呼び出し2件 (e4e0(0,0,0) → e7d0()) → enabled=0 → ed00(1) → return false。
- 00694f20: 正典行28191–28192 の部位名経路ゲートは武器種別 != 10 (pWeapon->GetType())。行28194–28208: 部位情報あり→名前あり (名前を連結) / 名前なし (既定文字列を連結)、部位情報なし→return の3状態。

## 進捗
(行ごとに追記)
- 00697f00 DONE: step2-scratch-reatk-b1-680000c/crate/src/m10.rs の knob_init でノブ3回転をノブ2ブロックから出し、独立した単文 if へ。精度部 (f64 除算・f11c の f32 化) は不変更。テスト knob3_requires_knob2 (誤仕様) を knob3_rotates_independently_of_knob2 へ差し替え (ノブ2なし+ノブ3あり→回転、ノブ3なし→回転なし)。
- 006969b0 DONE: 同 m10.rs の vats_action で case2 見つからない腕を (末尾, update=true) へ変更し、末尾エントリで見つかった腕と同規則 (種別1+頭部エントリ→その値、他→先頭部位) で value0f8 を更新。ゲート・本体計算は不変更。テスト action2_not_found_moves_without_value_update (誤固定) を action2_not_found_moves_to_last_with_value_update へ差し替え (先頭部位ケース+頭部値ケース)。
- 006931c0 DONE: step2-scratch-reatk-b1-680000d/crate/src/m01.rs の vats_main_update で (1) 状態3タイムアウト分岐に補完ループ前の target_prepare_c イベントを追加、(2) lit 解除分岐の単一 highlight_update_1 を highlight_clear_a → highlight_clear_b の2件 (正典順) へ置換。テスト: x931c0_state3_handled_at_end_not_entry に順序 assert 追加、x931c0_lit_clear_emits_two_calls_in_order を新規追加。
- 00694f20 DONE: 同 crate/src/m02.rs の queue_add で部位名経路ゲートを action_type != 10 から weapon_type != 10 へ変更し、action_type 入力フィールド自体を削除 (生産側が誤入力できない形)。部位名は3状態化: limb_info_present=false→即時リターン / 名前あり→その名前 / 名前なし→ limb_name_default (未使用だったフィールドを接続)。cancel 修正・カウンタ位置は不変更。テスト構築3件の action_type を新フィールドへ追随し、x94f20_limb_path_gated_on_weapon_type と x94f20_limb_name_three_states を新規追加。

## テスト結果 (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, RUSTUP_TOOLCHAIN=1.99.1, 専用 CARGO_TARGET_DIR は vv-97/target-{c,d} に作り終了後削除)
- 680000c: exit 0, 43 passed, 0 failed (vv-97/logs/test-c.log)
- 680000d: exit 0, 52 passed, 0 failed (vv-97/logs/test-d.log; VV-96 の49 + 新規3件)
- 合計 95 passed, 0 failed。FULLTEST は未実行 (停止指示中)。

## 変異確認 (コピーを vv-97/mut-* に作り終了後削除、判別力あり)
- mut-c (ノブ3入れ子復元 + case2 更新なし復元): knob3_rotates_independently_of_knob2 と action2_not_found_moves_to_last_with_value_update が FAIL (exit 101, vv-97/logs/mut-c.log)
- mut-d1 (e370 イベント除去 + lit 解除を単一イベントへ復元): x931c0_state3_handled_at_end_not_entry と x931c0_lit_clear_emits_two_calls_in_order が FAIL (exit 101, vv-97/logs/mut-d1.log)
- mut-d2 (部位名ゲートの武器種別チェック除去): x94f20_limb_path_gated_on_weapon_type が FAIL (exit 101, vv-97/logs/mut-d2.log)
- mut-d3 (名前なし→即時リターンへ復元): x94f20_limb_name_three_states が FAIL (exit 101, vv-97/logs/mut-d3.log)

## 完了
RA-107 MISMATCH 4行全てに修正を適用し、各行に正典形で固定した判別テストを付け、旧形変異で落ちることを確認した。仕様と正典本文の食い違いは無し (4行とも正典自己確認で仕様と一致)。
