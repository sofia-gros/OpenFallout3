//! ≤100行帯その7: フェード開始・時限割合・統計クリック・参照解放・一覧除去等。

/// フェード開始の状態（0x006975a0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FadeStart {
    pub enabled: bool,
    pub start: f32,
    pub pending: bool,
    pub value: f32,
}

/// 0x006975a0: 有効なら開始時刻を記録し保留にして、向きで値を 0/1 にする。
pub fn fade_start(state: &mut FadeStart, reverse: bool, now: u32) {
    if state.enabled {
        state.start = now as f32;
        state.pending = true;
        state.value = if reverse { 0.0 } else { 1.0 };
    }
}

/// 時限割合の状態（0x0069b330）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timed {
    pub start: f32,
    pub duration: f32,
    pub fraction: f32,
    pub active: bool,
    pub next: f32,
}

/// 0x0069b330: 経過割合を求め、閾値+1 を厳密に超えたら不活化して次回を決める。
pub fn timed_fraction(state: &mut Timed, now: f32, threshold: f32, rand_mod: i32) {
    let mut value = now - state.start;
    value /= state.duration;
    state.fraction = value;
    // 閾値との比較は倍精度 (閾値 + 1.0 の境界を正確に保つ)
    if (value as f64) > (threshold as f64) + 1.0 {
        state.active = false;
        state.next = rand_mod as f32 + now;
    }
}

/// 統計クリックの選択肢情報（0x00687e30）。
#[derive(Clone, Debug, PartialEq)]
pub struct OptInfo {
    pub tile: u32,
    pub form: u32,
    pub name: String,
    pub extra: Option<u32>,
    pub effects: Vec<u32>,
}

/// 統計クリックの入力（0x00687e30）。
#[derive(Clone, Debug)]
pub struct ClickIn {
    pub id: i32,
    pub tile: Option<u32>,
    pub tile_from_array: Option<u32>,
    pub g1: bool,
    pub g2: bool,
    pub tile_faf_set: bool,
    pub tab: Option<i32>,
    pub mode: i32,
    pub update_option: bool,
    pub options: [Option<OptInfo>; 3],
    pub effects: Vec<u32>,
    pub select_check: i32,
}

/// 統計クリックの状態（0x00687e30）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClickState {
    pub stat_update_pending: bool,
}

/// 0x00687e30: タブ／モード／更新／選択肢情報の優先順でクリックを処理する。
pub fn stat_tile_click(state: &mut ClickState, inp: &ClickIn, log: &mut dyn FnMut(String)) {
    let mut tile = inp.tile;
    if tile.is_none() && (inp.id as u32) <= 45 {
        tile = inp.tile_from_array;
    }
    if inp.g1 && !inp.g2 && tile.is_some() && !inp.tile_faf_set {
        return;
    }
    if let Some(tab) = inp.tab {
        log(format!("open_tab({tab})"));
        return;
    }
    if inp.mode != -1 {
        log(format!("open_mode({})", inp.mode));
        return;
    }
    if inp.id == 9 || (inp.update_option && inp.id == 5) {
        log("refresh_b10".to_string());
        return;
    }
    for (i, option) in inp.options.iter().enumerate() {
        if let Some(option) = option {
            if tile == Some(option.tile) {
                log(format!("show_info({},{})", option.form, option.name));
                for effect in &option.effects {
                    log(format!("effect({effect})"));
                }
                log(format!("refresh_slot({i})"));
                state.stat_update_pending = false;
                log("post_update".to_string());
                break;
            }
        }
    }
    if inp.update_option && (!inp.g1 || inp.g2) && inp.select_check != 6 {
        log("select(10,0)".to_string());
    }
}

/// 大規模破棄の状態（0x0069f730）。
#[derive(Clone, Debug, PartialEq)]
pub struct BigDtor {
    pub unk04: i32,
    pub m08: Option<u32>,
    pub m1bc: [i32; 16],
    pub m1fc: [i32; 16],
    pub m16c: [Option<u32>; 16],
    pub m12c: [Option<u32>; 16],
    pub m2c4: Option<u32>,
}

fn clear_ptr(slot: &mut Option<u32>, log: &mut dyn FnMut(String)) {
    if let Some(id) = slot.take() {
        log(format!("release({id})"));
    }
}

/// 0x0069f730: 印を消し、参照と配列要素を順に解放して基礎破棄へ渡す。
pub fn big_dtor(state: &mut BigDtor, log: &mut dyn FnMut(String)) {
    state.unk04 = 0;
    clear_ptr(&mut state.m08, log);
    for i in 0..16 {
        state.m1bc[i] = 0;
        state.m1fc[i] = 0;
        if let Some(id) = state.m16c[i].take() {
            log(format!("delete({id})"));
        }
        if let Some(id) = state.m12c[i].take() {
            log(format!("delete({id})"));
        }
    }
    clear_ptr(&mut state.m2c4, log);
    log("sub_dtor".to_string());
}

/// 0x00684740: 保持体があればタイル値（符号なし化）をキーとして受信側へ渡す。
pub fn receiver_dispatch(holder_present: bool, key: f32, arg: i32, log: &mut dyn FnMut(String)) {
    if holder_present {
        log(format!("call({},{})", key as u32, arg));
    }
}

/// 参照解放の状態（0x006977f0）。
#[derive(Clone, Debug, PartialEq)]
pub struct RelState {
    pub unk_d8: Option<u32>,
    pub unk_dc: Option<u32>,
    pub unk_e4: Option<u32>,
    pub refs_a: [Option<u32>; 3],
    pub refs_b: [Option<u32>; 3],
    pub refs_c: [Option<u32>; 3],
    pub values_a: [f32; 3],
    pub values_b: [f32; 3],
    pub values_c: [f32; 3],
    pub unk_e0: Option<u32>,
}

fn release(slot: &mut Option<u32>, log: &mut dyn FnMut(String)) {
    if let Some(id) = slot.take() {
        log(format!("release({id})"));
    }
}

/// 0x006977f0: 参照群を正典順に解放し値を零化して所有者リセットへ渡す。
pub fn release_refs(state: &mut RelState, log: &mut dyn FnMut(String)) {
    release(&mut state.unk_d8, log);
    release(&mut state.unk_dc, log);
    release(&mut state.unk_e4, log);
    for i in 0..3 {
        release(&mut state.refs_a[i], log);
        release(&mut state.refs_b[i], log);
        release(&mut state.refs_c[i], log);
        state.values_a[i] = 0.0;
        state.values_b[i] = 0.0;
        state.values_c[i] = 0.0;
    }
    release(&mut state.unk_e0, log);
    log("reset_owner".to_string());
}

/// 一覧要素（0x00693950）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemEntry {
    pub object: Option<u32>,
    pub flags08: bool,
    pub info: Option<u32>,
}

/// 一覧ノード（0x00693950）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemListNode {
    pub entry: Option<RemEntry>,
    pub next: Option<usize>,
}

/// 一覧除去の状態（0x00693950）。nodes[0] が先頭ノード。
#[derive(Clone, Debug, PartialEq)]
pub struct RemListState {
    pub selected: Option<u32>,
    pub nodes: Vec<RemListNode>,
    pub has_info: bool,
    pub auto_refresh: bool,
    pub tile_value: Option<f32>,
}

/// 0x00693950: ノードを一覧から除去し、選択・タイル・情報・解放を正典順に行う。
pub fn remove_list_node(
    state: &mut RemListState,
    node: Option<usize>,
    prev: Option<usize>,
    tile_sub: f32,
    log: &mut dyn FnMut(String),
) -> bool {
    let Some(idx) = node else { return false };
    let entry = state.nodes[idx].entry;
    let object = entry.and_then(|e| e.object);
    // 正典: オブジェクトの有無を検査せず選択値と直接比較する (両方なしでも一致する)
    if object == state.selected {
        let next_object = if let Some(nx) = state.nodes[idx].next {
            state.nodes[nx].entry.and_then(|e| e.object)
        } else if let Some(p) = prev {
            if p != idx {
                state.nodes[p].entry.and_then(|e| e.object)
            } else {
                None
            }
        } else {
            None
        };
        state.selected = next_object;
        if next_object.is_some() {
            log("focus".to_string());
        }
    }
    if state.tile_value.is_some() && entry.map(|e| e.flags08).unwrap_or(false) {
        state.tile_value = state.tile_value.map(|v| v - tile_sub);
        log("tile_set".to_string());
    }
    if object.is_some() {
        log("destroy".to_string());
    }
    if state.has_info {
        if let Some(info) = entry.and_then(|e| e.info) {
            log(format!("info_cleanup({info})"));
            log(format!("free_info({info})"));
        }
    }
    log("free_entry".to_string());
    if idx == 0 {
        let second = state.nodes[0].next;
        match second {
            Some(sec) => {
                state.nodes[0].next = state.nodes[sec].next;
                state.nodes[0].entry = state.nodes[sec].entry;
                state.nodes[sec].next = None;
                log("free_node".to_string());
            }
            None => {
                state.nodes[0].entry = None;
            }
        }
    } else if let Some(p) = prev {
        let nxt = state.nodes[idx].next;
        state.nodes[p].next = nxt;
        state.nodes[idx].next = None;
        log("free_node".to_string());
    }
    if state.auto_refresh {
        log("refresh".to_string());
    }
    true
}

/// 脈動光源（0x00699e00）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PulseLight {
    pub unk_a8: i32,
    pub ambient: [f32; 3],
}

/// 脈動光源の状態（0x00699e00）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PulseState {
    pub light: Option<PulseLight>,
    pub pulse_affects: bool,
    pub burst_active: bool,
    pub burst_intensity: f32,
    pub pulse_brighten: f32,
    pub vert_hold: bool,
    pub screen_color: [f32; 3],
    pub flicker: f32,
    pub base_intensity: f32,
}

/// 0x00699e00: 脈動条件で画面色を合成し光源の環境色へ設定する。
/// g1/g2/g3 は未同定の大域係数（seam）。
pub fn pulse_light(
    state: &mut PulseState,
    time: f32,
    global_color: [f32; 3],
    g1: f32,
    g2: f32,
    g3: f32,
    log: &mut dyn FnMut(&'static str),
) {
    if state.light.is_none() {
        return;
    }
    let mut color = global_color;
    if state.pulse_affects {
        let fa = if state.burst_active { state.burst_intensity * g1 } else { 0.0 };
        let fb = state.pulse_brighten * g2;
        let fscale = if state.vert_hold { (time * g3).sin() + 0.5 } else { 1.0 };
        let fd = (fa + fb) * fscale;
        for i in 0..3 {
            color[i] = state.screen_color[i] * fd * state.flicker;
        }
    }
    let mut pos = [0.0f32; 3];
    for i in 0..3 {
        pos[i] = color[i] + state.screen_color[i] * state.base_intensity;
    }
    let light = state.light.as_mut().unwrap();
    light.unk_a8 += 1;
    light.ambient = pos;
    log("update");
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn remove_list_node_both_absent_matches() {
        let mut st = RemListState {
            selected: None,
            nodes: vec![
                RemListNode { entry: Some(RemEntry { object: None, flags08: false, info: None }), next: Some(1) },
                RemListNode { entry: Some(RemEntry { object: Some(42), flags08: false, info: None }), next: None },
            ],
            has_info: false, auto_refresh: false, tile_value: None,
        };
        let mut logs = Vec::new();
        assert!(remove_list_node(&mut st, Some(0), None, 0.0, &mut |s| logs.push(s)));
        // 両方なしでも選択分岐に入り、次のオブジェクトへ付け替える
        assert_eq!(st.selected, Some(42));
    }
}
