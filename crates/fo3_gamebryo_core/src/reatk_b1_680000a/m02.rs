//! ≤100行帯その2: グループ登録・開始画面構築・FXリスト操作等。

/// グループ（0x00685c60）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupMsg {
    pub key: u32,
    pub form: u32,
    /// グループの名前 (比較子順の挿入に使う)
    pub name: String,
    /// (値, 名前) の組。名前比較子順に挿入される
    pub named_defs: Vec<(u32, String)>,
    pub status_msgs: Vec<u32>,
}

/// 名前比較 (バイト列の辞書順)。

/// 0x00685c60: 書式キーでグループを引いて（無ければ生成）定義／状態を振り分ける。
pub fn group_message(
    groups: &mut Vec<GroupMsg>,
    key: u32,
    form: u32,
    group_name: &str,
    value: u32,
    def_name: &str,
    named: bool,
) {
    let idx = match groups.iter().position(|g| g.key == key) {
        Some(i) => i,
        None => {
            // 比較子順の位置へ挿入する (末尾への追加ではない)
            let pos = groups
                .iter()
                .position(|g| g.name.as_str() > group_name)
                .unwrap_or(groups.len());
            groups.insert(
                pos,
                GroupMsg {
                    key,
                    form,
                    name: group_name.to_string(),
                    named_defs: Vec::new(),
                    status_msgs: Vec::new(),
                },
            );
            pos
        }
    };
    if named {
        if groups[idx].named_defs.iter().any(|(v, _)| *v == value) {
            return;
        }
        // 名前比較 (大文字小文字を折り畳む) の順序位置へ挿入する
        let folded = def_name.to_ascii_lowercase();
        let pos = groups[idx]
            .named_defs
            .iter()
            .position(|(_, n)| n.to_ascii_lowercase() > folded)
            .unwrap_or(groups[idx].named_defs.len());
        groups[idx].named_defs.insert(pos, (value, def_name.to_string()));
    } else {
        groups[idx].status_msgs.push(value);
    }
}

/// 開始画面の初期状態（0x00680410）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StartState {
    pub enabled_name: i32,
    pub timer: f32,
    pub unk1a0: i32,
    pub index: i32,
    pub unk19c: i32,
    pub unk1ac: i32,
    pub unk1c0: i32,
    pub unk1bc: i32,
    pub unk1b8: i32,
    pub unk1c4: u32,
    pub unk1c8: i32,
    pub unk1b0: i32,
    pub ui_registered: bool,
}

/// 0x00680410: タイル群を零化し既定値を入れ、UI状態へ登録する。
pub fn start_ctor(enabled_name: i32) -> StartState {
    StartState {
        enabled_name,
        timer: 0.0,
        unk1a0: 0,
        index: -1,
        unk19c: 0,
        unk1ac: 0,
        unk1c0: 0,
        unk1bc: 0,
        unk1b8: 0,
        unk1c4: 0xff,
        unk1c8: 0,
        unk1b0: 0,
        ui_registered: true,
    }
}

/// FXリストの状態（0x00680ee0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FxStep {
    pub has_service: bool,
    pub vt_ok: bool,
    pub selected: i32,
    pub count: u32,
    pub cur: f32,
    pub tile_value: f32,
    pub flags: u32,
    pub range: Option<(i32, i32)>,
}

/// 0x00680ee0: FXリストの選択状態に応じて表示範囲や現在値を進める。
pub fn fx_list_step(state: &mut FxStep, log: &mut dyn FnMut(&'static str)) {
    if !state.has_service {
        return;
    }
    if !state.vt_ok {
        return;
    }
    log("sub_refresh");
    log("reselect");
    log("refresh");
    if state.selected == 0 {
        log("menu_default");
        state.flags &= 0xfffb_ffff;
        log("refresh");
        return;
    }
    if (state.selected as u32) >= state.count && state.tile_value == state.cur {
        let start = (state.count as f32 + state.cur - 1.0) as i32;
        state.range = Some((start, start + 1));
        return;
    }
    // tile_value != cur の場合は範囲設定をせず末尾の減算へ落ちる
    if state.cur != 0.0 {
        state.cur -= 1.0;
    }
}

/// 0x00680620: サービスがあれば選択を消しタイルを零にしコードを送る。
pub fn menu_clear_selection(present: bool, log: &mut dyn FnMut(&'static str)) {
    if present {
        log("list_clear");
        log("tile_set(0x1004,0)");
        log("code(0x40)");
    }
}

/// 0x0068daa0: 点から変換したベクトルを保持値へ代入する（変換は seam）。
pub fn assign_point(dst: &mut [f32; 3], point: &[f32; 3], convert: &dyn Fn(&[f32; 3]) -> [f32; 3]) {
    *dst = convert(point);
}

/// 投影対象データ（0x0068eff0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjData {
    pub disabled: bool,
    pub pos: [f32; 3],
}

/// 投影対象ノード（0x0068eff0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjNode {
    pub has_next: bool,
    pub data: Option<ProjData>,
}

/// 0x0068eff0: 有効な対象の投影座標が (0,1) の開区間内にあるか調べる。
/// 比較は正典どおり全否定形（NaN は通過する）。
pub fn any_projected_visible(
    nodes: &[ProjNode],
    project: &mut dyn FnMut([f32; 3]) -> (f32, f32),
) -> bool {
    for node in nodes {
        if !node.has_next && node.data.is_none() {
            break;
        }
        if let Some(data) = &node.data {
            if !data.disabled {
                let (x, y) = project(data.pos);
                if !(x <= 0.0) && !(y <= 0.0) && !(x >= 1.0) && !(y >= 1.0) {
                    return true;
                }
            }
        }
    }
    false
}

/// 点光源の設定先（0x0069d5b0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightState {
    pub position: [f32; 3],
    pub scale_x: f32,
    pub scale_y: f32,
}

/// 0x0069d5b0: 場面が有効で光源があれば減衰ゼロ・鏡面色・位置・拡縮を設定する。
/// globals = [鏡面R, 位置R, 位置G, 位置B, 拡縮X]。
pub fn point_light_setup(
    scene_enabled: bool,
    light_present: bool,
    globals: [f32; 5],
    state: &mut LightState,
    log: &mut dyn FnMut(String),
) {
    if !scene_enabled {
        return;
    }
    if !light_present {
        return;
    }
    log("ambient(0,0,0)".to_string());
    log("const(0)".to_string());
    log("linear(0)".to_string());
    log("quad(0)".to_string());
    log("dimmer(1)".to_string());
    log(format!("specular({},0,0)", globals[0]));
    state.position = [globals[1], globals[2], globals[3]];
    state.scale_x = globals[4];
    state.scale_y = 1.0;
    log("update".to_string());
}

/// 除去対象ノード（0x00694dc0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemItem {
    pub tile_value: f32,
}

/// 除去対象ノード（0x00694dc0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemNode {
    pub item: Option<RemItem>,
    pub next: Option<usize>,
}

/// 0x00694dc0: 番号またはタイル値で除去対象ノードと前任を特定する。
/// 戻り値 None は先頭番兵が空（false）。Some((対象, 前任)) を返す。
pub fn locate_removal(nodes: &[RemNode], value: u32, by_index: bool) -> Option<(Option<usize>, usize)> {
    if nodes.is_empty() {
        return None;
    }
    let head = &nodes[0];
    if head.next.is_none() && head.item.is_none() {
        return None;
    }
    let mut prev = 0usize;
    let mut cur = Some(0usize);
    if by_index {
        let mut i = 0u32;
        while let Some(c) = cur {
            if i == value {
                break;
            }
            i += 1;
            prev = c;
            cur = nodes[c].next;
        }
        return Some((cur, prev));
    }
    while let Some(c) = cur {
        match &nodes[c].item {
            Some(item) => {
                if item.tile_value == value as f32 {
                    break;
                }
            }
            None => break,
        }
        prev = c;
        cur = nodes[c].next;
    }
    Some((cur, prev))
}

/// 0x00698830: 矩形取得に成功したら二つの保持矩形へ移し表示を更新する。
pub fn rect_refresh(
    get_rect: &mut dyn FnMut() -> Option<[f32; 4]>,
    state: &mut ([f32; 4], [f32; 4]),
    log: &mut dyn FnMut(&'static str),
) {
    if let Some(rect) = get_rect() {
        state.0 = rect;
        state.1 = rect;
        log("apply");
    }
}

/// 0x00685b60: グループ鎖を先頭から破棄する（要素破棄→解放→次ノード繰り上げ）。
/// 戻り値は破棄したグループ数。ノード列は先頭からの順序で与える。
pub fn destroy_groups(nodes: &mut Vec<Option<u32>>, log: &mut dyn FnMut(String)) -> usize {
    let mut count = 0usize;
    for node in nodes.drain(..) {
        if let Some(id) = node {
            log(format!("destroy_group({id})"));
            log(format!("free_group({id})"));
            count += 1;
        }
        log("free_node".to_string());
    }
    count
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn fx_list_step_fallthrough_decrements() {
        let mut st = FxStep {
            has_service: true, vt_ok: true, selected: 5, count: 3,
            tile_value: 9.0, cur: 2.0, flags: 0, range: None,
        };
        fx_list_step(&mut st, &mut |_| {});
        assert_eq!(st.cur, 1.0);
        assert_eq!(st.range, None);
    }

    #[test]
    fn group_message_sorted_insertion() {
        let mut groups = Vec::new();
        group_message(&mut groups, 2, 0, "beta", 20, "Zeta", true);
        group_message(&mut groups, 1, 0, "alpha", 10, "apple", true);
        group_message(&mut groups, 1, 0, "alpha", 11, "Banana", true);
        assert_eq!(groups[0].name, "alpha");
        assert_eq!(groups[1].name, "beta");
        assert_eq!(groups[0].named_defs, vec![(10, "apple".to_string()), (11, "Banana".to_string())]);
    }
}
