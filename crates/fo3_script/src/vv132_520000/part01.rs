//! 第1群: 抽出→worker 呼出の小規模コマンド群。正典本文の行範囲は
//! 行ごとメモ (notes/implementation-notes.md) に記載。

/// 8 本の引数スロット (0 = 空ポインタ相当)。
pub type Slots = [usize; 8];

/// インデックスと float 値を抽出し、生成 worker へ
/// (index, value, 固定 float 定数, 1) を渡し、続けて確定 worker を呼ぶ。
/// 抽出失敗時は false。定数 float は呼び出し側が正典の格納値を与える。
pub fn indexed_value_create_and_commit(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32, &mut f32) -> bool,
    fixed_constant: f32,
    create: &mut dyn FnMut(i32, f32, f32, i32) -> usize,
    commit: &mut dyn FnMut(usize),
) -> bool {
    let mut index: i32 = 0;
    let mut value: f32 = 0.0;
    if !extract(args, &mut index, &mut value) {
        return false;
    }
    let created = create(index, value, fixed_constant, 1);
    commit(created);
    true
}

/// RGB の int 3 値を抽出し、各成分を double 定数で double 乗算して
/// float へ格納 (丸めは格納時)、alpha は 1。結果を大域色へ書く。
/// 正典は double 乗算であり f32 乗算ではない。
pub fn set_global_color_from_int_triple(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32, &mut i32, &mut i32) -> bool,
    scale: f64,
    global_color: &mut [f32; 4],
) -> bool {
    let mut red: i32 = 0;
    let mut green: i32 = 0;
    let mut blue: i32 = 0;
    if !extract(args, &mut red, &mut green, &mut blue) {
        return false;
    }
    let mut color = [0.0f32; 4];
    color[0] = (red as f64 * scale) as f32;
    color[1] = (green as f64 * scale) as f32;
    color[2] = (blue as f64 * scale) as f32;
    color[3] = 1.0;
    *global_color = color;
    true
}

/// 参照を抽出し、定数引数 1 で参照の worker を呼ぶ。抽出失敗時は false。
pub fn activate_extracted_reference_with_one(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut usize) -> bool,
    activate: &mut dyn FnMut(usize, i32),
) -> bool {
    // 正典は抽出成功後に無条件で呼ぶ (空チェックなし)。
    let mut reference: usize = 0;
    if !extract(args, &mut reference) {
        return false;
    }
    activate(reference, 1);
    true
}

/// 大域フラグを XOR 1 で反転し、TLS のデバッグフラグが立っていれば
/// 新しい値に応じて 2 つの文字列のどちらかをログ出力する。常時 true。
pub fn toggle_global_flag_with_debug_log(
    flag: &mut u8,
    tls_debug: bool,
    log: &mut dyn FnMut(bool),
) -> bool {
    *flag ^= 1;
    if tls_debug {
        log(*flag != 0);
    }
    true
}

/// 対象を解決し、子があれば両者の名前を、無ければ対象の名前だけを
/// デバッグフラグ時にログ出力する。対象が無い場合も常時 true。
pub fn log_actor_and_child_names(
    resolved: Option<(String, Option<String>)>,
    tls_debug: bool,
    log_pair: &mut dyn FnMut(&str, &str),
    log_single: &mut dyn FnMut(&str),
) -> bool {
    if let Some((actor_name, child)) = resolved {
        if tls_debug {
            match child {
                Some(child_name) => log_pair(&actor_name, &child_name),
                None => log_single(&actor_name),
            }
        }
    }
    true
}

/// インデックスと float 値を抽出し、情報エントリがブロック状態で
/// なければ符号規則 (負フラグ時は -value、それ以外は |value| を f64
/// 絶対値経由で float 化) で量を適用する。ブロック時はデバッグ
/// フラグがあれば名前をログ出力する。抽出失敗時は false、
/// それ以外は対象の有無によらず true。
pub fn apply_indexed_amount_with_sign_rule(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32, &mut f32) -> bool,
    actor_present: bool,
    entry: Option<(bool, bool)>, // (blocked, negative)
    apply: &mut dyn FnMut(u32, f32),
    tls_debug: bool,
    name_of: &mut dyn FnMut(u32) -> String,
    log: &mut dyn FnMut(&str),
) -> bool {
    let mut index: u32 = 0;
    let mut value: f32 = 0.0;
    if !extract(args, &mut index, &mut value) {
        return false;
    }
    if actor_present {
        if let Some((blocked, negative)) = entry {
            if !blocked {
                let amount = if negative {
                    -value
                } else {
                    (value as f64).abs() as f32
                };
                apply(index, amount);
                return true;
            }
            if tls_debug {
                let name = name_of(index);
                log(&name);
            }
        }
    }
    true
}

/// float 値を抽出し、大域カウンタが 1 より大きければ管理 worker へ
/// (管理対象, 0x113c, 参照, 値 as double) を渡して true。そうでなければ
/// 参照があれば値設定 worker と更新 worker (引数 1) を順に呼ぶ。
pub fn set_reference_float_or_dispatch(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32) -> bool,
    counter: i32,
    manager: usize,
    reference: Option<usize>,
    dispatch: &mut dyn FnMut(usize, i32, usize, f64),
    set_value: &mut dyn FnMut(usize, f32),
    update: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut value: f32 = 0.0;
    if !extract(args, &mut value) {
        return false;
    }
    if counter > 1 {
        // 正典はこの分岐では参照の有無を確認せずそのまま渡す。
        dispatch(manager, 0x113c, reference.unwrap_or(0), value as f64);
        return true;
    }
    if let Some(reference) = reference {
        set_value(reference, value);
        update(reference, 1);
    }
    true
}

/// 入力があり、解決した対象があればキュー登録 worker と対象の
/// テーブル worker をどちらも引数 0 で順に呼ぶ。常時 true。
pub fn queue_actor_and_notify(
    input_present: bool,
    actor: Option<usize>,
    queue: &mut dyn FnMut(usize, i32),
    notify: &mut dyn FnMut(usize, i32),
) -> bool {
    if input_present {
        if let Some(actor) = actor {
            queue(actor, 0);
            notify(actor, 0);
        }
    }
    true
}

/// 評価 worker の結果をそのまま返し、デバッグフラグ時は結果が
/// 0.0 か否かで選んだ文字列をログ出力する (出力の読みは結果確定後)。
pub fn evaluate_and_log_zero_or_nonzero(
    evaluate: &mut dyn FnMut(&mut f64) -> bool,
    output: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(bool),
) -> bool {
    let result = evaluate(output);
    if tls_debug {
        log(*output != 0.0);
    }
    result
}

/// オブジェクトのテーブル 103 番の getter で対象を取り、あれば
/// その worker を呼ぶ。常時 true。
pub fn call_target_method_if_present(
    target: Option<usize>,
    method: &mut dyn FnMut(usize),
) -> bool {
    if let Some(target) = target {
        method(target);
    }
    true
}

/// float 3 値を抽出し、管理対象の子を取得し、子があれば
/// (第1値, 第2値, (int)(第3値 * double 定数), 0, 0, 0, true) で呼ぶ。
pub fn apply_triple_floats_to_child(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32, &mut f32, &mut f32) -> bool,
    child: Option<usize>,
    scale: f64,
    apply: &mut dyn FnMut(usize, f32, f32, i32, i32, i32, i32, bool),
) -> bool {
    let mut first: f32 = 0.0;
    let mut second: f32 = 0.0;
    let mut third: f32 = 0.0;
    if !extract(args, &mut first, &mut second, &mut third) {
        return false;
    }
    if let Some(child) = child {
        apply(child, first, second, (third as f64 * scale) as i32, 0, 0, 0, true);
    }
    true
}

/// 対象を解決できれば結果へ 1.0 を書き、int を抽出して有効フラグへ
/// (値 != 0) を書き、デバッグフラグ時は値をログ出力する。抽出失敗
/// 時は false (結果への 1.0 書込みは抽出より前に起きる)。対象が
/// 無ければ抽出自体を行わず true。
pub fn set_actor_enabled_from_extracted_int(
    actor: Option<&mut bool>,
    output: &mut f64,
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    tls_debug: bool,
    log: &mut dyn FnMut(i32),
) -> bool {
    if let Some(enabled) = actor {
        *output = 1.0;
        let mut value: i32 = 0;
        if !extract(args, &mut value) {
            return false;
        }
        *enabled = value != 0;
        if tls_debug {
            log(value);
        }
    }
    true
}

/// 対象が無ければ false。あれば評価 worker (対象, 0, 0, 結果) の
/// 結果をそのまま返す。
pub fn evaluate_actor_or_fail(
    actor: Option<usize>,
    evaluate: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    match actor {
        None => false,
        Some(actor) => evaluate(actor, 0, 0, result),
    }
}

/// 評価 worker が失敗すれば false。成功時はデバッグフラグがあれば
/// 結果を書式付きでログ出力し true。
pub fn evaluate_and_log_result(
    evaluate: &mut dyn FnMut(&mut f64) -> bool,
    result: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    if !evaluate(result) {
        return false;
    }
    if tls_debug {
        log(*result);
    }
    true
}

/// 対象が解決でき、その処理オブジェクトがあれば、その float
/// フィールドへ 0.0f を書く (取得は 2 回評価される)。常時 true。
pub fn clear_process_value(
    process: Option<&mut f32>,
    get_process: &mut dyn FnMut() -> Option<()>,
) -> bool {
    if get_process().is_some() {
        if let Some(value) = process {
            *value = 0.0;
        }
    }
    true
}

/// 抽出が成功しオブジェクトがあれば、管理 worker を同じ引数
/// (名前, 0x20000121, オブジェクト) で 3 回呼び、最後に大域へ
/// オブジェクトを格納する。抽出失敗・空でも常時 true。
/// 名前は空名フォールバック済みの文字列を呼び出し側が渡す。
pub fn register_object_three_times(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<(usize, String)>) -> bool,
    register: &mut dyn FnMut(&str, u32, usize),
    global_slot: &mut Option<usize>,
) -> bool {
    let mut object: Option<(usize, String)> = None;
    if extract(args, &mut object) {
        if let Some((id, name)) = object {
            register(&name, 0x2000_0121, id);
            register(&name, 0x2000_0121, id);
            register(&name, 0x2000_0121, id);
            *global_slot = Some(id);
        }
    }
    true
}

/// 参照に対する評価 worker を (0, 参照, 0, 結果) で呼び結果を返す。
pub fn evaluate_reference_value(
    reference: usize,
    evaluate: &mut dyn FnMut(usize, usize, usize, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    evaluate(0, reference, 0, result)
}

/// コールバック大域を保存し、新しいコールバックを入れて初期化
/// worker を呼び、最後に保存したコールバックへ戻す。常時 true。
pub fn swap_callback_around_init(
    callback_slot: &mut usize,
    new_callback: usize,
    init: &mut dyn FnMut(),
) -> bool {
    let previous = *callback_slot;
    *callback_slot = new_callback;
    init();
    *callback_slot = previous;
    true
}

/// 処理中フラグを立て、管理対象があれば保留フィールドを 0 にし、
/// 管理対象の有無を毎回確認しながら worker(1) を 25 回呼び、
/// 最後にフラグを下ろす。常時 true。
pub fn drain_pending_with_flag(
    busy_flag: &mut bool,
    manager: Option<&mut i32>,
    pump: &mut dyn FnMut(i32),
    manager_present: &mut dyn FnMut() -> bool,
) -> bool {
    *busy_flag = true;
    if let Some(pending) = manager {
        *pending = 0;
    }
    for _ in 0..25 {
        if manager_present() {
            pump(1);
        }
    }
    *busy_flag = false;
    true
}

/// 評価 worker を (対象, 0, 0, 出力) で無条件に呼び、デバッグ
/// フラグ時は書式文字列と出力値をログ出力する。常時 true
/// (worker の戻り値は捨てる)。
pub fn evaluate_and_log_unconditional(
    target: usize,
    evaluate: &mut dyn FnMut(usize, i32, i32, &mut f64),
    output: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    evaluate(target, 0, 0, output);
    if tls_debug {
        log(*output);
    }
    true
}

/// オブジェクトと float 値を抽出し、オブジェクトがあれば値
/// フィールドへ書き、テーブル経由の更新 worker を引数 4 で呼ぶ。
pub fn set_object_float_and_update(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut f32) -> bool,
    value_field: &mut dyn FnMut(usize, f32),
    update: &mut dyn FnMut(usize, u32),
) -> bool {
    let mut object: Option<usize> = None;
    let mut value: f32 = 0.0;
    if !extract(args, &mut object, &mut value) {
        return false;
    }
    if let Some(object) = object {
        value_field(object, value);
        update(object, 4);
    }
    true
}

/// int 値を抽出し、大域プレイヤーの有効フラグへ (値 != 0) を書く。
pub fn set_player_enabled_from_extracted_int(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    player_enabled: &mut bool,
) -> bool {
    let mut value: i32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    *player_enabled = value != 0;
    true
}

/// 結果へ 0.0 を書き、データがありテキストが空でなければ 1.0 にする。
pub fn result_from_text_presence(
    data: Option<&str>,
    output: &mut f64,
) -> bool {
    *output = 0.0;
    if let Some(text) = data {
        if !text.is_empty() {
            *output = 1.0;
        }
    }
    true
}

/// イベント判定型コマンドの共通形: 結果へ 0.0 を書き、必須の
/// 2 オブジェクトがあり、判定 worker が (0, マスク) で真なら 1.0。
pub fn event_flag_result(
    first_present: bool,
    event_present: bool,
    check: &mut dyn FnMut(i32, u32) -> bool,
    mask: u32,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if first_present && event_present && check(0, mask) {
        *result = 1.0;
    }
    true
}

/// 無条件委譲型: 評価 worker を (0, 0, 0, 結果) で呼び結果を返す。
pub fn evaluate_global_value(
    evaluate: &mut dyn FnMut(usize, usize, usize, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    evaluate(0, 0, 0, result)
}

/// 対象オブジェクトへ (0, 0, 結果) で評価 worker を呼び、戻り値は
/// 捨てて常時 true (対象へのポインタは呼び出し側が第1引数に置く)。
pub fn evaluate_this_object_and_succeed(
    this_object: usize,
    evaluate: &mut dyn FnMut(usize, usize, usize, &mut f64),
    result: &mut f64,
) -> bool {
    evaluate(this_object, 0, 0, result);
    true
}

/// 対象を抽出し、対象と解決したオブジェクトの両方があれば対象の
/// worker を (オブジェクト, オブジェクトの対象フィールド, -1) で呼ぶ。
pub fn attach_extracted_target_to_resolved_object(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>) -> bool,
    object: Option<(usize, usize)>, // (object, its target field)
    attach: &mut dyn FnMut(usize, usize, usize, i32),
) -> bool {
    let mut value: Option<usize> = None;
    if !extract(args, &mut value) {
        return false;
    }
    if let (Some(value), Some((object_id, target_field))) = (value, object) {
        attach(value, object_id, target_field, -1);
    }
    true
}

/// 大域フラグを反転し、新しい値に応じた文字列でログ出力する。常時 true。
pub fn toggle_flag_and_log(
    flag: &mut bool,
    log: &mut dyn FnMut(bool),
) -> bool {
    *flag = !*flag;
    log(*flag);
    true
}

/// リンクリストを先頭から辿り、空ノードで止まるまで各要素の
/// worker を引数 1 で呼ぶ。その後デバッグフラグ時は結果をログ
/// 出力する。常時 true。
pub fn process_linked_items_and_log(
    items_in_order: &[usize],
    process: &mut dyn FnMut(usize, i32),
    tls_debug: bool,
    result: f64,
    log: &mut dyn FnMut(f64),
) -> bool {
    for &item in items_in_order {
        process(item, 1);
    }
    if tls_debug {
        log(result);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_uses_double_multiplication() {
        // 16777217 は f32 では表せない。double 乗算→float 格納の経路を確認。
        let mut color = [0.0f32; 4];
        let ok = set_global_color_from_int_triple(
            &[0; 8],
            &mut |_, r, g, b| {
                *r = 16777217;
                *g = 0;
                *b = 0;
                true
            },
            1.0 / 255.0,
            &mut color,
        );
        assert!(ok);
        assert_eq!(color[0], (16777217f64 * (1.0 / 255.0)) as f32);
        assert_eq!(color[3], 1.0);
    }

    #[test]
    fn color_extract_failure_writes_nothing() {
        let mut color = [9.0f32; 4];
        let ok = set_global_color_from_int_triple(
            &[0; 8],
            &mut |_, _, _, _| false,
            0.5,
            &mut color,
        );
        assert!(!ok);
        assert_eq!(color, [9.0; 4]);
    }

    #[test]
    fn toggle_xor_and_log() {
        let mut flag = 0u8;
        let mut seen = Vec::new();
        assert!(toggle_global_flag_with_debug_log(&mut flag, true, &mut |v| seen.push(v)));
        assert_eq!(flag, 1);
        assert_eq!(seen, vec![true]);
    }

    #[test]
    fn event_flag_masks() {
        let mut result = 9.0;
        assert!(event_flag_result(true, true, &mut |a, m| a == 0 && m == 0x10000, 0x10000, &mut result));
        assert_eq!(result, 1.0);
        let mut result2 = 9.0;
        assert!(event_flag_result(true, false, &mut |_, _| true, 0x40, &mut result2));
        assert_eq!(result2, 0.0);
    }

    #[test]
    fn drain_pumps_twenty_five_times() {
        let mut busy = false;
        let mut pending = 7i32;
        let mut count = 0;
        assert!(drain_pending_with_flag(
            &mut busy,
            Some(&mut pending),
            &mut |v| {
                assert_eq!(v, 1);
                count += 1;
            },
            &mut || true,
        ));
        assert_eq!(count, 25);
        assert!(!busy);
    }
}
