//! ≤100行帯その4: 蓄積描画・タイル活性化・位相更新・対象設定等。

/// 蓄積描画の状態（0x0069e830）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccumState {
    pub count: i32,
    pub selected: i32,
    pub mode: u32,
    pub entries: Vec<u32>,
}

/// 0x0069e830: 件数が正なら蓄積器へ全要素を描かせ、選択要素の印を戻す。
pub fn accum_render(state: &AccumState, log: &mut dyn FnMut(String)) {
    if state.count <= 0 {
        return;
    }
    log(format!("set_mode({})", state.mode));
    log("bind_camera".to_string());
    log("set_camera".to_string());
    log("setup".to_string());
    let mut saved = None;
    for i in 0..state.count {
        let node = state.entries[i as usize];
        if i == state.selected {
            log(format!("mark({node},1)"));
            saved = Some(node);
        }
        log(format!("cull({node})"));
    }
    log(format!("flush({})", state.mode));
    log("clear".to_string());
    if let Some(node) = saved {
        log(format!("mark({node},0)"));
    }
}

/// 0x00699d80: タイル活性化→全体更新→状態フラグ解除→自身を有効化する。
pub fn activate_tile(
    tile_present: bool,
    tile_active: &mut bool,
    state_flags: Option<&mut u32>,
    active: &mut bool,
    log: &mut dyn FnMut(&'static str),
) {
    // タイル活性化だけがタイル存在の内側。全体更新は無条件、
    // 状態フラグ解除は状態の存在だけに掛かり、有効化は無条件。
    if tile_present {
        *tile_active = true;
    }
    log("global_refresh");
    if let Some(flags) = state_flags {
        *flags &= !1;
    }
    *active = true;
}

/// 照明器具C（0x00697dd0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightC {
    pub diffuse: [f32; 3],
    pub ambient: [f32; 3],
    pub atten: [f32; 3],
    pub dimmer: f32,
    pub specular: [f32; 3],
}

/// 照明器具Cの保持状態（0x00697dd0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixtureC {
    pub position: [f32; 3],
    pub scale_x: f32,
    pub scale_y: f32,
}

/// 0x00697dd0: 場面確認（結果は不使用）の後、光源があれば黒色化し矩形位置を置く。
pub fn light_fixture_c(
    light: Option<&mut LightC>,
    rect: [f32; 3],
    specular_r: f32,
    state: &mut FixtureC,
    log: &mut dyn FnMut(&'static str),
) {
    log("scene_check");
    if let Some(light) = light {
        light.diffuse = [0.0; 3];
        light.ambient = [0.0; 3];
        light.atten = [0.0; 3];
        light.dimmer = 1.0;
        light.specular = [specular_r, 0.0, 0.0];
        state.position = rect;
        state.scale_x = 1.0;
        state.scale_y = 1.0;
        log("update");
    }
}

/// 位相更新の状態（0x00699850）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Phase {
    pub unk64: f32,
    pub unk68: f32,
    pub unk60: bool,
    pub unk7c: f32,
    pub unk74: bool,
    pub unk84: f32,
    pub unk80: f32,
    pub unk78: f32,
    pub unk88: f32,
    pub unk70: f32,
    pub unk6c: f32,
}

/// 0x00699850: 経過が上限を超えたら終了状態へ、そうでなければ位相を巻く。
pub fn phase_update(state: &mut Phase, time: f32, now: u32, expired_const: f32, floor: &dyn Fn(f32) -> f32) {
    let mut t = time - state.unk64;
    if t > state.unk68 {
        state.unk60 = false;
        state.unk7c = expired_const;
        state.unk74 = true;
        state.unk84 = 0.05;
        state.unk80 = 0.05;
        state.unk78 = now as f32;
        state.unk88 = 0.0;
    } else {
        t *= state.unk6c;
        state.unk70 = t;
        if state.unk70 >= 1.0 || state.unk70 < 0.0 {
            state.unk70 -= floor(state.unk70);
        }
    }
}

/// カメラ初期化の状態（0x0069d390）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CamReset {
    pub node: u32,
    pub field1c_flags: Option<u32>,
    pub e8: i32,
}

/// カメラ状態（0x0069d390）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CamState {
    pub unkb8: f32,
    pub unk30: u32,
    pub unkb4: f32,
}

/// 0x0069d390: ノード登録と更新、関連フラグ解除、活性化、カメラ範囲初期化。
pub fn camera_reset(state: &mut CamReset, cam: Option<&mut CamState>, log: &mut dyn FnMut(String)) {
    log(format!("v55({},1)", state.node));
    log("node_update".to_string());
    if let Some(flags) = &mut state.field1c_flags {
        *flags &= !1;
    }
    log("activate".to_string());
    state.e8 = 0;
    if let Some(cam) = cam {
        log("range(100000,100000)".to_string());
        cam.unkb8 = 0.0;
        cam.unk30 &= !0x4000;
        cam.unkb4 = 0.0;
        cam.unk30 &= !0x4000;
    }
}

/// 対象設定の状態（0x0069e4e0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TargetState {
    pub unk240: i32,
    pub unk2b4: bool,
    pub unk2b5: bool,
    pub unk129: bool,
    pub limb_flag: bool,
    pub limb: i32,
    pub target: Option<u32>,
    pub node: Option<u32>,
    pub limb_active: Vec<bool>,
    pub limb_other: Vec<bool>,
    pub sounds_a: Vec<Option<u32>>,
    pub sounds_b: Vec<Option<u32>>,
}

/// 0x0069e4e0: 対象とノードを差し替え、部位フラグと音響を整理する。
/// 正典は flag 時に index=-1 でも配列へ書く（未定義寄り）ため、
/// 配列操作は index>=0 の範囲でのみモデル化した。
pub fn set_target(
    state: &mut TargetState,
    ref_id: Option<u32>,
    new_node: Option<u32>,
    index: i32,
    flag: bool,
    focus_globals: [f32; 2],
    log: &mut dyn FnMut(String),
) {
    match ref_id {
        None => log("reset_banner".to_string()),
        Some(_) if flag => log("occluded".to_string()),
        _ => {}
    }
    let old = state.node;
    state.unk240 = 0;
    if new_node != old && state.unk2b4 {
        state.unk2b4 = false;
        state.unk2b5 = false;
    }
    if state.unk129 && !state.unk2b4 && ref_id.is_some() && new_node == old {
        log(format!("focus({},{},1)", focus_globals[0], focus_globals[1]));
    }
    state.limb_flag = flag;
    // 部位活性化だけが flag の内側 (配列添字の有効範囲内でのみモデル化)。
    if flag && index >= 0 {
        state.limb_active[index as usize] = true;
    }
    // 以降の代入は無条件。
    state.limb = index;
    state.target = ref_id;
    state.node = new_node;
    if index >= 0 {
        let i = index as usize;
        state.limb_active[i] = false;
        state.limb_other[i] = false;
    }
    // 音響削除は index != -1 のときだけ (有効範囲内でのみモデル化)。
    if index >= 0 {
        let i = index as usize;
        if state.sounds_b[i].is_some() {
            state.sounds_b[i] = None;
            log("delete_sound_b".to_string());
        }
        if state.sounds_a[i].is_some() {
            state.sounds_a[i] = None;
            log("delete_sound_a".to_string());
        }
    }
}

/// 0x00698560: 両要素が揃えば両方の表示フラグを有効／無効にする。
pub fn set_pair_hidden(first: Option<&mut u32>, second: Option<&mut u32>, enabled: bool) {
    if let (Some(a), Some(b)) = (first, second) {
        if enabled {
            *a |= 1;
            *b |= 1;
        } else {
            *a &= !1;
            *b &= !1;
        }
    }
}

/// 0x00684b50: 項目名・説明をタイルへ入れ、スクロール量を再計算する。
pub fn item_detail(
    name: &str,
    description: &str,
    scroll_delta: f32,
    text_height: f32,
    parent_height: f32,
    log: &mut dyn FnMut(String),
) {
    log("title_visible(1)".to_string());
    log(format!("title_text({name})"));
    log(format!("desc({description})"));
    log("desc_reset(0)".to_string());
    let mut range = text_height - parent_height;
    if 0.0 > range {
        range = 0.0;
    }
    range = (range / scroll_delta).ceil();
    log(format!("items={}", range + 1.0));
    log("current=0".to_string());
    log("set_in_code(1)".to_string());
}

/// 0x0069b3a0: 参照を差し替える（旧は減算、新は加算、同値は無操作）。
pub fn ref_assign(current: &mut Option<u32>, value: Option<u32>, log: &mut dyn FnMut(String)) {
    if *current != value {
        if let Some(old) = *current {
            log(format!("dec({old})"));
        }
        *current = value;
        if let Some(new) = value {
            log(format!("inc({new})"));
        }
    }
}

/// ハイライト表示の入力（0x00681010）。
#[derive(Clone, Copy, Debug)]
pub struct HighlightIn {
    pub flag13: bool,
    pub flag3: bool,
    pub flag0: bool,
    pub item_y: f32,
    pub item_h: f32,
    pub tile40_x: f32,
    pub tile48_a: f32,
    pub tile48_b: f32,
    pub scroll_b: f32,
    pub text_offset: f32,
}

/// 0x00681010: フラグでラベルとモードを決め、ハイライト表示位置を計算する。
/// 戻り値は (モード, ラベル番号, x, y, 幅, 第5引数)。
pub fn menu_highlight(inp: &HighlightIn, log: &mut dyn FnMut(String)) -> (u32, u8, i32, i32, i32, u32) {
    let (label, mode, text): (u8, u32, u8) = if inp.flag13 {
        (0, 0x800, 0)
    } else if inp.flag3 {
        (1, 0x400, 0)
    } else {
        (2, 0x200, if inp.flag0 { 2 } else { 0 })
    };
    log("highlight".to_string());
    log("list_call".to_string());
    log("list_aab0".to_string());
    log("tile40_set".to_string());
    log(format!("label({label})"));
    log("tile48_reset".to_string());
    let y = (inp.item_y + if text & 2 != 0 { 2.0 } else { 1.0 } * inp.item_h) as i32;
    let x = (inp.tile40_x - inp.tile48_a + inp.tile48_b + inp.scroll_b + inp.text_offset) as i32;
    let width = if text & 1 != 0 { 0xa8 } else { 0x55 };
    let fifth = (text >> 1) & 1;
    log(format!("show({mode},{x},{y})"));
    (mode, label, x, y, width, fifth as u32)
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn activate_tile_without_tile_still_refreshes_and_activates() {
        // 判別: タイル無しでも全体更新・フラグ解除・有効化は起きる。
        // タイル活性化だけが起きない。
        let mut tile_active = false;
        let mut flags = 0b1u32;
        let mut active = false;
        let mut logs = Vec::new();
        activate_tile(false, &mut tile_active, Some(&mut flags), &mut active, &mut |s| logs.push(s));
        assert!(!tile_active && active && flags == 0 && logs == vec!["global_refresh"]);
    }

    #[test]
    fn set_target_tail_runs_without_flag() {
        // 判別: flag=false でも末尾の代入と音響削除は無条件に起きる。
        let mut st = TargetState {
            unk240: 0, unk2b4: false, unk2b5: false, unk129: false, limb_flag: false,
            limb: 7, target: None, node: None,
            limb_active: vec![false], limb_other: vec![true],
            sounds_a: vec![Some(1)], sounds_b: vec![Some(2)],
        };
        set_target(&mut st, Some(9), Some(3), 0, false, [0.0, 0.0], &mut |_| {});
        assert_eq!(st.limb, 0);
        assert_eq!(st.target, Some(9));
        assert_eq!(st.node, Some(3));
        assert!(!st.limb_flag);
        assert!(!st.limb_active[0] && !st.limb_other[0]);
        assert_eq!(st.sounds_a[0], None);
        assert_eq!(st.sounds_b[0], None);
    }
}
