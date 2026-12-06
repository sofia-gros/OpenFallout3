//! 波B1-8c その10: ノブ初期化・VATS アクション処理。

/// ノブメニューの状態（0x00697f00）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KnobState {
    pub ramp: [f32; 5],
    pub angle1: f32,
    pub angle2: f32,
    pub angle3: f32,
    pub f11c: f64,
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
pub fn knob_init(s: &mut KnobState, lo: f32, hi: f32, player_value: Option<f64>, denom: f32, c1: f64, c2: f64, log: &mut dyn FnMut(&'static str)) {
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
        Some(v) => c1 - v / denom as f64 * c2,
        None => 0.0,
    };
    s.f11c = angle;
    s.angle2 = angle as f32;
    s.f128 = 0.0;
    if s.knob1 {
        log("knob1_parent_compose");
        log("knob1_rotate");
    }
    if s.knob2 {
        log("knob2_rotate");
    }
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
/// ても自フラグは落とす）。ゲームパッド条件を満たさなければ戻る。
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
    gamepad_ok: bool,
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
    if !gamepad_ok {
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
            let next_idx = if action == 2 {
                // 前方走査: 次要素が current のものを探し、その要素へ。
                // 見つからなければ末尾へ。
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
                found.unwrap_or(targets.len() - 1)
            } else {
                // 次対象: current の次の要素。current が末尾なら先頭へ。
                match cur_idx {
                    Some(i) if i + 1 < targets.len() => i + 1,
                    _ => 0,
                }
            };
            s.current = targets[next_idx].object;
            s.value0f8 = targets[next_idx].first_part;
            log("d900");
            if !s.group_flag10 {
                log("parts_clear");
            }
            if !targets[next_idx].has_tile {
                log("build_limbs");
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
