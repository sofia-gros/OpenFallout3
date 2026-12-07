//! 波B1-8c その10: ノブ初期化・VATS アクション処理。

/// ノブメニューの状態（0x00697f00）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KnobState {
    pub ramp: [f32; 5],
    pub angle1: f32,
    pub angle2: f32,
    pub angle3: f32,
    pub f11c: f32,
    pub f120: f32,
    pub f128: f32,
    pub f12c: f32,
    pub knob1: bool,
    pub knob2: bool,
    pub knob3: bool,
}

/// 0x00697f00: 3つのノブを取得し、ランプ [lo..hi] を 5 分割で埋める
/// （step=(hi-lo)*0.25、3件を累積）。angle3/f120 を lo に、f12c を 0 に。
/// 角度は プレイヤーがあれば c1 - value/denom * c2、無ければ 0 を
/// f11c/angle2 へ。f128 は 0。ノブ1があれば親回転と合成してから
/// angle1 で、ノブ2は angle2、ノブ3は angle3 で回転を設定する。
/// denom は原典の換算関数 seam、c1/c2 は大域定数 seam。
#[allow(clippy::too_many_arguments)]
pub fn knob_init(s: &mut KnobState, lo: f32, hi: f32, player_value: Option<f32>, denom: f32, c1: f64, c2: f64, log: &mut dyn FnMut(&'static str)) {
    log("lookup_knob1");
    log("lookup_knob2");
    log("lookup_knob3");
    s.ramp[0] = lo;
    s.ramp[4] = hi;
    let step = (s.ramp[4] - s.ramp[0]) * 0.25;
    for i in 1..4 {
        s.ramp[i] = s.ramp[i - 1] + step;
    }
    s.angle3 = s.ramp[0];
    s.f120 = s.ramp[0];
    s.f12c = 0.0;
    let angle = match player_value {
        // 除算から乗算・減算まで double で計算し、float へは一度だけ格納する。
        // その float 値が f11c と angle2 の両方へ入る。
        Some(v) => c1 - (v as f64 / denom as f64) * c2,
        None => 0.0,
    };
    let angle = angle as f32;
    s.f11c = angle;
    s.angle2 = angle;
    s.f128 = 0.0;
    if s.knob1 {
        log("knob1_parent_compose");
        log("knob1_rotate");
    }
    if s.knob2 {
        log("knob2_rotate");
    }
    // 正典: ノブ3の回転はノブ2とは独立した単文 if (ノブ2の有無に依らない)
    if s.knob3 {
        log("knob3_rotate");
    }
}

/// VATS 対象 seam（0x006969b0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VatsTarget {
    pub object: u32,
    pub kind: i32,
    pub alive: bool,
    pub has_tile: bool,
    pub first_part: i32,
    /// 種別1の対象にある頭部エントリの値 (あれば優先される)
    pub head_value: Option<i32>,
}

/// VATS メニューの状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VatsState {
    pub flag107: bool,
    pub flag108: bool,
    pub flag105: bool,
    pub flag0f3: bool,
    pub flag0f0: bool,
    pub mode: i32,
    pub current: u32,
    pub value0f8: i32,
    pub time10c: u32,
    pub selection_out: i32,
    pub group_flag10: bool,
}

/// 0x006969b0: 遅延フラグ 107/108 は、相手メニューにも同フラグがあり
/// 500ms を超えたら方位切替（reverse 付き）を呼んで戻る（相手が無く
/// ても自フラグは落とす）。ゲームパッドモードかつ上書き無しかつ
/// flag105 が落ちていれば戻る。
/// action 2 は前対象へ、3 は次対象へ（対象が1件以下なら不可音、他は
/// 切替音＋全肢タイル消灯＋対象走査＋部位クリア＋必要なら肢構築）。
/// 4 は未確定なら補助呼出、5 は未確定かつモード 2 かつ flag0f0 で
/// 確定処理＋ダメージ再計算。末尾は常時: 現在対象が有効なら
/// selection_out=0x19 を書き、肢更新を呼び、フラグがあればキュー登録。
#[allow(clippy::too_many_arguments)]
pub fn vats_action(
    s: &mut VatsState,
    action: i32,
    targets: &[VatsTarget],
    peer_flag107: bool,
    peer_flag108: bool,
    peer_time10c: u32,
    now: u32,
    // ゲームパッド入力モードの大域フラグ (対の第1フラグ)
    gamepad_mode: bool,
    // ゲームパッド入力が別入力で上書きされている大域フラグ (対の第2フラグ)
    gamepad_overridden: bool,
    queue_flag: bool,
    log: &mut dyn FnMut(&'static str),
) {
    if s.flag107 {
        if peer_flag107 && now.wrapping_sub(peer_time10c) > 500 {
            log("cycle_reverse");
            s.flag107 = false;
            return;
        }
        s.flag107 = false;
    }
    if s.flag108 {
        if peer_flag108 && now.wrapping_sub(peer_time10c) > 500 {
            log("cycle_forward");
            s.flag108 = false;
            return;
        }
        s.flag108 = false;
    }
    // ゲート: ゲームパッドモードで、上書きされておらず、自フラグ105が
    // 落ちているときだけ即戻る。それ以外は処理を続行する。
    if gamepad_mode && !gamepad_overridden && !s.flag105 {
        return;
    }
    match action {
        2 | 3 => {
            if targets.len() <= 1 {
                log("sound:denied");
                return;
            }
            log("sound:switch");
            log("tiles_clear");
            let cur_idx = targets.iter().position(|t| t.object == s.current);
            let (next_idx, update_value) = if action == 2 {
                // 前方走査: 次要素が current のものを探し、その要素へ。
                // 見つからなければ末尾へ移し、値も末尾エントリの値で
                // 更新する (正典の末尾腕: 種別1で頭部エントリがあれば
                // その値、無ければ末尾エントリの先頭部位)。
                let mut found: Option<usize> = None;
                for i in 0..targets.len() {
                    if targets[i].object != 0
                        && targets[i].alive
                        && i + 1 < targets.len()
                        && targets[i + 1].object == s.current
                    {
                        found = Some(i);
                        break;
                    }
                }
                match found {
                    Some(i) => (i, true),
                    None => (targets.len() - 1, true),
                }
            } else {
                // 次対象: 次の要素のオブジェクトがあり有効なときだけ進み、
                // そうでなければ先頭へ巻き戻す。現在対象が一覧に無い
                // 場合は選択を変えない (正典)。
                match cur_idx {
                    Some(i) if i + 1 < targets.len() && targets[i + 1].object != 0 && targets[i + 1].alive => (i + 1, true),
                    Some(_) => (0, true),
                    None => (usize::MAX, false),
                }
            };
            if next_idx == usize::MAX {
                // 選択は変えず末尾処理へ
            } else {
            s.current = targets[next_idx].object;
            if update_value {
                // 正典: 種別1で頭部エントリがあればその値、無ければ先頭部位
                s.value0f8 = match (targets[next_idx].kind, targets[next_idx].head_value) {
                    (1, Some(h)) => h,
                    _ => targets[next_idx].first_part,
                };
            }
            log("d900");
            if !s.group_flag10 {
                log("parts_clear");
            }
            if !targets[next_idx].has_tile {
                log("build_limbs");
            }
            }
        }
        4 => {
            if !s.flag0f3 {
                log("d60");
            }
        }
        5 => {
            if !s.flag0f3 && s.mode == 2 && s.flag0f0 {
                log("f20");
                log("damage_update");
            }
        }
        _ => {}
    }
    let current_alive = targets.iter().any(|t| t.object == s.current && t.alive);
    if s.current != 0 && current_alive {
        s.selection_out = 0x19;
    }
    log("limb_update");
    if queue_flag && s.current != 0 {
        log("queue_push");
    }
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn knob3_rotates_independently_of_knob2() {
        // 判別: 正典は独立した単文 if ×2。ノブ2が無くノブ3があれば
        // ノブ3は回転し、ノブ3が無ければ回転しない。
        let mut s = KnobState { knob2: false, knob3: true, ..Default::default() };
        let mut logs = Vec::new();
        knob_init(&mut s, 0.0, 4.0, None, 1.0, 0.0, 0.0, &mut |t| logs.push(t));
        assert!(logs.contains(&"knob3_rotate"));
        assert!(!logs.contains(&"knob2_rotate"));
        let mut s = KnobState { knob2: true, knob3: false, ..Default::default() };
        let mut logs = Vec::new();
        knob_init(&mut s, 0.0, 4.0, None, 1.0, 0.0, 0.0, &mut |t| logs.push(t));
        assert!(logs.contains(&"knob2_rotate"));
        assert!(!logs.contains(&"knob3_rotate"));
    }

    #[test]
    fn gamepad_gate_blocks_only_in_canon_combination() {
        // 判別: (モード=true, 上書き=false, flag105=false) の組でのみ即戻りし、
        // 他の組では末尾処理 (limb_update) まで進む。
        let run = |mode: bool, over: bool, f105: bool| {
            let mut s = VatsState { flag105: f105, ..Default::default() };
            let mut logs = Vec::new();
            vats_action(&mut s, 0, &[], false, false, 0, 0, mode, over, false, &mut |t| logs.push(t));
            logs.contains(&"limb_update")
        };
        assert!(!run(true, false, false));
        assert!(run(true, true, false));
        assert!(run(true, false, true));
        assert!(run(false, false, false));
    }

    #[test]
    fn knob_angle_double_division_and_float_store() {
        // 判別: 除算は double で行い、f11c へは未丸め double ではなく
        // float へ丸めた値が入る。
        let mut s = KnobState::default();
        let mut logs = Vec::new();
        knob_init(&mut s, 0.0, 4.0, Some(1.0), 3.0, 0.0, 1.0, &mut |t| logs.push(t));
        let expect = (0.0f64 - (1.0f64 / 3.0) * 1.0) as f32;
        assert_eq!(s.f11c, expect);
        assert_eq!(s.angle2, expect);
    }

    #[test]
    fn action3_without_current_keeps_selection() {
        let mut s = VatsState { current: 99, ..Default::default() };
        let targets = vec![
            VatsTarget { object: 1, kind: 0, alive: true, has_tile: true, first_part: 0, head_value: None },
            VatsTarget { object: 2, kind: 0, alive: true, has_tile: true, first_part: 0, head_value: None },
        ];
        vats_action(&mut s, 3, &targets, false, false, 0, 0, false, false, false, &mut |_| {});
        assert_eq!(s.current, 99);
    }

    #[test]
    fn action2_not_found_moves_to_last_with_value_update() {
        // 判別: 見つからない場合も末尾エントリへ移し、値は末尾エントリの
        // 値で更新する (見つかった腕と同規則)。
        let mut s = VatsState { current: 99, value0f8: 7, ..Default::default() };
        let targets = vec![
            VatsTarget { object: 1, kind: 0, alive: true, has_tile: true, first_part: 3, head_value: None },
            VatsTarget { object: 2, kind: 0, alive: true, has_tile: true, first_part: 4, head_value: None },
        ];
        vats_action(&mut s, 2, &targets, false, false, 0, 0, false, false, false, &mut |_| {});
        assert_eq!(s.current, 2);
        assert_eq!(s.value0f8, 4); // 末尾エントリの先頭部位
        // 種別1で頭部エントリがあれば、その値が優先される
        let mut s = VatsState { current: 99, value0f8: 7, ..Default::default() };
        let targets = vec![
            VatsTarget { object: 1, kind: 0, alive: true, has_tile: true, first_part: 3, head_value: None },
            VatsTarget { object: 2, kind: 1, alive: true, has_tile: true, first_part: 4, head_value: Some(42) },
        ];
        vats_action(&mut s, 2, &targets, false, false, 0, 0, false, false, false, &mut |_| {});
        assert_eq!(s.current, 2);
        assert_eq!(s.value0f8, 42);
    }
}
