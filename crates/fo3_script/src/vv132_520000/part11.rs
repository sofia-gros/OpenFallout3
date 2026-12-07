//! 第11群: 状態設定・マーカー・名前付き処理コマンド群。

use crate::vv132_520000::part01::Slots;

/// int を初期値 -1 で抽出し、-1 でなければ対象へ
/// (値 != 0) で設定し、更新 worker を真で呼ぶ。対象への
/// 書き込みは対象の有無を確認しない (呼び出し側が対象を渡す)。
pub fn set_object_state_when_value_present(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    set_state: &mut dyn FnMut(bool),
    update: &mut dyn FnMut(bool),
) -> bool {
    let mut value: i32 = -1;
    if !extract(args, &mut value) {
        return false;
    }
    if value != -1 {
        set_state(value != 0);
        update(true);
    }
    true
}

/// 結果へ先に 0.0 を書き、対象とフォーム本体を抽出し、両方が
/// あれば対象の反応 worker を (対象, フォーム本体) で呼び、
/// 戻り (int) を double 化して結果へ書く。デバッグフラグ時は
/// 両名 (空名は空文字列) と結果をログ出力する (名前読みは
/// 対象・フォームの有無を確認しないため呼び出し側が値を渡す)。
pub fn result_from_reaction(
    args: &Slots,
    result: &mut f64,
    extract: &mut dyn FnMut(&Slots, &mut Option<(usize, String)>, &mut Option<(usize, String)>) -> bool,
    reaction: &mut dyn FnMut(usize, usize) -> i32,
    debug: bool,
    log: &mut dyn FnMut(&str, &str, f64),
) -> bool {
    *result = 0.0;
    let mut actor: Option<(usize, String)> = None;
    let mut form: Option<(usize, String)> = None;
    if !extract(args, &mut actor, &mut form) {
        return false;
    }
    if let (Some((actor_id, actor_name)), Some((form_id, form_name))) = (&actor, &form) {
        *result = reaction(*actor_id, *form_id) as f64;
        let _ = (actor_name, form_name);
    }
    if debug {
        let actor_name = actor.as_ref().map(|(_, n)| n.as_str()).unwrap_or("");
        let form_name = form.as_ref().map(|(_, n)| n.as_str()).unwrap_or("");
        log(actor_name, form_name, *result);
    }
    true
}

/// 移動先参照と変更フラグを抽出し、移動先とそのマーカーが
/// あれば: マーカーの第1判定が偽なら marker を立て、第1設定
/// を真で呼び、移動先へ 0x80000000 で印を付け、変更があれば
/// 第2判定が偽なら marker を立て第2設定を真で呼ぶ。marker が
/// 立っていれば保存 worker を定数引数で呼ぶ。結果は 1.0。
pub fn mark_travel_destination(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut i32) -> bool,
    marker_of: &mut dyn FnMut(usize) -> Option<usize>,
    first_check: &mut dyn FnMut(usize) -> bool,
    first_set: &mut dyn FnMut(usize, bool),
    mark: &mut dyn FnMut(usize, u32),
    second_check: &mut dyn FnMut(usize) -> bool,
    second_set: &mut dyn FnMut(usize, bool),
    save: &mut dyn FnMut(),
    result: &mut f64,
) -> bool {
    let mut marker = false;
    let mut travel: Option<usize> = None;
    let mut changed: i32 = 0;
    if !extract(args, &mut travel, &mut changed) {
        return false;
    }
    if let Some(travel) = travel {
        if let Some(marker_id) = marker_of(travel) {
            if !first_check(marker_id) {
                marker = true;
            }
            first_set(marker_id, true);
            mark(travel, 0x8000_0000);
            if changed != 0 {
                if !second_check(marker_id) {
                    marker = true;
                }
                second_set(marker_id, true);
            }
        }
    }
    if marker {
        save();
    }
    *result = 1.0;
    true
}

/// 名前と float コストを抽出し、実行 worker の成否を取り、
/// デバッグフラグ時は成功なら名前とコスト、失敗なら名前と
/// 失敗文をログ出力する。常時 true (抽出失敗時は false)。
pub fn run_named_action_with_cost(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String, &mut f32) -> bool,
    run: &mut dyn FnMut(&str, f32) -> bool,
    tls_debug: bool,
    log_success: &mut dyn FnMut(&str, f32),
    log_failure: &mut dyn FnMut(&str),
) -> bool {
    let mut name = String::new();
    let mut cost: f32 = 0.0;
    if !extract(args, &mut name, &mut cost) {
        return false;
    }
    let success = run(&name, cost);
    if tls_debug {
        if success {
            log_success(&name, cost);
        } else {
            log_failure(&name);
        }
    }
    true
}

/// ラッチバイトが 0 なら: ラッチを 1 にし、補助判定が偽なら
/// 補助処理を呼び、管理対象が空なら生成を呼び、管理対象を
/// 再読みして名前付き worker を (名前, 0) で呼んで true。
/// ラッチが立っていればラッチを 0 にして true。
pub fn latched_pathing_toggle(
    latch: &mut u8,
    helper: &mut dyn FnMut() -> bool,
    fallback: &mut dyn FnMut(),
    manager: &mut dyn FnMut() -> Option<usize>,
    create: &mut dyn FnMut(),
    call_named: &mut dyn FnMut(usize, i32),
) -> bool {
    if *latch == 0 {
        *latch = 1;
        if !helper() {
            fallback();
        }
        if manager().is_none() {
            create();
        }
        if let Some(manager) = manager() {
            call_named(manager, 0);
        }
        return true;
    }
    *latch = 0;
    true
}

/// 件数を抽出し、管理 worker へ渡し、TLS フラグ時は固定
/// 文字列をログ出力する。抽出失敗時は false。
pub fn process_count_and_log(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    process: &mut dyn FnMut(i32),
    tls_flag: bool,
    log: &mut dyn FnMut(),
) -> bool {
    let mut count: i32 = 0;
    if !extract(args, &mut count) {
        return false;
    }
    process(count);
    if tls_flag {
        log();
    }
    true
}

/// テキストと 4 つの int (初期値: 第1=0, 第2=1, 第3=1, 第4=1、
/// 読取り順は text, 第1, 第2, 第4, 第3) を抽出し、有効状態を
/// 先に読む。第2引数が真なら音声 worker を (-1, 0, 6000)、
/// そうでなく無効なら有効化する。更新 worker、メニュー
/// worker (text, 第1!=0, false, false, false, 第3!=0, false,
/// 第2!=0, 第4!=0)、更新 worker 2 を順に呼ぶ。第2引数が真
/// なら音声停止 worker を呼んで true、無効だったら無効化
/// して true。
#[allow(clippy::too_many_arguments)]
pub fn show_menu_with_audio_state(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String, &mut i32, &mut i32, &mut i32, &mut i32) -> bool,
    enabled: bool,
    audio_start: &mut dyn FnMut(i32, i32, i32),
    audio_stop: &mut dyn FnMut(i32, i32),
    set_enabled: &mut dyn FnMut(bool),
    update_first: &mut dyn FnMut(),
    update_second: &mut dyn FnMut(),
    menu: &mut dyn FnMut(&str, bool, bool, bool, bool, bool, bool, bool, bool),
) -> bool {
    let mut text = String::new();
    let mut arg1: i32 = 0;
    let mut arg2: i32 = 1;
    let mut arg4: i32 = 1;
    let mut arg3: i32 = 1;
    if !extract(args, &mut text, &mut arg1, &mut arg2, &mut arg4, &mut arg3) {
        return false;
    }
    if arg2 != 0 {
        audio_start(-1, 0, 6000);
    } else if !enabled {
        set_enabled(true);
    }
    update_first();
    menu(
        &text,
        arg1 != 0,
        false,
        false,
        false,
        arg3 != 0,
        false,
        arg2 != 0,
        arg4 != 0,
    );
    update_second();
    if arg2 != 0 {
        audio_stop(-1, 0);
        return true;
    }
    if !enabled {
        set_enabled(false);
    }
    true
}

/// 参照があれば位置を取り、軸文字 (X/Y/Z) に対応する成分を
/// 座標で置換して位置設定 worker を呼ぶ。次にモバイル解決
/// を試み、処理があり、その状態 worker の戻りが 4 でなければ
/// 処理 worker を呼ぶ。最後にシーン対象があれば、その位置
/// フィールドへ位置を書き、確定 worker (1) と更新 worker
/// を呼ぶ。戻り値なし。参照が無ければ即座に戻る。
#[allow(clippy::too_many_arguments)]
pub fn set_position_on_axis(
    reference: Option<usize>,
    axis: i8,
    coordinate: f32,
    position_of: &mut dyn FnMut(usize) -> [f32; 3],
    set_position: &mut dyn FnMut(usize, &[f32; 3]),
    mobile: Option<usize>,
    process_of: &mut dyn FnMut(usize) -> Option<usize>,
    state_of: &mut dyn FnMut(usize) -> i32,
    process_apply: &mut dyn FnMut(usize, &[f32; 3]),
    scene_object: Option<usize>,
    scene_set_position: &mut dyn FnMut(usize, [f32; 3]),
    scene_commit: &mut dyn FnMut(usize, i32),
    scene_update: &mut dyn FnMut(usize),
) {
    let reference = match reference {
        None => return,
        Some(reference) => reference,
    };
    let mut position = position_of(reference);
    // 軸文字は符号付き char 値 (X=88, Y=89, Z=90)。
    match axis {
        90 => position[2] = coordinate,
        89 => position[1] = coordinate,
        88 => position[0] = coordinate,
        _ => {}
    }
    set_position(reference, &position);
    if let Some(mobile) = mobile {
        if let Some(process) = process_of(mobile) {
            if state_of(process) != 4 {
                process_apply(process, &position);
            }
        }
    }
    if let Some(scene) = scene_object {
        scene_set_position(scene, position);
        scene_commit(scene, 1);
        scene_update(scene);
    }
}

/// 参照があり、削除フラグ (ビット 5) が無く、プレイヤーで
/// なければ、無効化し、種別取得が無ければリストへ追加する。
pub fn disable_and_list_reference(
    reference: Option<(usize, u32)>, // (reference, flags)
    player: usize,
    set_disabled: &mut dyn FnMut(usize, bool),
    has_kind: &mut dyn FnMut(usize) -> bool,
    add_to_list: &mut dyn FnMut(usize),
) -> bool {
    if let Some((cached, flags)) = reference {
        if ((flags >> 5) & 1) == 0 && cached != player {
            set_disabled(cached, true);
            if !has_kind(cached) {
                add_to_list(cached);
            }
        }
    }
    true
}

/// フォームを抽出し、名前の長さが正なら管理検索を行い、
/// 失敗したら管理登録を (名前, 5, 0, 0, 1, 0, 0) で呼ぶ。
/// 名前長は 0xFFFF なら文字列長で測る。
pub fn ensure_named_form_registered(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<(String, u16)>) -> bool,
    lookup: &mut dyn FnMut(&str) -> bool,
    register: &mut dyn FnMut(&str, i32, i32, i32, i32, i32, i32),
) -> bool {
    let mut form: Option<(String, u16)> = None;
    if !extract(args, &mut form) {
        return false;
    }
    if let Some((name, length)) = form {
        let measured = if length == 0xffff {
            name.len() as u32
        } else {
            length as u32
        };
        if measured > 0 {
            if !lookup(&name) {
                register(&name, 5, 0, 0, 1, 0, 0);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaction_receives_form_body() {
        let mut result = 9.0;
        let mut seen = Vec::new();
        let mut logged = Vec::new();
        assert!(result_from_reaction(
            &[0; 8],
            &mut result,
            &mut |_, actor, form| {
                *actor = Some((11, "actor".to_string()));
                *form = Some((22, "form".to_string()));
                true
            },
            &mut |actor, form| {
                seen.push((actor, form));
                -3
            },
            true,
            &mut |a, f, r| logged.push((a.to_string(), f.to_string(), r)),
        ));
        assert_eq!(seen, vec![(11, 22)]);
        assert_eq!(result, -3.0);
        assert_eq!(logged, vec![("actor".to_string(), "form".to_string(), -3.0)]);
    }

    #[test]
    fn latch_second_call_lowers() {
        let mut latch = 0u8;
        let mut calls = 0;
        latched_pathing_toggle(
            &mut latch,
            &mut || true,
            &mut || {},
            &mut || Some(3),
            &mut || {},
            &mut |_, _| calls += 1,
        );
        assert_eq!(latch, 1);
        assert_eq!(calls, 1);
        latched_pathing_toggle(
            &mut latch,
            &mut || true,
            &mut || {},
            &mut || Some(3),
            &mut || {},
            &mut |_, _| calls += 1,
        );
        assert_eq!(latch, 0);
        assert_eq!(calls, 1);
    }
}
