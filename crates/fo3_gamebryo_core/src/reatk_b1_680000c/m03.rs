//! 波B1-8c その3: 上限未満判定・明るさ更新・効果適用・Pipboy キー処理。

/// 0x00685a70: 引数（値ポインタ）が無ければ false。メニューが有効なら
/// その index、無ければ -1。(!b28 || cac || index==-1) なら index=16 に
/// 差し替える。最後に current(index) < maximum(index) を返す。
/// read は index から (maximum, current) を引く seam。
pub fn below_max(
    arg_present: bool,
    menu_index: Option<i32>,
    flag_b28: bool,
    flag_cac: bool,
    read: &dyn Fn(i32) -> (i32, i32),
) -> bool {
    if !arg_present {
        return false;
    }
    let mut index = menu_index.unwrap_or(-1);
    if !flag_b28 || flag_cac || index == -1 {
        index = 16;
    }
    let (maximum, current) = read(index);
    current < maximum
}

/// 明るさメニューの状態（0x0068c840）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrightState {
    pub value74: f32,
    pub value78: f32,
    pub valueac: f32,
    pub dragging: bool,
    pub last_time: u32,
    pub unk8c: u32,
}

/// 0x0068c840: メニューが無ければタイル trait を 0 にして戻る。あれば
/// 1 にし位置更新を行う。ゲームパッド経路では trait 0xfa1/0xfa2 を読み、
/// 判定 0 で確定処理、それ以外はアイドル。マウス経路ではヒットで
/// ルート trait を 0、ドラッグ中なら確定処理。アイドル時は rate で
/// valueac を減衰させ下限で丸め、音2件を止める。最後に常時処理と
/// タイル反映（valueac/100）と現在/最大の書式化を行う。
/// 各外部呼び出しは log seam へ記録する。rate/tile_value は seam 値。
#[allow(clippy::too_many_arguments)]
pub fn brightness_update(
    s: &mut BrightState,
    menu_exists: bool,
    gamepad_branch: bool,
    pad_check: i32,
    mouse_hit: bool,
    mouse_down_edge: bool,
    mouse_down_held: bool,
    mouse_xy: (f32, f32),
    pad_xy: (f32, f32),
    now: u32,
    rate: f32,
    tile_min_source: f32,
    min_curve: &dyn Fn(f32) -> f32,
    sound_a_playing: bool,
    sound_b_playing: bool,
    log: &mut dyn FnMut(&'static str),
) {
    if !menu_exists {
        log("tile_flag:0");
        return;
    }
    log("tile_flag:1");
    log("update_pos");
    let mut idle = false;
    if gamepad_branch {
        if pad_check == 2 {
            s.value74 = pad_xy.0;
            s.value78 = pad_xy.1;
        }
        if pad_check == 0 {
            log("confirm_on");
            log("apply_brightness");
        } else {
            idle = true;
        }
    } else {
        if mouse_hit {
            log("root_fa9:0");
        } else {
            log("root_fa9:255");
        }
        // 正典: 座標の代入は押下エッジのみで行う (held とは無関係)
        if mouse_down_edge {
            s.value74 = mouse_xy.0;
            s.value78 = mouse_xy.1;
        }
        let held = (mouse_down_held && s.dragging) || (mouse_down_edge && mouse_hit);
        s.dragging = held;
        if held {
            log("confirm_on");
            log("apply_brightness");
        } else {
            idle = true;
        }
    }
    if idle {
        // 正典: 下限は曲線を trait/100 へ適用してから 100 倍する
        let min_value = min_curve(tile_min_source / 100.0) * 100.0;
        s.valueac -= ((now.wrapping_sub(s.last_time)) as f32 / 1000.0) * rate;
        if s.valueac < min_value {
            s.valueac = min_value;
        }
        s.last_time = now;
        s.unk8c = now;
        log("confirm_off");
        if sound_a_playing {
            log("sound_a_stop");
        }
        if sound_b_playing {
            log("sound_b_stop");
        }
    }
    log("finalize");
    log("tile_valueac");
    log("format_hp");
}

/// 効果適用先の大域状態（0x0069e990）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectGlobals {
    pub g_value: f32,
    pub g_c1: f32,
    pub g_c2: f32,
    pub rect: [f32; 4],
    pub ref_a: u32,
    pub ref_b: u32,
    pub dirty: bool,
}

/// 0x0069e990: ビューポート矩形を取得し、対象の現在値・定数2件・矩形・
/// 参照2件（片方は source の取得結果）を大域へコピーして dirty を立てる。
pub fn effect_apply(value: f32, rect: [f32; 4], first_ref: u32, source_ref: u32, c1: f32, c2: f32) -> EffectGlobals {
    EffectGlobals {
        g_value: value,
        g_c1: c1,
        g_c2: c2,
        rect,
        ref_a: first_ref,
        ref_b: source_ref,
        dirty: true,
    }
}

/// Pipboy キー処理の状態（0x006869d0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyState {
    pub has_selection: bool,
    pub tab: i32,
    pub sub: i32,
    pub tile_faf_set: bool,
    /// 繰り返し期限 (0 = 未設定)
    pub repeat_deadline: u32,
}

/// 0x006869d0: Pipboy のキー入力処理。ゲート（メニュー表示＋フラグ）を
/// 通過しなければ false。選択中はキー 1/2/4/3 を部位スロットへ写し、
/// スロット 6 以上なら何もせず true、未満なら部位確定＋ハイライト値
/// 反映＋音。0xd/0xe は value>=1 でページ送り。タブ移動キー 4/3 は
/// 循環。タブ 0 ではキー 1/2 の段移動、9 の確定分岐、0xb の確定分岐。
/// 最後にスクロール seam へ落ちる（ここでは scroll_delta 引数で表現し、
/// 変化があればタイル現在値をずらす）。
/// slot_of/highlight/can_step は seam、時刻 seam は tick 引数。
#[allow(clippy::too_many_arguments)]
pub fn pipboy_key(
    s: &mut KeyState,
    key: i32,
    value: f32,
    gate_ok: bool,
    slot_of: &dyn Fn(i32) -> i32,
    highlight_value: bool,
    can_step: &dyn Fn(i32) -> bool,
    scroll_delta: i32,
    tick_now: u32,
    tick_gate: u32,
    repeat_source: i32,
    tile_1004: f32,
    tile_1005: f32,
    log: &mut dyn FnMut(&'static str),
) -> bool {
    if !gate_ok {
        return false;
    }
    if s.has_selection && matches!(key, 1 | 2 | 4 | 3) {
        let idx = match key {
            1 => 0,
            2 => 1,
            4 => 2,
            _ => 3,
        };
        let slot = slot_of(idx);
        if slot >= 6 {
            return true;
        }
        log("set_part");
        let _ = highlight_value;
        log("tile_faf");
        log("sound:UIPipBoyHighlight");
        return true;
    }
    if (key == 0xd || key == 0xe) && value >= 1.0 {
        log("page:24");
        if key == 0xd {
            log("page_prev");
        } else {
            log("page_next");
        }
        return true;
    }
    let v = s.tab;
    if key == 4 {
        s.tab = if v == 0 { 4 } else { v - 1 };
        log("tab_sound");
        return true;
    }
    if key == 3 {
        s.tab = if v == 4 { 0 } else { v + 1 };
        log("tab_sound");
        return true;
    }
    // キー 1/2・9・0xb はすべて v==0 のブロックの内側。
    // v!=0 のときはどれにも入らずスクロールへ落ちる。
    if v == 0 {
        if key == 1 || key == 2 {
            let step = if key != 1 { 1 } else { -1 };
            let w = s.sub + step;
            if can_step(w) {
                s.sub = w;
                match w {
                    0 => log("tile_e4"),
                    1 => log("tile_e8"),
                    2 => log("tile_ec"),
                    _ => {}
                }
                log("scroll_anim");
                return true;
            }
        }
        if key == 9 {
            match s.sub {
                0 => {
                    log("v0c:10");
                    return true;
                }
                1 => {
                    log("v0c:11");
                    return true;
                }
                _ => return false,
            }
        } else if key == 0xb {
            match s.sub {
                0 => {
                    if s.has_selection {
                        return false;
                    }
                    if !s.tile_faf_set {
                        return false;
                    }
                    log("v0c:9");
                    log("sound:UIMenuOK");
                    return true;
                }
                1 => {
                    log("v0c:31");
                    return true;
                }
                _ => return false,
            }
        }
    }

    // scroll: デルタがあり時刻ゲートを通過したら現在値をずらす。
    // 正典: この節の後も戻り値は false のまま。値が変化したら繰り返し
    // 期限を更新し (既存期限があれば tile 0x1004、無ければ 0x1005 の
    // 整数化が加算量)、デルタ 0 では期限を 0 へ戻す。
    let _ = repeat_source;
    if scroll_delta != 0 {
        if tick_now > tick_gate {
            log("scroll_value");
            let add = if s.repeat_deadline != 0 { tile_1004 as i32 } else { tile_1005 as i32 };
            s.repeat_deadline = tick_now.wrapping_add(add as u32);
        }
    } else {
        s.repeat_deadline = 0;
    }
    false
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    fn key_state(tab: i32) -> KeyState {
        KeyState { has_selection: false, tab, sub: 0, tile_faf_set: true, repeat_deadline: 0 }
    }

    #[test]
    fn key9_and_0xb_require_tab0() {
        // 判別: v!=0 ではキー 9/0xb は確定分岐へ入らずスクロールへ落ちる。
        let mut s = key_state(2);
        let mut logs = Vec::new();
        let r = pipboy_key(&mut s, 9, 0.0, true, &|_| 0, false, &|_| false, 0, 0, 0, 0, 1.0, 1.0, &mut |t| logs.push(t));
        assert!(!r);
        assert!(!logs.contains(&"v0c:10"));
        let mut s = key_state(2);
        let mut logs = Vec::new();
        let r = pipboy_key(&mut s, 0xb, 0.0, true, &|_| 0, false, &|_| false, 0, 0, 0, 0, 1.0, 1.0, &mut |t| logs.push(t));
        assert!(!r);
        assert!(!logs.contains(&"v0c:31"));
        // v==0 では従来どおり入る。
        let mut s = key_state(0);
        let mut logs = Vec::new();
        let r = pipboy_key(&mut s, 9, 0.0, true, &|_| 0, false, &|_| false, 0, 0, 0, 0, 1.0, 1.0, &mut |t| logs.push(t));
        assert!(r);
        assert!(logs.contains(&"v0c:10"));
    }

    #[test]
    fn scroll_never_returns_true_and_sets_deadline() {
        let mut s = key_state(1);
        let r = pipboy_key(&mut s, 0, 0.0, true, &|_| 0, false, &|_| false, 3, 100, 0, 0, 5.0, 7.0, &mut |_| {});
        assert!(!r);
        assert_eq!(s.repeat_deadline, 107); // 期限0だったので tile_1005 の 7 を加算
        let r = pipboy_key(&mut s, 0, 0.0, true, &|_| 0, false, &|_| false, 0, 200, 0, 0, 5.0, 7.0, &mut |_| {});
        assert!(!r);
        assert_eq!(s.repeat_deadline, 0); // デルタ0でリセット
    }

    #[test]
    fn mouse_edge_assigns_without_held() {
        let mut s = BrightState::default();
        let mut logs = Vec::new();
        brightness_update(&mut s, true, false, 0, false, true, false, (11.0, 22.0), (0.0, 0.0), 0, 1.0, 50.0, &|x| x, false, false, &mut |t| logs.push(t));
        assert_eq!((s.value74, s.value78), (11.0, 22.0));
    }
}
