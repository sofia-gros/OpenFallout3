//! 第9群: リスト処理・量分岐・参照 ID・座標テキストコマンド群。

use crate::vv132_520000::part01::Slots;

/// オブジェクトがあれば、本体 worker、リストの消去 worker、
/// リストの別 worker を順に呼ぶ。常時 true。
pub fn refresh_object_and_list(
    object: Option<usize>,
    body: &mut dyn FnMut(usize),
    clear: &mut dyn FnMut(usize),
    other: &mut dyn FnMut(usize),
) -> bool {
    if let Some(object) = object {
        body(object);
        clear(object);
        other(object);
    }
    true
}

/// 量・種別・課題の 3 int を抽出する。量が正なら worker を
/// (0, 量, 1, 1)、そうでなく課題が正なら (1, 課題, 1, 1) で
/// 呼ぶ。抽出失敗時は false、成功時は true。
pub fn grant_amount_or_challenge(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32, &mut i32, &mut i32) -> bool,
    grant: &mut dyn FnMut(i32, i32, u8, u8),
) -> bool {
    let mut amount: i32 = 0;
    let mut kind: i32 = 0;
    let mut challenge: i32 = 0;
    if !extract(args, &mut amount, &mut kind, &mut challenge) {
        return false;
    }
    if amount > 0 {
        grant(0, amount, 1, 1);
    } else if challenge > 0 {
        grant(1, challenge, 1, 1);
    }
    true
}

/// 結果へ 0.0 を書き、対象があれば: 判定 worker が偽の場合に
/// 基礎種別を検査 worker へ渡し真なら結果書込みを飛ばして
/// ログへ進み、そうでなければ対象 ID を評価 worker へ渡す。
/// コンソールフラグ時は参照値 (初期値 0) をログ出力する。
pub fn result_from_self_id_with_type_skip(
    actor: Option<(u32, u32, bool, bool)>, // (id, base type, check result, type ok)
    evaluate: &mut dyn FnMut(&mut u32, &mut f64),
    result: &mut f64,
    console: bool,
    log: &mut dyn FnMut(u32),
) -> bool {
    *result = 0.0;
    let mut reference: u32 = 0;
    if let Some((id, _base_type, check_failed, type_ok)) = actor {
        let mut skip = false;
        if check_failed {
            if type_ok {
                skip = true;
            }
        }
        if !skip {
            reference = id;
            evaluate(&mut reference, result);
        }
    }
    if console {
        log(reference);
    }
    true
}

/// 対象が対象種別で、その基礎が NPC 種別なら金を抽出して
/// NPC の金設定 worker へ渡す。設定 worker は金の下位 16
/// ビットを NPC の金フィールドへ書く。コンソールフラグ時は
/// 設定後の金フィールド (= 設定した金の & 0xFFFF) をログ
/// 出力する (NPC が無い場合は正典では解参照になるため、
/// ここでは NPC がある場合のみ出力する)。
/// 抽出失敗時は false。
pub fn set_npc_barter_gold(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32) -> bool,
    npc: Option<usize>,
    set_gold: &mut dyn FnMut(usize, u32),
    actor_is_actor: bool,
    console: bool,
    log: &mut dyn FnMut(u32),
) -> bool {
    if actor_is_actor {
        if let Some(npc_id) = npc {
            let mut gold: u32 = 0;
            if !extract(args, &mut gold) {
                return false;
            }
            set_gold(npc_id, gold);
            if console {
                log(gold & 0xFFFF);
            }
        } else if console {
            // 正典はこの経路で空の NPC を解参照する (記録のみ)。
        }
    }
    true
}

/// 座標 3 float (抽出順は z, x, y)・テキスト・色番号を抽出し、
/// プレイヤーの管理対象があれば位置 (z, x, y の順で再配置)
/// とテキスト (空なら空ポインタ相当) と色テーブル
/// [色 % 10] で表示 worker を呼ぶ。抽出結果をそのまま返す。
pub fn show_text_at_position(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32, &mut f32, &mut f32, &mut String, &mut u32) -> bool,
    manager: Option<usize>,
    colors: &[[f32; 4]; 10],
    show: &mut dyn FnMut(usize, [f32; 3], Option<&str>, [f32; 4]),
) -> bool {
    let mut z: f32 = 0.0;
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut text = String::new();
    let mut color: u32 = 0;
    let ok = extract(args, &mut z, &mut x, &mut y, &mut text, &mut color);
    if ok {
        if let Some(manager) = manager {
            let position = [z, x, y];
            let entry = colors[(color % 10) as usize];
            if !text.is_empty() {
                show(manager, position, Some(&text), entry);
            } else {
                show(manager, position, None, entry);
            }
        }
    }
    ok
}

/// テキストを抽出し、後段の処理 worker へそのまま渡す。どちら
/// かが失敗すれば false。後段の一時文字列の破棄は呼び出し側
/// の責務としてモデル化する。
pub fn forward_text_to_processor(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String) -> bool,
    process: &mut dyn FnMut(&Slots, &str) -> bool,
) -> bool {
    let mut text = String::new();
    if !extract(args, &mut text) {
        return false;
    }
    if !process(args, &text) {
        return false;
    }
    true
}

/// 結果へ 0.0 を書き、参照がありその親取得が成功すれば、親
/// ノードのフィールド値 (オフセット 0x0C の int を符号なし
/// として読んだもの) を値へ代入してから評価 worker を
/// (値, 出力) で呼ぶ。デバッグフラグ時はその値をログ出力
/// する (親が無ければ 0)。常時 true。
pub fn result_from_parent_presence(
    parent_field: Option<u32>,
    evaluate: &mut dyn FnMut(&mut u32, &mut f64),
    out: &mut f64,
    debug: bool,
    log: &mut dyn FnMut(u32),
) -> bool {
    *out = 0.0;
    let mut value: u32 = 0;
    if let Some(field) = parent_field {
        value = field;
        evaluate(&mut value, out);
    }
    if debug {
        log(value);
    }
    true
}

/// 結果オブジェクトと int を抽出し、結果があれば int が 0
/// ならフラグバイトへ |= 1、そうでなければ &= 0xFE し、
/// テーブル 18 番のメソッドを引数 2 で呼ぶ。常時 true
/// (抽出失敗時は false)。
pub fn set_result_flag_and_notify(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut i32) -> bool,
    flag_byte: &mut dyn FnMut(usize, bool),
    notify: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut result: Option<usize> = None;
    let mut value: i32 = 0;
    if !extract(args, &mut result, &mut value) {
        return false;
    }
    if let Some(result) = result {
        flag_byte(result, value == 0);
        notify(result, 2);
    }
    true
}

/// 割合 (初期値 1.0f) を抽出し、対象が対象種別で処理を持ち、
/// 武器エントリがあれば: 割合を double 定数で割って float 化
/// し、最大値を float で求め、健康 = 最大値 * 割合、差分 =
/// 健康 - 現在値を float で計算し、差分が正なら回復 worker、
/// そうでなければダメージ worker を (-差分) で呼ぶ。
pub fn adjust_weapon_health_by_percentage(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32) -> bool,
    entry: Option<(f32, f32)>, // (maximum as f32, current health)
    divisor: f64,
    heal: &mut dyn FnMut(f32),
    damage: &mut dyn FnMut(f32),
) -> bool {
    let mut percentage: f32 = 1.0;
    if !extract(args, &mut percentage) {
        return false;
    }
    if let Some((maximum, current)) = entry {
        percentage = (percentage as f64 / divisor) as f32;
        let health = maximum * percentage;
        let delta = health - current;
        if delta > 0.0 {
            heal(health);
        } else {
            damage(-delta);
        }
    }
    true
}

/// バッファ文字列を抽出し、対象があればそのテーブル worker
/// で得た先へ文字列 worker を呼ぶ。抽出失敗時は false。
pub fn send_extracted_text_to_object(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String) -> bool,
    target: Option<usize>,
    resolve: &mut dyn FnMut(usize) -> Option<usize>,
    send: &mut dyn FnMut(usize, &str),
) -> bool {
    let mut text = String::new();
    if !extract(args, &mut text) {
        return false;
    }
    if let Some(target) = target {
        if let Some(found) = resolve(target) {
            send(found, &text);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_reorder_and_color_mod() {
        let colors = [[0.0f32; 4]; 10];
        let mut seen = Vec::new();
        let ok = show_text_at_position(
            &[0; 8],
            &mut |_, z, x, y, text, color| {
                *z = 1.0;
                *x = 2.0;
                *y = 3.0;
                *text = "hi".to_string();
                *color = 23;
                true
            },
            Some(5),
            &colors,
            &mut |_, pos, text, _| seen.push((pos, text.map(|s| s.to_string()))),
        );
        assert!(ok);
        assert_eq!(seen, vec![([1.0, 2.0, 3.0], Some("hi".to_string()))]);
    }

    #[test]
    fn parent_field_value_reaches_evaluate_and_log() {
        let mut out = 9.0;
        let mut evaluated = Vec::new();
        let mut logged = Vec::new();
        assert!(result_from_parent_presence(
            Some(0x1234),
            &mut |value, out| {
                evaluated.push(*value);
                *out = 7.0;
            },
            &mut out,
            true,
            &mut |v| logged.push(v),
        ));
        assert_eq!(evaluated, vec![0x1234]);
        assert_eq!(out, 7.0);
        assert_eq!(logged, vec![0x1234]);

        let mut out2 = 9.0;
        let mut calls = 0;
        let mut logged2 = Vec::new();
        assert!(result_from_parent_presence(
            None,
            &mut |_, _| calls += 1,
            &mut out2,
            true,
            &mut |v| logged2.push(v),
        ));
        assert_eq!(calls, 0);
        assert_eq!(out2, 0.0);
        assert_eq!(logged2, vec![0]);
    }

    #[test]
    fn barter_gold_logs_value_after_set() {
        let mut set_calls = Vec::new();
        let mut logged = Vec::new();
        assert!(set_npc_barter_gold(
            &[0; 8],
            &mut |_, gold| {
                *gold = 0x1_2345;
                true
            },
            Some(9),
            &mut |npc, gold| set_calls.push((npc, gold)),
            true,
            true,
            &mut |v| logged.push(v),
        ));
        assert_eq!(set_calls, vec![(9, 0x1_2345)]);
        assert_eq!(logged, vec![0x2345]);
    }
}
