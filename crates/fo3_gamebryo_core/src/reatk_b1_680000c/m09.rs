//! 波B1-8c その9: 弾薬表示・肢の可視性・VATS 効果アイドル。

/// 弾薬表示の状態（0x0068dfe0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AmmoState {
    pub base_loaded: f32,
    pub base_reserve: f32,
    pub loaded: f32,
    pub reserve: f32,
    pub shown: bool,
    /// 表示時のゲージ比率 (0..1 へ丸めた値)
    pub gauge: Option<f32>,
}

/// 武器 seam。ammo_type は基礎フォームの種別（0x29=弾薬、0x55=特殊）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponInfo {
    pub kind: i32,
    pub clip: i32,
    pub capacity: i32,
    pub ammo_type: Option<u32>,
    pub extra_clip: Option<i32>,
    pub health: f32,
    pub w: i32,
}

fn fmin(a: f32, b: f32) -> f32 {
    if a > b { b } else { a }
}

/// 0x0068dfe0: 装備武器から装填数と予備数を求め、攻撃キュー効果で
/// 書き換える。種別 10/11 は武器容量が現在値。特殊フォーム (0x55) は
/// 予備 0。通常は在庫総数とクリップ（extra があればその値）から。
/// 効果: 9→装填=min(上限, 予備) かつ予備から同量減算、3〜6→装填を
/// 減らし尽きたら再装填して changed=true（尽きなければ changed=false
/// に戻る原典の癖を含む）、7/8→装填を 1.0 (定数 seam hi) 減らす。
/// 最後に弾薬フォームがあれば表示、無ければ非表示にし、書式化する。
/// inventory はフォーム種別から総数を引く seam。戻り値は changed。
#[allow(clippy::too_many_arguments)]
pub fn ammo_display(
    s: &mut AmmoState,
    weapon: Option<&WeaponInfo>,
    capacity_av: f32,
    effects: &[(i32, i32)],
    inventory: &dyn Fn(Option<u32>) -> i32,
    lo: f32,
    hi: f32,
) -> bool {
    s.base_loaded = 0.0;
    s.base_reserve = 0.0;
    let mut changed = false;
    if let Some(w) = weapon {
        let is_special = w.ammo_type == Some(0x55);
        let (mut current, mut available);
        match w.kind {
            10 | 11 => {
                current = w.capacity as f32;
                let total = inventory(Some(0)) as f32;
                available = total - current;
            }
            _ => {
                if is_special {
                    available = 0.0;
                    current = capacity_av;
                } else {
                    let ammo = if w.ammo_type == Some(0x29) { w.ammo_type } else { None };
                    let total = inventory(ammo);
                    let cur = match w.extra_clip {
                        Some(e) => e,
                        None => {
                            if total > w.clip { w.clip } else { total }
                        }
                    };
                    current = cur as f32;
                    available = total as f32 - current;
                }
            }
        }
        s.loaded = current;
        s.base_loaded = current;
        s.reserve = available;
        s.base_reserve = available;
        let upper = if is_special { capacity_av } else { w.clip as f32 };
        for &(kind, amount) in effects {
            match kind {
                9 => {
                    // 正典: 装填数はループ前の予備数から求める (現在の予備数ではない)
                    s.loaded = fmin(upper, available);
                    s.reserve -= fmin(upper, available);
                }
                3 | 4 | 5 | 6 => {
                    s.loaded = (s.loaded - amount as f32).max(0.0);
                    if s.loaded == 0.0 {
                        s.loaded = fmin(upper, s.reserve);
                        s.reserve -= fmin(upper, available);
                        s.reserve = s.reserve.max(0.0);
                        changed = true;
                    } else {
                        changed = false;
                    }
                }
                7 | 8 => {
                    s.loaded = (s.loaded - hi).max(0.0);
                }
                _ => {}
            }
            // ループを抜ける経路（キュー終端）でも表示判定は同じ
            let _ = lo;
        }
        s.shown = w.ammo_type == Some(0x29) || w.ammo_type == Some(0x55);
        // 正典: 表示時は体力比率を 0..1 へ丸めてゲージへ渡す
        if s.shown {
            let denom = if w.w != 0 { w.w as f32 } else { 1.0 };
            let ratio = w.health / denom;
            s.gauge = Some(if ratio < lo { lo } else if ratio > hi { hi } else { ratio });
        }
    } else {
        s.shown = false;
        s.reserve = 0.0;
        s.loaded = 0.0;
    }
    changed
}

/// 肢 seam（0x00692c70）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VisLimb {
    pub part_id: i32,
    pub flag2c: bool,
    pub flag2d: bool,
    pub flag2f: bool,
    pub tile_value: f32,
    pub tile_current: f32,
    pub tile_animating: bool,
    pub tile_state: i32,
}

/// 肢可視性の状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisState {
    pub flag_f0: bool,
    pub flag_f1: i32,
    pub selected_part: i32,
}

/// 0x00692c70: モードが 1/3、または 2 で flag_f0 があれば消灯経路
/// （値>0 のタイルを消して flag_f1=0）。そうでなければ flag_f1 が
/// 未初期化なら初期化して戻り、初期化済みなら: プレイヤー側の阻害
/// 条件（対象種別 2／判定不可／状態<=2）を満たせば何もせず、肢を走査
/// してハイライト条件 (eff0 または (非2d かつ 2c かつ 2f)) で早期
/// 確定し、選択肢（part_id==1）を覚える。第2走査では各肢について
/// フェード／点灯と、選択中部位との種別一致による visible trait 設定
/// を行う。part_value は部位値 seam、eff0 は追加判定 seam。
#[allow(clippy::too_many_arguments)]
pub fn limb_visibility(
    s: &mut VisState,
    mode: i32,
    limbs: &mut [VisLimb],
    holder_kind: i32,
    player_blocked_flag: bool,
    actor_state: Option<i32>,
    eff0: bool,
    part_value: &dyn Fn(i32) -> i32,
    log: &mut dyn FnMut(&'static str),
) {
    // 正典: 本体経路は mode が 1/3 でなく、かつ (mode != 2 || flag_f0) のとき。
    // それ以外が消灯経路。
    if !(mode == 1 || mode == 3 || (mode == 2 && !s.flag_f0)) {
        // 通常経路（下の本体）
    } else {
        for l in limbs.iter_mut() {
            if l.tile_value > 0.0 {
                log("tile_clear");
                l.tile_value = 0.0;
            }
        }
        s.flag_f1 = 0;
        return;
    }
    if s.flag_f1 != 1 {
        s.flag_f1 = 1;
        log("init_highlight");
        return;
    }
    let blocked = holder_kind == 2 || player_blocked_flag || actor_state.map(|v| v <= 2).unwrap_or(true);
    let mut selected: Option<usize> = None;
    if !blocked {
        for (i, l) in limbs.iter().enumerate() {
            if eff0 || (!l.flag2d && l.flag2c && l.flag2f) {
                log("mode3_set");
                return;
            }
            if l.part_id == 1 {
                selected = Some(i);
            }
        }
    }
    let other_type = part_value(s.selected_part);
    let n_limbs = limbs.len();
    // 正典: 第2走査のゲートは再取得した条件 (対象種別を含まない)
    let second_open = !player_blocked_flag && actor_state.map(|v| v > 2).unwrap_or(false);
    for (i, l) in limbs.iter_mut().enumerate() {
        let value = l.tile_value;
        if l.flag2c {
            l.flag2f = false;
            if second_open {
                if s.selected_part != l.part_id && part_value(l.part_id) != part_value(s.selected_part) {
                    // 部位が異なる側: (現在値 != 値 || 値 == 255) のときだけ
                    // 状態確認が 1 でなければ可視設定へ飛ぶ。それ以外は
                    // 無条件に値へのフェードを行う。
                    if (l.tile_current != value || value == 255.0) && l.tile_state != 1 {
                        // goto visibility (フェード無し)
                    } else {
                        log("fade_to_value");
                    }
                } else if l.tile_animating {
                    log("fade_in");
                }
            } else if selected == Some(i) || (selected.is_none() && i + 1 == n_limbs) {
                if l.tile_animating {
                    log("fade_in");
                }
            }
        } else if l.tile_current > 0.0 {
            log("fade_out");
        }
        let ty = part_value(l.part_id);
        let _ = other_type;
        if other_type == ty {
            log("visible:1");
        } else {
            log("visible:0");
        }
    }
}

/// VATS 効果アイドルの状態（0x0069f8d0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdleState {
    pub has_camera: bool,
    pub flag_b4: bool,
    pub flag_b5: bool,
    pub flag284: bool,
    pub flag298: bool,
    pub unk240: i32,
    pub flag118: bool,
    pub flag1ab: bool,
    pub unk23c: i32,
    pub has_tile: bool,
    pub tile_done: bool,
    pub state: i32,
    pub unk10: i32,
    pub start_deadline: f32,
    pub done: [bool; 16],
    pub flag119: [bool; 16],
    pub times_b: [u32; 16],
    pub scaled: [u32; 16],
    pub unk2c8: u32,
}

/// 0x0069f8d0: カメラが無ければフラグ2件を落として戻る。b4 なら
/// タイマー更新、他方は 284 の更新／期限での開始／常時更新／状態 1
/// での追加更新。298 なら別更新。タイル完了時はリセット一式。
/// 最後に16件のタスク対を走査し、両方完了済みで未処理なら双方を
/// 削除して時刻を記録する（scaled = unk2c8 * timeA）。
pub fn vats_effect_idle(
    s: &mut IdleState,
    time: f32,
    tasks: &[(bool, bool, u32, u32); 16],
    log: &mut dyn FnMut(&'static str),
) {
    if !s.has_camera {
        s.flag_b4 = false;
        s.flag_b5 = false;
        return;
    }
    if s.flag_b4 {
        log("e2a0");
    } else {
        if s.flag284 {
            log("e230");
        } else if time > s.start_deadline {
            log("e0f0");
        }
        log("e1a0");
        if s.state == 1 && s.unk10 != -1 {
            log("e1f0");
        }
    }
    if s.flag298 {
        log("e150");
    }
    if s.has_tile && s.tile_done {
        log("target_reset");
        s.unk240 = 0;
        if s.has_camera && s.flag_b4 {
            s.flag_b4 = false;
            s.flag_b5 = false;
        }
        s.flag118 = false;
        s.unk23c = -1;
        s.has_tile = false;
        s.has_camera = false;
        s.flag118 = false;
        s.flag1ab = false;
    }
    log("idle_banner");
    for i in 0..16 {
        let (has_b, has_a, tb, ta) = tasks[i];
        if s.has_camera && has_b && has_a {
            if tb != u32::MAX && ta != u32::MAX && !s.done[i] {
                s.done[i] = true;
                s.flag119[i] = false;
                s.times_b[i] = tb;
                s.scaled[i] = s.unk2c8.wrapping_mul(ta);
                log("task_pair_done");
            }
        }
    }
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    fn limb(part: i32) -> VisLimb {
        VisLimb { part_id: part, flag2c: false, flag2d: false, flag2f: false, tile_value: 1.0, tile_current: 1.0, tile_animating: false, tile_state: 0 }
    }

    #[test]
    fn mode0_takes_body_path_not_clear() {
        // 正典: mode 0 は本体経路 (flag_f1 未初期化なら初期化して戻る)
        let mut s = VisState::default();
        let mut limbs = vec![limb(0)];
        limb_visibility(&mut s, 0, &mut limbs, 0, false, Some(3), false, &|_| 0, &mut |_| {});
        assert_eq!(s.flag_f1, 1);
        assert_eq!(limbs[0].tile_value, 1.0);
    }

    #[test]
    fn mode1_clears() {
        let mut s = VisState { flag_f0: false, flag_f1: 1, selected_part: 0 };
        let mut limbs = vec![limb(0)];
        limb_visibility(&mut s, 1, &mut limbs, 0, false, Some(3), false, &|_| 0, &mut |_| {});
        assert_eq!(limbs[0].tile_value, 0.0);
        assert_eq!(s.flag_f1, 0);
    }

    #[test]
    fn mode2_without_flag_clears_with_flag_bodies() {
        let mut s = VisState { flag_f0: false, flag_f1: 1, selected_part: 0 };
        let mut limbs = vec![limb(0)];
        limb_visibility(&mut s, 2, &mut limbs, 0, false, Some(3), false, &|_| 0, &mut |_| {});
        assert_eq!(limbs[0].tile_value, 0.0);
    }

    #[test]
    fn differing_part_equal_value_still_fades_to_value() {
        // 判別: 部位が異なる側で現在値==値 かつ 値!=255 のとき、
        // フェードインではなく値へのフェードが記録される。
        let mut s = VisState { flag_f0: false, flag_f1: 1, selected_part: 1 };
        let mut l = limb(2);
        l.flag2c = true;
        l.tile_value = 100.0;
        l.tile_current = 100.0;
        l.tile_animating = true;
        let mut limbs = vec![l];
        let mut logs = Vec::new();
        limb_visibility(&mut s, 0, &mut limbs, 0, false, Some(3), false, &|p| p, &mut |t| logs.push(t));
        assert!(logs.contains(&"fade_to_value"));
        assert!(!logs.contains(&"fade_in"));
        // (現在値 != 値) かつ状態確認 != 1 ではフェード無し。
        let mut l2 = limb(2);
        l2.flag2c = true;
        l2.tile_value = 100.0;
        l2.tile_current = 50.0;
        l2.tile_state = 0;
        let mut limbs = vec![l2];
        let mut logs = Vec::new();
        limb_visibility(&mut s, 0, &mut limbs, 0, false, Some(3), false, &|p| p, &mut |t| logs.push(t));
        assert!(!logs.contains(&"fade_to_value"));
    }

    #[test]
    fn kind9_loaded_uses_original_available() {
        let w = WeaponInfo { kind: 0, clip: 10, capacity: 0, ammo_type: Some(0x29), extra_clip: Some(0), health: 0.5, w: 2 };
        let mut st = AmmoState::default();
        // effects: kind9 を2回。2回目は reserve が減った後でも available 基準
        ammo_display(&mut st, Some(&w), 0.0, &[(9, 0), (9, 0)], &|_| 25, 0.0, 1.0);
        assert_eq!(st.loaded, 10.0); // min(10, available=25)
        assert_eq!(st.gauge, Some(0.25));
    }
}
