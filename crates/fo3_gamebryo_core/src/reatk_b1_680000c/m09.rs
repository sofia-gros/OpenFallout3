//! 波B1-8c その9: 弾薬表示・肢の可視性・VATS 効果アイドル。

/// 弾薬表示の状態（0x0068dfe0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AmmoState {
    pub base_loaded: f32,
    pub base_reserve: f32,
    pub loaded: f32,
    pub reserve: f32,
    pub shown: bool,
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
                    s.loaded = fmin(upper, s.reserve);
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
    if mode == 1 || mode == 3 || (mode == 2 && s.flag_f0) {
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
    for (i, l) in limbs.iter_mut().enumerate() {
        let value = l.tile_value;
        if l.flag2c {
            l.flag2f = false;
            if !blocked {
                if s.selected_part != l.part_id && part_value(l.part_id) != part_value(s.selected_part) {
                    if l.tile_current != value || value == 255.0 {
                        if l.tile_state != 1 {
                            // goto visibility
                        } else {
                            log("fade_to_value");
                        }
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
