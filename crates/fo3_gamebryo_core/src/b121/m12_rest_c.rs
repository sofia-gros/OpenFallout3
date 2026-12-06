//! 補完C: 残りの全行（保存列・構築・デバッグ表示・状態機械の外形）。

use crate::b121::common::{CallLog, Vec3};

/// 行169: 先頭要素の取り出し。終端セルでだけ値を書き、要素を解放して帰る。
pub fn va007d0060_take(chain: &[(i32, u8, bool)], out_value: &mut i32, out_flag: &mut u8, log: &mut CallLog) {
    for (i, &(v, f, has_extra)) in chain.iter().enumerate() {
        let is_last = i + 1 == chain.len();
        if !is_last && i + 1 < chain.len() {
            continue;
        }
        if is_last {
            *out_value = v;
            *out_flag = f;
            if has_extra {
                log.call("free_extra");
            }
            log.call("free_entry");
            log.call("remove_key");
            return;
        }
    }
}

/// 行172: 要素の削除。ID が一致する要素を連鎖から外す（先頭繰り上げ方式）。
pub fn va007d0570_remove(items: &mut Vec<(i32, bool)>, id: i32, global_id: &mut i32, log: &mut CallLog) {
    if id == *global_id {
        *global_id = 0;
    }
    let mut i = 0;
    while i < items.len() {
        if items[i].0 == id {
            if items[i].1 {
                log.call("free_extra");
            }
            log.call("free_entry");
            items.remove(i);
        } else {
            i += 1;
        }
    }
}

/// 行175（部分）: リスト操作の外形。3つの早期帰還と、引数bによる2分岐を写す。
pub fn va007d0710_list(has_items_flag: bool, global_timer: f32, list_empty: bool, head_type: i32, a: bool, b: bool, log: &mut CallLog) {
    if !has_items_flag {
        return;
    }
    if global_timer != 0.0 && list_empty {
        return;
    }
    if !a && !list_empty && head_type == 0xf {
        return;
    }
    if b {
        log.call("trim_list");
    } else {
        log.call("clear_list");
    }
}

/// 行176: 2フィールドへの書き込みの後、リスト操作シームを呼ぶ。
pub fn va007d0800_set(fields: &mut [i32; 2], first: i32, second: i32, log: &mut CallLog) {
    fields[0] = first;
    fields[1] = second;
    log.call("list_op(true,true)");
}

/// 行177: 対象の設定と再評価。保持が無ければ帰り、再評価と前進ループを行う。
pub fn va007d0830_set(target_slot: &mut i32, p: i32, has_m10: bool, log: &mut CallLog) {
    *target_slot = p;
    if !has_m10 {
        return;
    }
    log.call("reevaluate");
    log.call("advance_loop");
}

/// 行180（部分）: VATS 管理の外形。モード記録と早期帰還、タイマー減算、
/// スロット構築、末尾の残処理の順序を写す。
pub fn va007d0ae0_vats(mode: i32, list_empty: bool, log: &mut CallLog) -> bool {
    log.0.push(format!("mode_is_4={}", mode == 4));
    if mode != 4 {
        return false;
    }
    if !list_empty {
        log.call("vats_step");
    }
    true
}

/// 行183（部分）: デバッグ表示。状態別の文言と対象情報の表示順序を写す。
pub fn va007d18a0_debug(anim_state: i32, has_target: bool, out: &mut Vec<String>) {
    match anim_state {
        -1 => out.push("state_text_a".to_string()),
        1 => out.push("state_text_b".to_string()),
        2 => out.push("state_text_c".to_string()),
        3 => out.push("state_text_d".to_string()),
        _ => {}
    }
    if has_target {
        out.push("target_info".to_string());
    }
}

/// 行185: 読込列。基底読込→参照フィールド→武器解決→値。
pub fn va007d1a20_load_ops() -> Vec<&'static str> {
    vec!["base_load", "read_ref(value10)", "resolve_bound_object", "read(value18,1)"]
}

/// 行186: 再解決。基底シームの後、参照があれば再解決し、存在すれば使用マークを付ける。
pub fn va007d1a80_resolve(reference: &mut i32, resolved: i32, log: &mut CallLog) {
    log.call("base_resolve");
    if *reference != 0 {
        *reference = resolved;
    }
    if *reference != 0 {
        log.call("mark_used(1)");
    }
}

/// 行191: 対象への反映。保留があれば対象へ定数シーム値を置き、保留を落とす。
/// フラグがあれば対象データを汚し、状態を 2 にする。
pub fn va007d1f10_apply(pending: &mut bool, flag14: bool, target_value: &mut f32, const_seam: f32, state: &mut i32, log: &mut CallLog) {
    if *pending {
        *target_value = const_seam;
    }
    *pending = false;
    if flag14 {
        log.call("mark_dirty");
        *state = 2;
    }
}

/// 行192: 保存列。基底保存→4件→末尾の部分保存。
pub fn va007d1f50_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(+0x10,4,0)", "write(+0x14,1,0)", "write(+0x18,12,0)", "write(+0x24,12,0)", "write(+0x30,1,0)", "save_part+0x34"]
}

/// 行193: 読込列。基底読込→4件→末尾の部分読込。
pub fn va007d1fc0_load_ops() -> Vec<&'static str> {
    vec!["base_load", "read(unk10,4)", "read(unk14,1)", "read(unk18,12)", "read(unk24,12)", "read(unk30,1)", "load_part34"]
}

/// 行200: 読込列。基底読込→3値→武器解決。
pub fn va007d26e0_load_ops() -> Vec<&'static str> {
    vec!["base_load", "read(value10,4)", "read(value14,4)", "read(value18,4)", "resolve_weapon"]
}

/// 行202: デバッグ表示。状態0/1で文言を出す。
pub fn va007d2a50_debug(state: i32, has_weapon: bool, out: &mut Vec<String>) {
    match state {
        0 => out.push("state_text_a".to_string()),
        1 => {
            out.push("state_text_b".to_string());
            out.push(format!("weapon_info({})", has_weapon));
        }
        _ => {}
    }
}

/// 行213: 読込列。基底読込→4値→6つの部分読込→版分岐→2値。
pub fn va007d3040_load_ops(version: u32) -> Vec<&'static str> {
    let mut v = vec!["base_load", "read(unk10,4)", "read(unk14,4)", "read(unk18,4)", "read(unk1c,4)", "load_p20", "load_p28", "load_p30", "load_p38", "load_p40", "load_p48"];
    if version >= 0x12 {
        v.push("load_o60");
    }
    v.push("read(unk50,1)");
    v.push("read(unk54,4)");
    v
}

/// 行271: 構築。第14フィールドへ引数を置くのみ。
pub fn va007d9eb0_ctor(x: i32) -> i32 {
    x
}

/// 行272: 後始末。対象へ後始末シームを呼び、基底シームを呼ぶ。
pub fn va007d9ed0_cleanup(log: &mut CallLog) {
    log.call("actor_stop");
    log.call("finish_proc");
}

/// 行273: 保存列。基底保存→2値。
pub fn va007d9ef0_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(field10,4,0)", "write(field14,4,0)"]
}

/// 行274: 読込列。基底読込→2値。
pub fn va007d9f30_load_ops() -> Vec<&'static str> {
    vec!["base_load", "read(field10,4)", "read(field14,4)"]
}

/// 行277: 保存列。同値フラグの計算を含む。
pub fn va007da260_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(unk10,4,0)", "write(unk14,4,0)", "save_part", "write(unk20,12,0)", "write(unk2c,12,0)", "write(unk3c,1,0)", "write(unk3d,1,0)", "write(state,1,0)"]
}

/// 行278: 読込列。状態バイトの分岐で対象フィールドを選ぶ。
pub fn va007da310_load_ops(state_byte: u8) -> Vec<String> {
    let mut v: Vec<String> = vec!["base_load", "read(value10,4)", "read(value14,4)", "load_field18", "read(value20a,12)", "read(value2ca,12)", "read(value3c,1)", "read(value3d,1)", "read(state,1)"].iter().map(|s| s.to_string()).collect();
    if state_byte == 2 {
        v.push("value38_source=unkE0".into());
    } else if state_byte == 1 {
        v.push("value38_source=unkDC".into());
    }
    v
}

#[cfg(test)]
#[path = "m12_rest_c_tests.rs"]
mod tests;
