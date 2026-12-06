//! VATS 終了・更新・マーカー: 0068db00 / 006954a0 / 0068f9a0。

#[derive(Clone, Copy, Debug)]
pub struct VatsExitIn {
    pub menu_present: bool,
    pub menu_state: i32,
    pub unkf3: bool,
    pub tile_present: bool,
    pub ready: bool,
    pub roll: f32,
    pub threshold: f32,
    pub entry_allowed: bool,
}

/// 0x0068db00: VATS メニュー終了処理の分岐順（音・キュー状態・後始末）。
pub fn vats_exit(inp: &VatsExitIn) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if !inp.menu_present || inp.menu_state != 1 {
        return ev;
    }
    if !inp.unkf3 {
        ev.push("msg:0x3002");
    }
    ev.push("set_unkf3");
    if !inp.tile_present {
        ev.push("queue_state:0");
        ev.push("flag_clear");
        return ev;
    }
    ev.push("cleanup_input");
    ev.push("sound:UIVATSExitOrFail");
    ev.push("tile_fade");
    ev.push("menu_close");
    if inp.ready {
        ev.push("sound:UIVATSReady");
        if inp.entry_allowed && inp.roll <= inp.threshold {
            ev.push("add_entry:0x19");
            ev.push("target_notify");
        }
        ev.push("queue_state:4");
    } else {
        ev.push("queue_state:0");
        ev.push("flag_clear");
        ev.push("delete_controller");
    }
    ev.push("highlight_off");
    ev.push("highlight_update");
    ev.push("flag3_clear");
    ev
}

/// 0x006954a0: 体力割合（基礎値が正のときだけ割る）。
pub fn health_ratio(base: f32, current: f32) -> f32 {
    if base > 0.0 {
        current / base
    } else {
        0.0
    }
}

/// 0x006954a0: AP 割合。正典は体力 AV(0x10) を使う形のまま写す（検証フェーズ確認事項）。
pub fn ap_ratio(permanent: i32, current: i32) -> f32 {
    let mut ratio = std::cmp::max(0, permanent) as f32;
    if ratio != 0.0 {
        ratio = std::cmp::max(0, current) as f32 / ratio;
    }
    ratio
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gate {
    Return,
    ExitVats,
    HideTiles,
    Proceed,
}

/// 0x006954a0 冒頭のゲート判定順。
pub fn vats_update_gate(state_flag3: bool, menu423_present: bool, target_valid: bool, flags_ok: bool) -> Gate {
    if state_flag3 {
        return Gate::Return;
    }
    if menu423_present {
        return Gate::Return;
    }
    if !target_valid {
        return Gate::ExitVats;
    }
    if !flags_ok {
        return Gate::HideTiles;
    }
    Gate::Proceed
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub kind: i32,
    pub x: f32,
    pub y: f32,
    pub visible: bool,
    pub unk2d: bool,
    pub unk2e: bool,
}

/// 0x0068f9a0: 画面外なら非表示にして付随フラグを落とす。
pub fn marker_visibility(m: &mut Marker, screen_w: f32, screen_h: f32) -> bool {
    if !(m.x < 0.0 || m.x > screen_w || m.y < 0.0 || m.y > screen_h) {
        m.visible = true;
    } else {
        m.visible = false;
        m.unk2d = false;
        m.unk2e = false;
    }
    m.visible
}

/// 0x0068f9a0: 種別ごとの表示オフセット（中心より手前へ寄せる）。
pub fn marker_offset(kind: i32, x: f32, y: f32, half_w: i32, half_h: i32) -> (i32, i32) {
    match kind {
        3..=12 | 14 => (
            x as i32 + if (x as i32) > half_w { -100 } else { 100 },
            y as i32 + if (y as i32) > half_h { -50 } else { 50 },
        ),
        1 | 2 => (x as i32, y as i32 + if (y as i32) > half_h { -100 } else { 100 }),
        _ => (x as i32, y as i32),
    }
}

/// 正典の High(lo, Low(hi, v)) = まず上限、次に下限で挟む。
pub fn clamp_i(v: i32, lo: i32, hi: i32) -> i32 {
    std::cmp::max(lo, std::cmp::min(hi, v))
}

fn clamp_f(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

/// 0x0068f9a0: 重なり解消パス。 bounds は (150, 100)、最大で pass<=30 の間繰り返す。
/// 戻り値は実行したパス数。
pub fn separate_markers(pts: &mut [(f32, f32)], lo_x: i32, hi_x: i32, lo_y: i32, hi_y: i32) -> i32 {
    let bounds = (150.0f32, 100.0f32);
    let bounds_len = (bounds.0 * bounds.0 + bounds.1 * bounds.1).sqrt();
    let mut pass = 0;
    loop {
        let mut changed = false;
        pass += 1;
        for i in 0..pts.len() {
            for j in (i + 1)..pts.len() {
                let (mut ax, mut ay) = pts[i];
                let (mut bx, mut by) = pts[j];
                if (ax - bx).abs() < bounds.0 && (ay - by).abs() < bounds.1 {
                    if ax == bx && ay == by {
                        bx += 1.0;
                    }
                    let px = (ax - bx).abs() * 0.5 + if ax > bx { bx } else { ax };
                    let py = (ay - by).abs() * 0.5 + if ay > by { by } else { ay };
                    let (dax, day) = (ax - px, ay - py);
                    let la = (dax * dax + day * day).sqrt();
                    let (nax, nay) = if la > 0.0 { (dax / la, day / la) } else { (dax, day) };
                    ax = px + nax * (bounds_len * 0.5);
                    ay = py + nay * (bounds_len * 0.5);
                    let (dbx, dby) = (bx - px, by - py);
                    let lb = (dbx * dbx + dby * dby).sqrt();
                    let (nbx, nby) = if lb > 0.0 { (dbx / lb, dby / lb) } else { (dbx, dby) };
                    bx = px + nbx * (bounds_len * 0.5);
                    by = py + nby * (bounds_len * 0.5);
                    ax = clamp_f(ax, lo_x as f32, hi_x as f32);
                    ay = clamp_f(ay, lo_y as f32, hi_y as f32);
                    bx = clamp_f(bx, lo_x as f32, hi_x as f32);
                    by = clamp_f(by, lo_y as f32, hi_y as f32);
                    pts[i] = (ax, ay);
                    pts[j] = (bx, by);
                    changed = true;
                }
            }
        }
        if !(pass <= 30 && changed) {
            break;
        }
    }
    pass
}
