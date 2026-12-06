//! 007cce80〜007cfb90 区間: VATS 管理まわりの小さな関数群の下書き。

use crate::b121::common::{CallLog, Vec3};

/// 行148: 構築。基底シームの後、3つの vtable ポインタ相当トークンと文脈を置く。
pub fn va007ceaf0_ctor(value: i32, log: &mut CallLog) -> (u32, u32, u32, i32) {
    log.call("base_ctor");
    (0x00e1cd4c, 0x00e1cd38, 0x00e1cd1c, value)
}

/// 行150: 時刻比較。禁止フラグがあれば 0、選択された閾値を現在値が超えれば 1。
pub fn va007ceff0_cmp(blocked: bool, use_alt: bool, current: f32, t_main: f32, t_alt: f32) -> i32 {
    if blocked {
        return 0;
    }
    let t = if use_alt { t_alt } else { t_main };
    if current > t {
        return 1;
    }
    0
}

/// 行151: 部分オブジェクトへの転送。種別が 1 の2系統について、参照の有無で
/// 値または 0 を渡し、最後に参照を写す。
pub fn va007cf040_forward(has_sub: bool, kind3c: i32, kind40: i32, ref_value: Option<i32>, stored: &mut i32, log: &mut CallLog) {
    if has_sub {
        if kind3c == 1 {
            log.call1("forward_a", ref_value.unwrap_or(0));
        }
        if kind40 == 1 {
            log.call1("forward_b", ref_value.unwrap_or(0));
        }
    }
    *stored = ref_value.unwrap_or(0);
}

/// 行152: 倍率。種別4でなければ基本比。対象が無効なら 1、倍率が正ならそれ、
/// それ以外は定数シーム値を、分母比へ掛ける。
pub fn va007cf0c0_scale(kind: i32, has_target: bool, target_valid: bool, target_scale: f32, const_seam: f32, ratio_num: f32, ratio_den: f32) -> f32 {
    let mut result = 1.0f32;
    if kind == 4 {
        if has_target && !target_valid {
            result = 1.0;
        } else if has_target && target_scale > 0.0 {
            result = target_scale;
        } else {
            result = const_seam;
        }
    }
    ratio_num / ratio_den * result
}

/// 行153: 行152 と同形（対象フィールド名のみ異なる別関数）。
pub fn va007cf120_scale(kind: i32, has_source: bool, source_valid: bool, source_scale: f32, const_seam: f32, ratio_num: f32, ratio_den: f32) -> f32 {
    va007cf0c0_scale(kind, has_source, source_valid, source_scale, const_seam, ratio_num, ratio_den)
}

/// 行154: 要素の掃除。種別照会が真の要素について、参照の掃除と再構築シームを呼ぶ。
pub fn va007cf180_clean(item_valid: bool, has_ref04: bool, ref_id: i32, detected: bool, has_ref14: bool, log: &mut CallLog) {
    if item_valid {
        if has_ref04 {
            // 参照があり、検出シームが「見つからない」を返した場合だけ参照を落とす
            if ref_id != 0 && !detected {
                log.call("clear_item_ref");
            }
        }
        if has_ref14 {
            log.call("reset_item_ref");
        }
        log.call("rebuild_item");
    }
}

/// 行155: 保持ポインタがあれば解放シームを呼んで 0 にする。
pub fn va007cf1f0_free(unk14: &mut i32, log: &mut CallLog) {
    if *unk14 != 0 {
        log.call("free_block");
        *unk14 = 0;
    }
}

/// 行156: コマンド初期化。固定値群を順に置く。
pub fn va007cf210_init() -> (i32, bool, bool, bool, bool, i32, i32, i32, i32, f32, f32, f32) {
    (0x10, false, false, false, false, 0, 0, 0, 0x49, 0.0, 0.0, 0.0)
}

/// 行157: 構築時の参照解放。保持参照があれば減算し、0 になれば解放シーム。
/// その後4つのフィールドを初期化する。
pub fn va007cf2a0_ctor(ref_count: Option<i32>, log: &mut CallLog) -> (i32, i32, i32, i32) {
    if let Some(mut rc) = ref_count {
        rc -= 1;
        if rc == 0 {
            log.call("release_obj");
        }
    }
    (1, 0, 0, 0)
}

/// 行158: 2フィールドのどちらかがあれば真扱いで、unk00 を返す。
pub fn va007cf350_get(unk04: i32, unk00: i32) -> i32 {
    let found = (unk04 != 0 || unk00 != 0) as bool;
    if found {
        unk00
    } else {
        0
    }
}

/// 行159: 連鎖取得。自身が無ければ 0、両フィールドが無ければ 0、
/// 先頭が無ければ第2フィールド、あれば再帰する。
pub fn va007cf370_chain(chain: &[(i32, i32)], start: usize) -> i32 {
    // chain は (m00, m04 の次インデックス or 値) の簡易モデル:
    // m04 が 0 でない要素は次要素へ進み、終端で m00 を返す。
    let mut i = start;
    loop {
        if i >= chain.len() {
            return 0;
        }
        let (m00, m04) = chain[i];
        if m04 == 0 && m00 == 0 {
            return 0;
        }
        if m04 == 0 {
            return m00;
        }
        i = m04 as usize;
    }
}

/// 行164: 引数が無ければ保持値を使い、それが 2 以下なら 1 を返す。
pub fn va007cf990_check(arg: Option<u32>, held: u32) -> i8 {
    let q = arg.unwrap_or(held);
    if arg.is_some() || held != 0 {
        if q <= 2 {
            return 1;
        }
    }
    let _ = q;
    0
}

/// 行166: コマンド構築。初期化シームを呼んで自身を返す。
pub fn va007cfb80_make(log: &mut CallLog) -> &'static str {
    log.call("init_command");
    "self"
}

/// 行145（部分）: 初期化の外形。スキップ条件の算出、基底フォーム値の補完、
/// 手続き生成、幾何フラグ付け、所有者倍率の順序を写す。内部はシームに残す。
pub fn va007cd9b0_init(
    skip: bool,
    unk_f0: &mut i32,
    base_unk_a0: i32,
    base_is_special: bool,
    has_owner: bool,
    owner_is_vo: bool,
    owner_special: bool,
    owner_cond: bool,
    base_unk6c: f32,
    mult_const: f32,
    flag_c0_8: bool,
    handled_by_seam: bool,
    base_flag60_2: bool,
    base_unk7c: f32,
    base_unk80: f32,
    log: &mut CallLog,
) -> (f32, f32) {
    if *unk_f0 == 0 {
        *unk_f0 = base_unk_a0;
    }
    if base_is_special {
        log.call("form_flag(1)");
    }
    log.call("form_flag2(1)");
    log.call("or_flags(0x10000)");
    if has_owner && !skip {
        log.call("attach_owner");
    }
    log.call("clear_registered");
    log.call("ensure_process");
    log.call("setup_geometry");
    log.call("register_child");
    log.call("notify_owner");
    if !skip {
        log.call("after_init");
    }
    let mut unk_cc = base_unk6c;
    if !skip && has_owner && owner_is_vo && owner_special && owner_cond && *unk_f0 != 0 {
        unk_cc *= mult_const;
    }
    let mut handled = false;
    if !skip && flag_c0_8 {
        handled = handled_by_seam;
        log.call("try_handle");
    }
    let unk_dc = if !base_flag60_2 || base_unk7c <= 0.0 { base_unk80 } else { 0.0 };
    if !handled && !skip {
        log.call("finalize_init");
        log.call("release_ref");
    }
    (unk_cc, unk_dc)
}

/// 行152の比の既定使用を避けるための小物: 位置シーム（行160）。
/// 保持対象があればその位置、無ければ対象の現在位置＋高さの合成を返す。
pub fn va007cf390_pos(has_unk10: bool, unk10_pos: Vec3, zero_vec: Vec3, target_pos: Vec3, height: f32) -> Vec3 {
    let mut result = zero_vec;
    if has_unk10 {
        result = unk10_pos;
    }
    if result == zero_vec {
        result = target_pos.add(Vec3::new(0.0, 0.0, height));
    }
    result
}

#[cfg(test)]
#[path = "m05_impact_tests.rs"]
mod tests;
