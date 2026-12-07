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
    /// 後段ブロック専用の判定結果 (前段の結果とは別入力)
    pub handler_ok: bool,
    /// フェード用オブジェクトの有無
    pub fader_present: bool,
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
        // 正典: alpha の零化は対象が存在するときだけ
        if s.fader_present {
            log("fader_zero");
        }
        return;
    }
    if !s.handler_ok && (s.flags & 0xc000) != 0 {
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
    holder_present: bool,
    timer_a_running: bool,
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
                        // dt は差を float 化してから double で 33.0 除算し、
                        // 減衰積も double 定数で double 計算して float へ格納する。
                        let dt = ((now.wrapping_sub(*decay_start)) as f32) as f64 / 33.0;
                        values[0] = (lights[0].v34 as f64
                            - (lights[0].v30 - lights[0].v2c).abs() as f64 * 0.014999999664723873 * dt)
                            as f32;
                        values[1] = (lights[1].v34 as f64
                            - (lights[1].v30 - lights[1].v2c).abs() as f64 * 0.006000000052154064 * dt)
                            as f32;
                    }
                    for i in 0..2 {
                        lights[i].v34 = values[i];
                    }
                    log("lights_update");
                    // 正典: 配置確定は保持オブジェクトがあるときだけ
                    if holder_present && (values[1] + values[0]) * 0.5 < 0.1 {
                        log("place:true");
                    }
                }
            }
        } else {
            log("place:false");
            log("timer_b_start");
            // タイマー停止だけが動作中条件の内側。記録クリアは無条件。
            if timer_a_running {
                log("timer_a_stop");
            }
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

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    fn base_state() -> TickState {
        TickState {
            enabled: true, svc_present: false, svc_ready: false, flag19: false,
            flags: 0xc000, tile_animating: false, tile_fa9_zero: false,
            class417_present: false, state_ok: false, handler_ok: true,
            fader_present: false, flag14: false, menu_state1: false,
            any_683f0: false, tick_now: 0, tick_deadline: 0, pending: None, unk1a8: -1,
        }
    }

    #[test]
    fn non_hit_clears_since_found_even_if_timer_stopped() {
        // 判別: 非ヒット時、タイマーが止まっていても記録はクリアされ、
        // 停止ログだけが出ない。
        let mut since = 123u32;
        let mut decay = 0u32;
        let mut lights = [LightPair::default(); 2];
        let mut logs = Vec::new();
        let r = proximity_value(true, true, false, false, 3, false, 5000, &mut since, &mut decay, 0.0, &mut lights, &mut |t| logs.push(t));
        assert_eq!(r, 100.0);
        assert_eq!(since, 0);
        assert!(!logs.contains(&"timer_a_stop"));
    }

    #[test]
    fn decay_uses_double_dt_and_products() {
        // 判別値: dt=1000ms, 値1.0, 差2.0 → double 計算の結果。
        // float 計算形では 0.09090912342071533 になり一致しない。
        let mut since = 1u32;
        let mut decay = 1000u32;
        let mut lights = [LightPair { v34: 1.0, v30: 3.0, v2c: 1.0 }, LightPair::default()];
        let mut logs = Vec::new();
        let r = proximity_value(true, true, false, false, 3, true, 2000, &mut since, &mut decay, 0.0, &mut lights, &mut |t| logs.push(t));
        assert_eq!(r, 0.0);
        assert_eq!(lights[0].v34 as f64, 0.09090910851955414f32 as f64);
    }

    #[test]
    fn tail_block_uses_handler_result_not_state_ok() {
        // state_ok=false でも handler_ok=true なら後段ブロックへ入らない
        let mut s = base_state();
        let mut logs = Vec::new();
        start_menu_tick(&mut s, &mut |t| logs.push(t));
        assert!(!logs.contains(&"confirm_leave"));
        // handler_ok=false なら入る (deadline 到達で confirm_leave)
        let mut s = base_state();
        s.handler_ok = false;
        let mut logs = Vec::new();
        start_menu_tick(&mut s, &mut |t| logs.push(t));
        assert!(logs.contains(&"confirm_leave"));
    }
}
