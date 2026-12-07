//! 第2群: 結果書込み型・委譲型・トグル型のコマンド群。

use crate::vv132_520000::part01::Slots;

/// 結果へ 0.0 を書き、イベントとそのデータがありデータの有効
/// フラグが立っていれば 1.0 にする。常時 true。
pub fn result_from_event_active(
    event_data_active: Option<bool>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(true) = event_data_active {
        *result = 1.0;
    }
    true
}

/// 結果へ 0.0 を書き、コンテキストとその float 保持先があれば
/// その float を double 化して書く。常時 true。
pub fn result_from_context_float(
    context_value: Option<f32>,
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some(value) = context_value {
        *out = value as f64;
    }
    true
}

/// 参照とプレイヤーを評価 worker へ (参照, プレイヤー, 0, 結果)
/// の順で渡し、その結果をそのまま返す。
pub fn evaluate_reference_against_player(
    reference: usize,
    player: usize,
    evaluate: &mut dyn FnMut(usize, usize, i32, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    evaluate(reference, player, 0, result)
}

/// 対象があれば評価 worker の結果を返し、無ければ結果に触れず true。
pub fn evaluate_this_object_if_present(
    this_object: Option<usize>,
    evaluate: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    match this_object {
        Some(object) => evaluate(object, 0, 0, result),
        None => true,
    }
}

/// 文字列とモードを抽出し、成功したらパスでリソースを取得して
/// (モード > 0 なら 0x20、そうでなければ 0x40000000) | 0x101 の
/// フラグを渡し、取得したリソースへ引数 0 で確定 worker を呼ぶ。
/// 抽出失敗時も常時 true。
pub fn load_resource_from_extracted_path(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<String>, &mut i32) -> bool,
    acquire: &mut dyn FnMut(&str, u32) -> usize,
    commit: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut text: Option<String> = None;
    let mut mode: i32 = 0;
    if extract(args, &mut text, &mut mode) {
        if let Some(path) = text {
            let flags = (if mode > 0 { 0x20u32 } else { 0x4000_0000u32 }) | 0x101;
            let resource = acquire(&path, flags);
            commit(resource, 0);
        }
    }
    true
}

/// 対象を解決し、フラグのビット 11 とビット 5 がどちらも
/// 立っていなければ worker を (0, 1) で呼ぶ。常時 true。
pub fn run_actor_worker_when_flags_clear(
    actor: Option<(usize, u32)>, // (actor, flags)
    run: &mut dyn FnMut(usize, i32, i32),
) -> bool {
    if let Some((actor, flags)) = actor {
        if ((flags >> 11) as u8) & 1 == 0 && ((flags >> 5) as u8) & 1 == 0 {
            run(actor, 0, 1);
        }
    }
    true
}

/// 設定オブジェクトの float フィールドへ 1.0f を書き、2 つの
/// worker を順に無引数で呼ぶ。常時 true。
pub fn reset_setting_and_refresh(
    setting_value: &mut f32,
    first: &mut dyn FnMut(),
    second: &mut dyn FnMut(),
) -> bool {
    *setting_value = 1.0;
    first();
    second();
    true
}

/// 大域 bool を反転し、デバッグフラグ時は新しい値に応じた
/// 文字列を選んでログ出力する。常時 true。
pub fn toggle_bool_with_debug_log(
    flag: &mut bool,
    tls_debug: bool,
    log: &mut dyn FnMut(bool),
) -> bool {
    *flag = !*flag;
    if tls_debug {
        log(*flag);
    }
    true
}

/// 結果へ 0.0 を書き、状態があり、その中間フィールドが存在し
/// (アドレス非ゼロ相当)、末尾フラグが立っていれば 1.0 にする。
pub fn result_from_state_flag(
    state: Option<(bool, bool)>, // (middle present, tail flag)
    out: &mut f64,
) -> bool {
    *out = 0.0;
    if let Some((middle_present, tail_flag)) = state {
        if middle_present && tail_flag {
            *out = 1.0;
        }
    }
    true
}

/// 評価 worker を (オブジェクト, 0, 0, 結果) で呼びその成否を
/// 返し、デバッグフラグ時は結果をログ出力する。
pub fn evaluate_object_and_log(
    object: usize,
    evaluate: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
    result: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    let success = evaluate(object, 0, 0, result);
    if tls_debug {
        log(*result);
    }
    success
}

/// 対象引数で判定 worker を呼び、真なら 1.0、偽なら 0.0 を
/// 出力へ書き、デバッグフラグ時は出力をログ出力する。常時 true。
pub fn result_from_predicate(
    key: i32,
    predicate: &mut dyn FnMut(i32) -> bool,
    out: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    *out = if predicate(key) { 1.0 } else { 0.0 };
    if tls_debug {
        log(*out);
    }
    true
}

/// 対象を先に解決し、float を抽出する (失敗時は false で、解決は
/// 抽出より前に起きる)。対象があり、その対象先があれば値で
/// 適用 worker を呼び、デバッグフラグ時は値を double 化して
/// ログ出力する。
pub fn apply_float_to_actor_target(
    actor_present: bool,
    actor_target: Option<usize>,
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32) -> bool,
    apply: &mut dyn FnMut(usize, f32),
    tls_debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    let mut value: f32 = 0.0;
    if !extract(args, &mut value) {
        return false;
    }
    if let Some(target) = actor_target {
        apply(target, value);
    }
    if actor_present && tls_debug {
        log(value as f64);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_flags_by_mode() {
        let mut seen = Vec::new();
        let ok = load_resource_from_extracted_path(
            &[0; 8],
            &mut |_, text, mode| {
                *text = Some("path".to_string());
                *mode = 1;
                true
            },
            &mut |_, flags| {
                seen.push(flags);
                42
            },
            &mut |_, _| {},
        );
        assert!(ok);
        assert_eq!(seen, vec![0x20 | 0x101]);
        let mut seen2 = Vec::new();
        load_resource_from_extracted_path(
            &[0; 8],
            &mut |_, text, mode| {
                *text = Some("p".to_string());
                *mode = 0;
                true
            },
            &mut |_, flags| {
                seen2.push(flags);
                1
            },
            &mut |_, _| {},
        );
        assert_eq!(seen2, vec![0x4000_0000 | 0x101]);
    }

    #[test]
    fn flags_gate() {
        let mut calls = 0;
        run_actor_worker_when_flags_clear(Some((1, 0)), &mut |_, _, _| calls += 1);
        run_actor_worker_when_flags_clear(Some((1, 1 << 11)), &mut |_, _, _| calls += 1);
        run_actor_worker_when_flags_clear(Some((1, 1 << 5)), &mut |_, _, _| calls += 1);
        assert_eq!(calls, 1);
    }
}
