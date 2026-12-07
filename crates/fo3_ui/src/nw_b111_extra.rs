//! B111 追加本実装 (CONT): トレースが閉じる小規模行をシーム分離で本実装する。

/// VA 00641c90: first を delete し、次に second を delete する（順序固定）。
pub fn b111_00641c90_destroy_pair(
    delete_first: &mut dyn FnMut(),
    delete_second: &mut dyn FnMut(),
) {
    delete_first();
    delete_second();
}

/// VA 00644790: グローバルが無ければそのまま None、有ればその value を返す。
pub fn b111_00644790_global_value(global: Option<i64>) -> Option<i64> {
    global
}

/// VA 00645840: グローバルがあり selected が引数と一致すれば selected を
/// 空にして true、そうでなければ何も変えず false。
pub fn b111_00645840_clear_selected(
    global_present: bool,
    selected: &mut Option<usize>,
    arg: usize,
) -> bool {
    if global_present && *selected == Some(arg) {
        *selected = None;
        return true;
    }
    false
}

/// VA 00645a70: グローバルがあれば active=false にし、その後に必ず
/// 独立フラグへ 1 を代入する（順序: active 代入 → フラグ代入）。
pub fn b111_00645a70_deactivate(active: Option<&mut bool>, flag: &mut u32) {
    if let Some(a) = active {
        *a = false;
    }
    *flag = 1;
}

/// VA 006483d0: 両グローバルと count>0 と data[0] が全て成立するときだけ
/// mode を代入し、mode=false なら flags|=1、mode=true なら flags&=~1。
pub fn b111_006483d0_set_mode(
    global_present: bool,
    target: Option<(&mut bool, &mut u32, usize, bool)>,
    mode: bool,
) {
    if !global_present {
        return;
    }
    if let Some((mode_slot, flags, count, first_present)) = target {
        if count > 0 && first_present {
            *mode_slot = mode;
            if !mode {
                *flags |= 1;
            } else {
                *flags &= !1u32;
            }
        }
    }
}

/// VA 00645920: 基準点 p から a, b までの差分の自己内積の絶対値を比べ、
/// d1>d2 で 1、d1<d2 で -1、等しければ 0。座標・内積・比較は全て f32 で、
/// 絶対値は内積を double へ広げてから取り f32 へ戻す（正典の精度順序どおり）。
pub fn b111_00645920_compare_distance(p: (f32, f32, f32), a: (f32, f32, f32), b: (f32, f32, f32)) -> i32 {
    let da = (a.0 - p.0, a.1 - p.1, a.2 - p.2);
    let d1 = ((da.0 * da.0 + da.1 * da.1 + da.2 * da.2) as f64).abs() as f32;
    let db = (b.0 - p.0, b.1 - p.1, b.2 - p.2);
    let d2 = ((db.0 * db.0 + db.1 * db.1 + db.2 * db.2) as f64).abs() as f32;
    if d1 > d2 {
        1
    } else if d1 < d2 {
        -1
    } else {
        0
    }
}

/// VA 006457b0: value を "%i" 書式化し slotA へ、定数文字列シームを slotB へ
/// 順にテキスト設定する（タグは両方とも 0xfc4、末尾引数 1）。
pub fn b111_006457b0_set_pair_text(
    value: i32,
    slot_a: usize,
    slot_b: usize,
    const_text: &str,
    set_text: &mut dyn FnMut(usize, &str),
) {
    let text = format!("{}", value);
    set_text(slot_a, &text);
    set_text(slot_b, const_text);
}

/// VA 00653590: item があり check(0) が真なら item.value のコピーを push する。
pub fn b111_00653590_collect_value(
    item: Option<(i64, &mut dyn FnMut(i32) -> bool)>,
    push: &mut dyn FnMut(i64),
) {
    if let Some((value, check)) = item {
        if check(0) {
            push(value);
        }
    }
}

/// VA 006482c0: グローバル・対象・count>0・first が全て成立すれば
/// remove(object, first) を呼び、その後 active=false にする。
pub fn b111_006482c0_remove_first(
    global_present: bool,
    target: Option<(u64, usize, bool)>,
    active: &mut bool,
    remove: &mut dyn FnMut(u64),
) {
    if !global_present {
        return;
    }
    if let Some((first, count, first_present)) = target {
        if count > 0 && first_present {
            remove(first);
            *active = false;
        }
    }
}

/// VA 00644490: 先にグローバルへ値シームの結果を代入する。object があり、
/// tile 値シームが 0.0 で text シームが真のときだけ set(object) し、
/// 再取得した値で set_value する（短絡順序を保持）。
pub fn b111_00644490_apply_if_clear(
    fetch_value: &mut dyn FnMut() -> u32,
    global_slot: &mut u32,
    object: Option<u64>,
    tile_value_is_zero: &mut dyn FnMut() -> bool,
    tile_has_text: &mut dyn FnMut() -> bool,
    set_object: &mut dyn FnMut(u64),
    set_value: &mut dyn FnMut(u32),
) {
    *global_slot = fetch_value();
    if let Some(obj) = object {
        if tile_value_is_zero() && tile_has_text() {
            set_object(obj);
            let value = fetch_value();
            set_value(value);
        }
    }
}

/// VA 00645660: check(0x3f5, 0) が偽なら定数テキストを設定し、その後に
/// 必ず値 0xfa3=0.0 を設定して state=0 にする。
pub fn b111_00645660_reset_state(
    check: &mut dyn FnMut(u32, i32) -> bool,
    const_text: &str,
    set_text: &mut dyn FnMut(&str),
    set_value: &mut dyn FnMut(u32, f32),
    state: &mut u32,
) {
    if !check(0x3f5, 0) {
        set_text(const_text);
    }
    set_value(0xfa3, 0.0);
    *state = 0;
}
