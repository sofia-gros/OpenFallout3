//! 波B1-8c その5: ピッキング抵抗・参照リスト追加・タブ選択。

/// 線形補間（原典 LinearInterpolate と同じ式）。
pub fn lerp(a: f32, b: f32, lo: f32, hi: f32, v: f32) -> f32 {
    a + (b - a) * ((v - lo) / (hi - lo))
}

/// ピッキングメニューの状態（0x0068a7e0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PickState {
    pub forcing: bool,
    pub resistance: f32,
    pub cursor: (f32, f32),
}

/// ピッキング入力 seam。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PickInputs {
    pub min_res: f32,
    pub max_res: f32,
    pub min_mag: f32,
    pub max_mag: f32,
    pub min_xbox: f32,
    pub max_xbox: f32,
    pub mouse_min_pct: f32,
    pub mouse_max_pct: f32,
    pub lock_level: f32,
    pub actor_value: f32,
    pub tile_value: f32,
    pub noise_x: f32,
    pub noise_y: f32,
    pub gamepad: bool,
    pub stick: (i32, i32),
    pub mouse_delta: (i32, i32),
    pub sensitivity: f32,
    pub dial: (f32, f32),
    pub mouse_xy: (i32, i32),
    pub screen: (f32, f32),
}

/// 0x0068a7e0: タイルから8つの範囲値を読み /100 したマウス範囲を作る。
/// forcing 時は抵抗時間・大きさ・マウス量を計算 seam から得て各範囲で
/// 補間し、符号付きノイズを大きさで振ってカーソルへ加え、入力種別で
/// カーソルを進め、抵抗 = 大きさ×マウス量×入力長（10 で頭打ち、/5）を
/// 求めてダイヤル位置を通知する。非 forcing 時は抵抗 0 で、パッドなら
/// ダイヤル座標＋スティック、マウスならマウス座標へ直接合わせる。
/// 計算 seam の3値は calc 引数 (抵抗時間, 大きさ, マウス量)。
pub fn lockpick_update(
    s: &mut PickState,
    forcing: bool,
    inp: &PickInputs,
    calc: (f32, f32, f32),
    log: &mut dyn FnMut(&'static str),
) {
    let mouse_min = inp.mouse_min_pct / 100.0;
    let mouse_max = inp.mouse_max_pct / 100.0;
    let _ = (inp.min_xbox, inp.max_xbox, inp.tile_value, inp.lock_level, inp.actor_value);
    if forcing {
        s.forcing = true;
        log("arg_fa3:1");
        let (mut res_t, mut mag, mut mouse) = calc;
        res_t = lerp(inp.min_res, inp.max_res, 0.0, 1.0, res_t);
        let _ = res_t;
        let shake_x_raw = inp.noise_x;
        let shake_y_raw = inp.noise_y;
        mag = lerp(inp.min_mag, inp.max_mag, 0.0, 1.0, mag);
        let sx = if shake_x_raw >= 0.0 { inp.max_mag } else { -inp.max_mag };
        let sx_lo = if shake_x_raw >= 0.0 { inp.min_mag } else { -inp.min_mag };
        let shake_x = lerp(sx_lo, sx, -0.5, 0.5, shake_x_raw) * mag;
        let sy = if shake_y_raw >= 0.0 { inp.max_mag } else { -inp.max_mag };
        let sy_lo = if shake_y_raw >= 0.0 { inp.min_mag } else { -inp.min_mag };
        let shake_y = lerp(sy_lo, sy, -0.5, 0.5, shake_y_raw) * mag;
        mouse = lerp(mouse_min, mouse_max, 0.0, 1.0, mouse);
        s.cursor.0 += shake_x;
        s.cursor.1 += shake_y;
        let input_vec: (f32, f32);
        if inp.gamepad {
            let ix = (inp.stick.0 as f32 * inp.sensitivity) as i32;
            let iy = (-inp.stick.1 as f32 * inp.sensitivity) as i32;
            input_vec = (ix as f32, iy as f32);
            let scale = lerp(0.25, 0.5, 0.0, 1.0, mouse);
            s.cursor.0 += scale * input_vec.0;
            s.cursor.1 += scale * input_vec.1;
        } else {
            input_vec = (inp.mouse_delta.0 as f32, inp.mouse_delta.1 as f32);
            s.cursor.0 += input_vec.0 * mouse;
            s.cursor.1 += input_vec.1 * mouse;
        }
        let len = (input_vec.0 * input_vec.0 + input_vec.1 * input_vec.1).sqrt();
        s.resistance = mag * mouse * len;
        if s.resistance > 10.0 {
            s.resistance = 10.0;
        }
        s.resistance /= 5.0;
        log("cursor_update");
        log("dial_notify");
        let _ = inp.screen;
    } else {
        s.forcing = false;
        s.resistance = 0.0;
        log("arg_fa3:0");
        if inp.gamepad {
            let ix = (inp.stick.0 as f32 * inp.sensitivity) as i32;
            let iy = (-inp.stick.1 as f32 * inp.sensitivity) as i32;
            s.cursor = (inp.dial.0 + ix as f32, inp.dial.1 + iy as f32);
        } else {
            s.cursor = (inp.mouse_xy.0 as f32, inp.mouse_xy.1 as f32);
        }
        log("cursor_update");
    }
}

/// 固定32件の参照リスト（0x0069e670）。
#[derive(Clone, Debug, PartialEq)]
pub struct RefList {
    pub entries: [(u32, u32); 32],
    pub count: usize,
    pub first: Option<u32>,
    pub first_ref: u32,
    pub flag: bool,
}

impl Default for RefList {
    fn default() -> Self {
        RefList { entries: [(0, 0); 32], count: 0, first: None, first_ref: 0, flag: true }
    }
}

/// 0x0069e670: フラグを落とし、既存の所有者なら何もしない。
/// count+1>=32 なら満杯で戻る。末尾へ追加して count を増やし、
/// first が空なら first へも登録する。最後に通知 seam を呼ぶが、
/// 原典は増分後の添字（次のスロット）の参照を渡す癖があるため
/// それを再現する（新規追加直後は通常 0 が渡る）。
pub fn ref_list_append(l: &mut RefList, owner: u32, refobj: u32, notify: &mut dyn FnMut(u32)) {
    l.flag = false;
    for i in 0..l.count {
        if l.entries[i].0 == owner {
            return;
        }
    }
    if l.count + 1 >= 32 {
        return;
    }
    l.entries[l.count] = (owner, refobj);
    l.count += 1;
    if l.first.is_none() {
        l.first = Some(owner);
        l.first_ref = refobj;
    }
    notify(l.entries[l.count].1);
}

/// メニュータブの状態（0x006866b0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabState {
    pub sub_ready: bool,
    pub flag21c: bool,
    pub list_first: Option<u32>,
}

/// 0x006866b0: index>4 は無動作。フェード seam、タイルへ index を書き、
/// サブ ready なら初期化、flag21c なら再描画。1→flags(5)、2→flags(0x20)
/// で戻り、3→リストが非空なら先頭項目を適用して戻る。それ以外は
/// タイル trait 0xfa3 を 0 にする。
pub fn menu_tab_select(s: &TabState, index: u32, log: &mut dyn FnMut(&'static str)) {
    if index > 4 {
        return;
    }
    log("fade");
    if index == 1 {
        log("tile:4100:1");
    } else if index == 2 {
        log("tile:4100:2");
    } else if index == 3 {
        log("tile:4100:3");
    } else if index == 4 {
        log("tile:4100:4");
    } else {
        log("tile:4100:0");
    }
    if s.sub_ready {
        log("sub_init");
    }
    if s.flag21c {
        log("refresh");
    }
    match index {
        1 => {
            log("flags:5");
        }
        2 => {
            log("flags:32");
        }
        3 => {
            if s.list_first.is_some() {
                log("apply_first");
            } else {
                log("tile:4003:0");
            }
        }
        _ => log("tile:4003:0"),
    }
}
