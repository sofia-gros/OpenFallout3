//! 波B1-8c その7: スタートメニュー毎フレーム・近接判定・参照フィルタ。

/// スタートメニューの毎フレーム状態（0x00683fc0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TickState {
    pub enabled: bool,
    pub svc_present: bool,
    pub svc_ready: bool,
    pub flag19: bool,
    pub flags: u32,
    pub tile_animating: bool,
    pub tile_fa9_zero: bool,
    pub class417_present: bool,
    pub state_ok: bool,
    pub flag14: bool,
    pub menu_state1: bool,
    pub any_683f0: bool,
    pub tick_now: u32,
    pub tick_deadline: u32,
    pub pending: Option<bool>,
    pub unk1a8: i32,
}

/// フラグ bit 判定（原典 Flag(n) は bit n ではなく検証済みフラグ集合の
/// 参照だが、ここでは flags の bit として seam 化する）。
fn flag(s: &TickState, bit: u32) -> bool {
    s.flags & (1 << bit) != 0
}

/// 0x00683fc0: 無効なら即戻る。サービスがあれば更新し、flag19 かつ
/// ready で確定処理＋flags の 0x80000 除去と 0x10 設定。続いて下位更新、
/// 終了判定で戻り、flag16 経路（タイル 0xfa9 が 0 で別クラス不在なら
/// フェード処理して戻る）、flags&0xc000 経路（flag14 なら切替判定、
/// 他方は期限で確定）、pending の消化（onDone で flags|=2）、
/// 最後に unk1a8>=0 かつ対象メニューが state 1 なら仕上げを行う。
pub fn start_menu_tick(s: &mut TickState, log: &mut dyn FnMut(&'static str)) {
    if !s.enabled {
        return;
    }
    if s.svc_present {
        log("svc_update");
        if s.flag19 && s.svc_ready {
            log("svc_commit");
            s.flags = (s.flags & !0x80000) | 0x10;
        }
    }
    log("sub_update");
    if s.state_ok {
        return;
    }
    if flag(s, 16) {
        if !s.tile_animating {
            return;
        }
        if !s.tile_fa9_zero {
            return;
        }
        if s.class417_present {
            return;
        }
        log("fade_out");
        log("to_title");
        log("fader_zero");
        return;
    }
    if !s.state_ok && (s.flags & 0xc000) != 0 {
        if s.flag14 {
            if s.menu_state1 {
                s.flags = (s.flags & !0x4000) | 0x8000;
                s.tick_deadline = s.tick_now + 1000;
                log("switch_menu");
            } else if !s.any_683f0 {
                log("switch_menu");
                s.flags &= !0x4002;
            }
        } else if s.tick_now >= s.tick_deadline {
            log("confirm_leave");
            s.flags &= !0x8002;
        }
    }
    if let Some(on_done) = s.pending.take() {
        log("pending_run");
        if on_done {
            log("pending_done");
            s.flags |= 2;
        }
    }
    if s.unk1a8 < 0 {
        return;
    }
    if !s.menu_state1 {
        return;
    }
    log("finish_update");
}

/// 近接判定のライト seam（0x0068beb0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightPair {
    pub v34: f32,
    pub v30: f32,
    pub v2c: f32,
}

/// 0x0068beb0 の中核: カメラとペアが無ければ 0。リストを整列させ、
/// 項目が2件超なら各隣接ペアについて四角形ヒット seam を評価する。
/// ヒット持続時は経過時間で2ライトの値を減衰させ（係数 0.015 と
/// 0.006、dt=(now-unk8c)/33）、平均が 0.1 未満なら配置確定する。
/// 非ヒット時は配置解除とタイマー切替。最後にノイズ位置を更新し、
/// 戻り値はヒット時 0、非ヒット時 100。
/// 閾値は lerp(500,0, 0,100, skill) = 500-5*skill。
#[allow(clippy::too_many_arguments)]
pub fn proximity_value(
    has_camera: bool,
    has_pair: bool,
    item_count: usize,
    quad_hit: bool,
    now: u32,
    since_found: &mut u32,
    decay_start: &mut u32,
    skill: f32,
    lights: &mut [LightPair; 2],
    log: &mut dyn FnMut(&'static str),
) -> f32 {
    if !has_camera || !has_pair {
        return 0.0;
    }
    log("sort_list");
    let mut found = false;
    if item_count > 1 {
        if quad_hit {
            found = true;
        }
        if found && *since_found == 0 {
            *since_found = now;
        }
        if found {
            log("timer_a_start");
            if *since_found > 0 {
                let threshold = 500.0f32 - 5.0 * skill;
                if now.wrapping_sub(*since_found) > threshold as u32 {
                    let mut values = [lights[0].v34, lights[1].v34];
                    if *decay_start == 0 {
                        *decay_start = now;
                    } else {
                        let dt = (now.wrapping_sub(*decay_start)) as f32 / 33.0;
                        values[0] -= (lights[0].v30 - lights[0].v2c).abs() * 0.014999999664723873 * dt;
                        values[1] -= (lights[1].v30 - lights[1].v2c).abs() * 0.006000000052154064 * dt;
                    }
                    for i in 0..2 {
                        lights[i].v34 = values[i];
                    }
                    log("lights_update");
                    if (values[1] + values[0]) * 0.5 < 0.1 {
                        log("place:true");
                    }
                }
            }
        } else {
            log("place:false");
            log("timer_b_start");
            log("timer_a_stop");
            *since_found = 0;
        }
    }
    log("noise_update");
    if found {
        0.0
    } else {
        100.0
    }
}

/// 参照候補 seam（0x006911f0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefCand {
    pub pos: [f32; 3],
    pub flags0b: u32,
    pub available: bool,
    pub state: Option<i32>,
    pub target_is_player: bool,
}

/// プレイヤー情報 seam。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerInfo {
    pub pos: [f32; 3],
    pub proc_state: Option<i32>,
}

/// 0x006911f0: 常に false を返すフィルタ。通過条件を全て満たしたとき
/// だけ候補をリストへ追加する（追加しても戻り値は false のまま）。
/// 順序: プレイヤー処理中(state<=2)かつ距離超過→除外、flags&1 なし→
/// 除外、利用不可→除外、state が 0x0b/0x0c→除外、対象がプレイヤー→除外。
pub fn reference_filter(r: &RefCand, p: &PlayerInfo, dist_limit: f32, append: &mut dyn FnMut(u32)) -> bool {
    let dx = p.pos[0] - r.pos[0];
    let dy = p.pos[1] - r.pos[1];
    let dz = p.pos[2] - r.pos[2];
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    if let Some(st) = p.proc_state {
        if st <= 2 && distance > dist_limit {
            return false;
        }
    }
    if r.flags0b & 1 == 0 {
        return false;
    }
    if !r.available {
        return false;
    }
    if let Some(st) = r.state {
        if st == 0x0b || st == 0x0c {
            return false;
        }
    }
    if r.target_is_player {
        return false;
    }
    append(1);
    false
}
