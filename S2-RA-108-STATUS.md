# S2-RA-108 STATUS — VV-97 修正4行の独立再照合

開始: 2026-12-08 00:29 JST
対象: 00697f00 / 006969b0 / 006931c0 / 00694f20 (正典 f3blk_00680000_o2.cpp)
方法: 正典本文を自分で読み要素トレースを作成し、下書き (680000c/m10.rs, 680000d/m01.rs・m02.rs) と照合。仕様・VV-97記録は主張として扱い、正典優先。

## 正典トレース (自読)
- 00697f00 (正典34238-34293): step=(ramp4-ramp0)*0.25f、do-while 3回の累積、angle3/f120=ramp0、f12c=0。角度は三項式で c_dfb5e8 - v/denom*c_dc0770 (double 定数)、単一 float 値が f11c と angle2 の両方へ、f128=0。ノブ1は括弧ブロック (合成+回転)。34289-34292: ノブ2・ノブ3は括弧なし独立単文 if ×2。
- 006969b0 (正典16294-16434): ゲート16310 は単文 if (b28 && !cac && !flag105) return。case2 後方走査16330-16338: break は次要素が現対象のとき。!next 腕 (16332-16337) は現対象=末尾オブジェクト代入に続き value0f8 を更新 (kind==1 かつ e650(0x1a) あり→その値、他→末尾 parts.data)。見つかった腕16339-16345も同規則。
- 006931c0 (正典31504-): lit解除31520-31526: lit=false → e4e0(0,0,0) → e7d0() → enabled=0 → ed00(1) → return false の順。状態3タイムアウト31543-31567: else-if (経過>2000) で done走査 → 31554 e370() → 補完ループ (chance<=0→sum/count、done/started=true、failed=false) → 時刻更新。
- 00694f20 (正典28144-28255): cancel は iType!=9 かつ末尾文字列不一致で先行除去、その後無条件の末尾除去。追加側: 型付き判定直後28190でカウンタ++ (部位経路の return より前)。部位名ゲート28191-92: f70a50!=-1 && v100 && pWeapon && !IsMelee && pWeapon->GetType()!=10。部位情報あり→名前あり (連結) / 名前なし→既定文字列 DAT_00e08bd8 連結、部位情報なし (pLimb null) → return (28194-28208)。

## 照合結果 (コード自読)
(テスト実行後に verdicts.tsv へ確定記録)

## テスト
(実行中)

## 照合結果 (コード自読、全4行で正典形と一致)
- 00697f00 PASS: m10.rs knob_init でノブ3 if はノブ2ブロックの外 (同レベル独立)。精度部は f64 演算→単一 f32 化→f11c/angle2 共有で不変。
- 006969b0 PASS: vats_action の case2 見つからない腕が (末尾, update=true) で、見つかった腕と同一の値規則 (種別1+頭部値→その値、他→先頭部位) を共有コードで適用。ゲート式は正典16310と同一。
- 006931c0 PASS: 状態3タイムアウト分岐で target_prepare_c が fill_chances の前。lit解除は highlight_clear_a → highlight_clear_b の2件が正典順 (e4e0→e7d0) で enabled=false の前。
- 00694f20 PASS: 部位名ゲートは weapon_type != 10 (action_type 入力は型ごと削除済み、両クレートに残存なし)。部位名3状態 (情報なし→即時return / 名前あり→名前 / 名前なし→limb_name_default) を表現。cancel・カウンタ位置 (型付き直後++、部位経路 return より前) は不変で正典どおり。

## テスト (自分の手で実行: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, toolchain 1.99.1, 専用 CARGO_TARGET_DIR は ra-108/target-{c,d} に作り終了後削除)
- 680000c: exit 0, 43 passed, 0 failed (ra-108/logs/test-c.log を実読: 20+12+8+3)
- 680000d: exit 0, 52 passed, 0 failed (ra-108/logs/test-d.log を実読: 49+3)
- 合計 95 passed, 0 failed。FULLTEST は未実行 (停止指示中)。

## 変異確認 (自分の手で実施、コピーは ra-108/mut-* に作り終了後削除、全て判別力あり)
- mut-c (ノブ3入れ子復元 + case2 更新なし復元): knob3_rotates_independently_of_knob2 と action2_not_found_moves_to_last_with_value_update が FAIL (exit 101, ra-108/logs/mut-c.log)
- mut-d1 (タイムアウト準備呼出の除去 + lit解除を単一イベントへ復元): x931c0_state3_handled_at_end_not_entry と x931c0_lit_clear_emits_two_calls_in_order が FAIL (exit 101, ra-108/logs/mut-d1.log)
- mut-d2 (部位名ゲートから武器種別チェック除去): x94f20_limb_path_gated_on_weapon_type が FAIL (exit 101, ra-108/logs/mut-d2.log)
- mut-d3 (名前なし→即時リターンへ復元): x94f20_limb_name_three_states が FAIL (exit 101, ra-108/logs/mut-d3.log)

## 完了
4行全て PASS。仕様 (ra-107) と正典本文の食い違いは無し。判定根拠は ra-108/verdicts.tsv。
seam 注記 (MISMATCH ではない): 006969b0 の頭部エントリは正典では大域検索、下書きでは移動先対象の head_value フィールド (RA-107 修正仕様の規定どおり)。00694f20 のテキスト構築は対象名+区切りを typed_text seam に畳み込み (VV-97 の変更範囲外、従前どおり)。
