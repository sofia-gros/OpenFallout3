//! 第12群: 確率付き追加・状態遷移・装備判定コマンド群。

use crate::vv132_520000::part01::Slots;

/// 結果へ先に 0.0 を書き、項目・テクスチャ・確率・種別・行先
/// (初期値 100.0f) を抽出し、3 つが揃えば行先を 100.0 で割り
/// (double 除算→float)、新規追加データを作って値設定し、
/// 項目のリストへ (項目, 確率, 種別, テクスチャ, 追加) で挿入
/// する。抽出失敗時は false。
#[allow(clippy::too_many_arguments)]
pub fn insert_item_with_chance(
    args: &Slots,
    result: &mut f64,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut Option<usize>, &mut u32, &mut u32, &mut f32) -> bool,
    create_extra: &mut dyn FnMut() -> usize,
    set_extra_value: &mut dyn FnMut(usize, f32),
    insert: &mut dyn FnMut(usize, u32, u32, usize, usize),
) -> bool {
    let mut item: Option<usize> = None;
    let mut texture: Option<usize> = None;
    let mut chance: u32 = 0;
    let mut source: u32 = 0;
    let mut destination: f32 = 100.0;
    *result = 0.0;
    if !extract(args, &mut item, &mut texture, &mut chance, &mut source, &mut destination) {
        return false;
    }
    if let (Some(item), Some(texture), true) = (item, texture, source != 0) {
        destination = (destination as f64 / 100.0) as f32;
        let extra = create_extra();
        set_extra_value(extra, destination);
        insert(item, chance, source, texture, extra);
    }
    true
}

/// オブジェクトがあれば追加データ worker とテーブル更新
/// worker (0x40) を順に呼ぶ。常時 true。
pub fn refresh_object_extra_and_update(
    object: Option<usize>,
    extra: &mut dyn FnMut(usize),
    update: &mut dyn FnMut(usize, u32),
) -> bool {
    if let Some(object) = object {
        extra(object);
        update(object, 0x40);
    }
    true
}

/// int を抽出し、対象があり、ビット 11 と 14 が無く、親が
/// あれば名前付きで警告して true (対象の名前選択は両分岐
/// 共通)。親が無ければ、値が正なら状態保持先へ 9 を書き、
/// 最後に対象へ (値 != 0) で状態設定する。対象が無い・条件
/// 不成立ならイベントフラグへ |= 1 して true。
#[allow(clippy::too_many_arguments)]
pub fn warn_or_set_state(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    this_object: Option<(u32, bool)>, // (flags, has parent)
    warn: &mut dyn FnMut(),
    state_holder: Option<&mut i32>,
    set_state: &mut dyn FnMut(bool),
    event_flags: &mut u32,
) -> bool {
    let mut value: i32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    let mut handled = false;
    if let Some((flags, has_parent)) = this_object {
        if ((flags >> 11) & 1) == 0 && ((flags >> 14) & 1) == 0 {
            if has_parent {
                warn();
                return true;
            }
            if value > 0 {
                if let Some(holder) = state_holder {
                    *holder = 9;
                }
            }
            set_state(value != 0);
            handled = true;
        }
    }
    let _ = handled;
    *event_flags |= 1;
    true
}

/// ポインタを int として抽出し、参照がありその保持先が値
/// フォームなら値設定し、TLS フラグ時は名前と値をログ出力
/// し、後処理 worker を 0 で呼ぶ。抽出失敗時は false。
pub fn set_value_form_from_extracted_int(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    form: Option<usize>,
    reference_name: &str,
    set_value: &mut dyn FnMut(usize, i32),
    tls_flag: bool,
    log: &mut dyn FnMut(&str, i32),
    post: &mut dyn FnMut(i32),
) -> bool {
    let mut value: i32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    if let Some(form) = form {
        set_value(form, value);
        if tls_flag {
            log(reference_name, value);
        }
        post(0);
    }
    true
}

/// int を初期値 -1 で抽出し、符号なし化した ID が
/// [0x20, 0x2d] の範囲ならスロット取得を行い、4 つのスロット
/// のどれかと ID が一致すれば出力へ 1.0 を書く (出力は先に
/// 0.0)。TLS フラグ時は出力をログ出力する。
pub fn result_from_equipped_slot_match(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    slots: &mut dyn FnMut() -> [u32; 4],
    out: &mut f64,
    tls_flag: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    let mut result: i32 = -1;
    if !extract(args, &mut result) {
        return false;
    }
    let id = result as u32;
    *out = 0.0;
    if id.wrapping_sub(0x20) <= 0xd {
        let slots = slots();
        if slots[0] == id || slots[1] == id || slots[2] == id || slots[3] == id {
            *out = 1.0;
        }
    }
    if tls_flag {
        log(*out);
    }
    true
}

/// float を抽出し、受け側へ (値, フラグ = 1) の順で書く
/// (値フィールド→フラグバイトの順)。抽出失敗時は false。
pub fn store_extracted_float_to_sink(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32) -> bool,
    sink_value: &mut f32,
    sink_flag: &mut u8,
) -> bool {
    let mut value: f32 = 0.0;
    if !extract(args, &mut value) {
        return false;
    }
    let result = value;
    *sink_value = result;
    *sink_flag = 1;
    true
}

/// オブジェクトとフラグを抽出し、フラグが真なら対象へ
/// (8, true) で設定しプレイヤー副対象があればその worker を
/// 呼び、偽なら (8, false) で設定する。抽出失敗時は false。
pub fn set_object_flag_eight(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut u32) -> bool,
    set_flag: &mut dyn FnMut(usize, u32, bool),
    sub: Option<usize>,
    sub_call: &mut dyn FnMut(usize),
) -> bool {
    let mut object: Option<usize> = None;
    let mut flag: u32 = 0;
    if !extract(args, &mut object, &mut flag) {
        return false;
    }
    if let Some(object) = object {
        if flag != 0 {
            set_flag(object, 8, true);
            if let Some(sub) = sub {
                sub_call(sub);
            }
        } else {
            set_flag(object, 8, false);
        }
    }
    true
}

/// 対象・座標 3 float を抽出する。対象がありそのゲートが
/// 偽なら: デバッグフラグ時に名前をログ出力し、ハンドラ
/// 判定が偽なら警告して true。そうでなければ後段へ進む。
/// 対象が無いかゲートが真で、移動先があれば: カウンタが
/// 1 より大きければ管理 worker (0x109e, 自分, 移動先, x, y,
/// z) で呼んで true、そうでなければ移動 worker を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn move_object_to_target(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut f32, &mut f32, &mut f32) -> bool,
    this_object: Option<(u32, String, bool)>, // (id, name, gate)
    container: (usize, String, u32),
    handler_check: &mut dyn FnMut(u32) -> bool,
    debug_log: &mut dyn FnMut(&str),
    warn: &mut dyn FnMut(&str, u32, &str, u32),
    counter: i32,
    manager_move: &mut dyn FnMut(usize, u32, usize, usize, f64, f64, f64),
    plain_move: &mut dyn FnMut(usize, usize, f32, f32, f32),
    tls_debug: bool,
) -> bool {
    let mut target: Option<usize> = None;
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut z: f32 = 0.0;
    if !extract(args, &mut target, &mut x, &mut y, &mut z) {
        return false;
    }
    match this_object {
        Some((this_id, this_name, false)) => {
            if tls_debug {
                debug_log(&this_name);
            }
            if !handler_check(container.2) {
                warn(&container.1, container.2, &this_name, this_id);
                return true;
            }
        }
        _ => {
            if let Some(target) = target {
                let this_id = this_object.map(|(id, _, _)| id as usize).unwrap_or(0);
                if counter > 1 {
                    manager_move(0, 0x109e, this_id, target, x as f64, y as f64, z as f64);
                    return true;
                }
                plain_move(this_id, target, x, y, z);
            }
        }
    }
    true
}

/// 全クエスト走査: 旧フラグを読み 0 を書き、クエストリストを
/// 空終端まで辿り各クエストの対象リストへ (クエスト, 1)、
/// 段階リストへ (1) と (3) を順に呼び、最後に旧フラグへ
/// 戻す。TLS フラグ時は完了文と結果をログ出力する。
pub fn complete_all_quest_stages(
    flag: &mut i8,
    get_flag: &mut dyn FnMut() -> i8,
    quests: &[(&[usize], &[usize])], // (targets, stages) per quest
    complete_target: &mut dyn FnMut(usize, i32),
    complete_stage: &mut dyn FnMut(usize, i32),
    tls_flag: bool,
    result: f64,
    log: &mut dyn FnMut(f64),
) -> bool {
    let old = get_flag();
    *flag = 0;
    for (targets, stages) in quests {
        for &target in *targets {
            complete_target(target, 1);
        }
        for &stage in *stages {
            complete_stage(stage, 1);
            complete_stage(stage, 3);
        }
    }
    *flag = old;
    if tls_flag {
        log(result);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equipped_slot_range() {
        let mut out = 9.0;
        assert!(result_from_equipped_slot_match(
            &[0; 8],
            &mut |_, value| {
                *value = 0x25;
                true
            },
            &mut || [0x20, 0x25, 0x2d, 0x21],
            &mut out,
            false,
            &mut |_| {},
        ));
        assert_eq!(out, 1.0);
    }
}
