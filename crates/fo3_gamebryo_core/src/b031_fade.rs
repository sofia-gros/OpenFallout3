//! フェードノード群の下書き: 距離範囲クランプ、フェード距離判定、
//! 仮想結果へのフラグ設定、複製時のフィールドコピー、更新フェードの濃度計算。

/// グローバル関数ポインタが設定されていればそれを呼び、無ければ 1.0 を返す。
pub fn fade_factor_or_one(provider: Option<fn(usize) -> f32>, arg: usize) -> f32 {
    match provider {
        Some(f) => f(arg),
        None => 1.0,
    }
}

/// 仮想呼出し結果のオブジェクトに対してフラグビットを立てる。
/// 対象が無い、または結果が無い場合は何もしない。
pub fn set_flag_on_virtual_result(flags: Option<&mut u32>) {
    if let Some(f) = flags {
        *f |= 0x20000;
    }
}

/// 近距離・遠距離の設定。近距離が最小値未満なら最小値へ引き上げ、
/// その場合に限り遠距離も最小値の2倍未満なら2倍へ引き上げる。
pub fn set_fade_range(min_distance: f32, near: f32, far: f32) -> (f32, f32) {
    let mut near = near;
    let mut far = far;
    if near < min_distance {
        near = min_distance;
        if far < min_distance * 2.0 {
            far = min_distance * 2.0;
        }
    }
    (near, far)
}

/// フェード距離内かどうか。種別3のとき調整値を除算定数で割る。
/// 距離は二点差分の長さ×倍率で、負なら0に丸める。
/// フェード倍率が上限×定数を超えたら範囲外。
pub fn is_within_fade_distance(
    self_pos: [f32; 3],
    camera_pos: [f32; 3],
    camera_adjust: f32,
    kind: i32,
    adjust_divisor: f32,
    dist_mult: f32,
    upper: f32,
    upper_scale: f32,
) -> bool {
    let mut adjust = camera_adjust;
    if kind == 3 {
        adjust /= adjust_divisor;
    }
    let d = [
        self_pos[0] - camera_pos[0],
        self_pos[1] - camera_pos[1],
        self_pos[2] - camera_pos[2],
    ];
    let mut dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() * dist_mult;
    if dist < 0.0 {
        dist = 0.0;
    }
    let fade_mult = dist * adjust;
    if fade_mult > upper * upper_scale {
        return false;
    }
    true
}

/// 複合境界初期化で作られる固定名。
pub fn fade_animation_name() -> &'static str {
    "FadeNode Anim"
}

/// 複製時のコピー結果: フラグのクリアと3フィールドのコピー。
pub fn clone_fade_fields(src_flags: u32, near: f32, far: f32, kind: usize) -> (u32, f32, f32, usize) {
    (src_flags & 0xfffd_3fff, near, far, kind)
}

/// 値書込みの前段判定結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueWriteGate {
    /// グローバル無効フラグが0のときだけ先行処理が走る
    pub proceed: bool,
    /// 最初の値を保持フィールドへ書くかどうか
    pub store_first: bool,
    /// 子オブジェクトへ通知すべきかどうか（保持数>0 かつ未設定のとき）
    pub notify_child: bool,
}

/// 値書込みゲート: 無効フラグが立っていれば何もせず末尾呼出しのみ。
/// 値が正で、未設定判定が真で、保持数が正なら子へ通知する。
pub fn value_write_gate(disabled: bool, value: f32, not_set: bool, held_count: i32, has_child: bool) -> ValueWriteGate {
    if disabled != false {
        return ValueWriteGate { proceed: false, store_first: false, notify_child: false };
    }
    let mut notify = false;
    if value > 0.0 && not_set && held_count > 0 && not_set {
        notify = has_child;
    }
    ValueWriteGate { proceed: true, store_first: true, notify_child: notify }
}

/// 更新フェードの結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadeUpdate {
    /// 表示すべきかどうか
    pub visible: bool,
    /// フラグへ立てるビット（0x4000 側）
    pub set_flag: bool,
    /// 濃度フィールドへ書く値ペア
    pub alpha_pair: Option<f32>,
    /// 種別が 1/5/4/6 のとき現在時刻を記録して不可視で終わる
    pub record_time_and_hide: bool,
    /// 上限クランプが掛かったときの (遠, 近) 上書き
    pub clamped: Option<(f32, f32)>,
}

/// 更新フェード中核: 種別テーブル倍率・上限クランプ・距離フェードを計算する。
/// カメラ側グローバルが無い場合は濃度1.0で可視。
#[allow(clippy::too_many_arguments)]
pub fn update_fade_core(
    has_global: bool,
    scale_raw: f32,
    delta: [f32; 3],
    kind: i32,
    mult_table: &[f32],
    far: f32,
    near: f32,
    range_scale: f32,
    fade_floor: f32,
    last_seen: f32,
    now: f32,
) -> FadeUpdate {
    let alpha = 1.0f32;
    if !has_global {
        return FadeUpdate { visible: true, set_flag: true, alpha_pair: Some(alpha), record_time_and_hide: false, clamped: None };
    }
    let mut scale = scale_raw;
    let mut mult = 1.0f32;
    if kind > 0 && kind < 10 {
        mult = mult_table[kind as usize];
    }
    let mut far = far;
    let mut near = near;
    let mut clamped = None;
    let mut clear_and_zero = false;
    if kind == 6 {
        clear_and_zero = true;
    } else if far > 2600.0 {
        far = 2600.0;
        near = 1300.0;
        clamped = Some((far, near));
        if last_seen < now - 20.0 {
            clear_and_zero = true;
        }
    }
    if clear_and_zero {
        return FadeUpdate { visible: true, set_flag: false, alpha_pair: Some(0.0), record_time_and_hide: false, clamped };
    }
    if kind == 1 || kind == 5 || kind == 4 || kind == 6 {
        return FadeUpdate { visible: false, set_flag: false, alpha_pair: None, record_time_and_hide: true, clamped };
    }
    if mult > 0.0 {
        scale /= mult;
        let mut dist = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        if dist < 0.0 {
            dist = 0.0;
        }
        dist *= scale;
        let near_dist = near * range_scale;
        let far_dist = far * range_scale;
        if dist > far_dist {
            return FadeUpdate { visible: false, set_flag: false, alpha_pair: None, record_time_and_hide: false, clamped };
        }
        if dist > near_dist {
            let range = far_dist - near_dist;
            let fade = 1.0 - (dist - near_dist) / range;
            if fade < fade_floor {
                return FadeUpdate { visible: false, set_flag: false, alpha_pair: None, record_time_and_hide: false, clamped };
            }
        }
    } else if mult == 0.0 {
        return FadeUpdate { visible: true, set_flag: true, alpha_pair: Some(1.0), record_time_and_hide: false, clamped };
    }
    FadeUpdate { visible: true, set_flag: true, alpha_pair: Some(alpha), record_time_and_hide: false, clamped }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_clamps_only_inside_branch() {
        assert_eq!(set_fade_range(10.0, 5.0, 15.0), (10.0, 20.0));
        // near が最小以上なら far はそのまま
        assert_eq!(set_fade_range(10.0, 30.0, 15.0), (30.0, 15.0));
    }
    #[test]
    fn within_distance() {
        assert!(is_within_fade_distance([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], 1.0, 0, 2.0, 1.0, 10.0, 1.0));
        assert!(!is_within_fade_distance([0.0, 0.0, 0.0], [30.0, 40.0, 0.0], 1.0, 0, 2.0, 1.0, 10.0, 1.0));
        // 種別3: adjust 2.0/2.0=1.0 で同じ
        assert!(is_within_fade_distance([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], 2.0, 3, 2.0, 1.0, 10.0, 1.0));
    }
    #[test]
    fn clone_clears_bits() {
        assert_eq!(clone_fade_fields(0xffff_ffff, 1.0, 2.0, 7).0, 0xfffd_3fff);
    }
    #[test]
    fn update_fade_cases() {
        let table = [0.0; 10];
        // グローバル無し -> 可視・濃度1
        let r = update_fade_core(false, 1.0, [0.0; 3], 0, &table, 100.0, 10.0, 1.0, 0.0, 0.0, 0.0);
        assert!(r.visible && r.alpha_pair == Some(1.0));
        // 種別1 -> 時刻記録して不可視
        let r = update_fade_core(true, 1.0, [0.0; 3], 1, &table, 100.0, 10.0, 1.0, 0.0, 0.0, 0.0);
        assert!(!r.visible && r.record_time_and_hide);
        // 遠距離超過 -> 不可視 (mult はテーブル0だと mult==0 分岐になるため kind=0, mult_table[0]=1)
        let mut t = [0.0; 10];
        t[0] = 1.0;
        let r = update_fade_core(true, 1.0, [100.0, 0.0, 0.0], 0, &t, 50.0, 10.0, 1.0, 0.0, 0.0, 0.0);
        assert!(!r.visible);
        // 上限クランプ
        let r = update_fade_core(true, 1.0, [0.0; 3], 0, &t, 3000.0, 10.0, 1.0, 0.0, 100.0, 0.0);
        assert_eq!(r.clamped, Some((2600.0, 1300.0)));
    }
    #[test]
    fn gate_and_flag() {
        let g = value_write_gate(false, 1.0, true, 2, true);
        assert!(g.proceed && g.notify_child);
        assert!(!value_write_gate(true, 1.0, true, 2, true).proceed);
        let mut f = Some(0u32);
        set_flag_on_virtual_result(f.as_mut());
        assert_eq!(f, Some(0x20000));
        assert_eq!(fade_factor_or_one(None, 0), 1.0);
        assert_eq!(fade_animation_name(), "FadeNode Anim");
    }
}
