//! B054: スイッチノード (台帳 G069)。一致基準は計算トレース。
//! 基底ノード処理や子オブジェクトの仮想呼び出しは名前付きシームとして明示する。

/// 子オブジェクトの最小表現: ワールド境界 (4 成分) とフラグ、選択時処理の識別子。
#[derive(Clone, Copy, Default)]
pub struct SwitchChild {
    pub bound: [f32; 4],
    pub flags: u32,
    pub selective_update: bool,
}

/// スイッチノード本体。
#[derive(Clone, Default)]
pub struct SwitchNodeState {
    /// 子の並び (None は空き)。
    pub children: Vec<Option<SwitchChild>>,
    /// 子の総数カウンタ (削除で減る)。
    pub child_count: usize,
    /// 有効な子の並び長。
    pub length: usize,
    /// スイッチフラグ (bit0 = 有効子のみ更新, bit1 = 内部状態)。
    pub switch_flags: u16,
    /// アクティブな子の添字 (-1 = なし)。
    pub active_index: i32,
    /// スイッチ値 (更新時刻)。
    pub switch_value: f32,
    /// リビジョン。
    pub revision: u32,
    /// 自身のワールド境界。
    pub world_bound: [f32; 4],
    /// 更新子フラグ (コンストラクタで 1 になる)。
    pub update_only_flag: u32,
    /// 添字ごとのリビジョン記録。
    pub revision_marks: Vec<(i32, u32)>,
}

/// 追加データの削除 (G069-42)。範囲内なら削除シームを呼び true を返す。
pub fn delete_extra_data_at(index: u16, extra_count: u16, mut erase: impl FnMut(u16)) -> bool {
    if index < extra_count {
        erase(index);
        true
    } else {
        false
    }
}

/// メンバ複写 (G069-299): 基底複写シームの後にフラグとアクティブ添字を写す。
pub fn copy_switch_member_data(dst: &mut SwitchNodeState, src: &SwitchNodeState,
    base_copy: impl FnOnce(&mut SwitchNodeState)) {
    base_copy(dst);
    dst.switch_flags = src.switch_flags;
    dst.active_index = src.active_index;
}

/// 子を取り外す (G069-300)。一致した子を空にし、末尾なら長さを詰め、
/// アクティブ添字が範囲外または空を指す場合は -1 にする。
pub fn detach_child(node: &mut SwitchNodeState, child_id: usize, ids: &[usize]) -> Option<usize> {
    let mut removed = None;
    for (i, id) in ids.iter().enumerate() {
        if *id == child_id {
            if i < node.length {
                if node.children.get(i).and_then(|c| *c).is_some() {
                    node.child_count = node.child_count.saturating_sub(1);
                }
                if let Some(slot) = node.children.get_mut(i) { *slot = None; }
                if i == node.length - 1 { node.length -= 1; }
            }
            removed = Some(i);
            break;
        }
    }
    node.update_only_flag = 1;
    let active = node.active_index;
    if active > -1 && (active as usize >= ids.len() || node.children.get(active as usize).and_then(|c| *c).is_none()) {
        node.active_index = -1;
    }
    removed
}

/// アクティブ子の更新 (G069-301)。記録済みリビジョンと異なれば子へ状態ブロックを渡すシームを呼ぶ。
pub fn update_switch_child(node: &mut SwitchNodeState, recorded: &mut Vec<u32>,
    mut apply_block: impl FnMut(usize, u32, bool), mut update_child: impl FnMut(usize)) {
    let idx = node.active_index;
    if idx >= 0 {
        let i = idx as usize;
        if node.children.get(i).and_then(|c| *c).is_some() {
            if recorded.get(i).copied().unwrap_or(0) != node.revision {
                if recorded.len() <= i { recorded.resize(i + 1, 0); }
                recorded[i] = node.revision;
                let flag = ((node.switch_flags >> 1) & 1) != 0;
                apply_block(i, node.switch_value.to_bits(), flag);
            }
            update_child(i);
        }
    }
}

/// アクティブ子から境界を引き継ぐ (G069-302)。bit0 が無ければ全体再計算シーム。
pub fn update_from_active_child(node: &mut SwitchNodeState,
    mut update_world_bound_from_children: impl FnMut(&mut SwitchNodeState)) {
    if node.switch_flags & 1 != 0 {
        let child = if node.active_index >= 0 {
            node.children.get(node.active_index as usize).and_then(|c| *c)
        } else { None };
        if let Some(child) = child {
            node.world_bound = child.bound;
            return;
        }
        node.world_bound[3] = 0.0;
        return;
    }
    update_world_bound_from_children(node);
}

/// 等価判定 (G069-303): 基底が一致し、アクティブ添字と bit0 が同じであること。
pub fn switch_is_equal(base_equal: bool, a: &SwitchNodeState, b: &SwitchNodeState) -> bool {
    if !base_equal || a.active_index != b.active_index || (a.switch_flags ^ b.switch_flags) & 1 != 0 {
        return false;
    }
    true
}

/// スイッチ状態の更新 (G069-304)。有効化で state bit1 を立て、時刻を記録し、
/// bit0 有効時はリビジョンを進めてアクティブ子へ通知する。
pub fn update_switch_state(node: &mut SwitchNodeState, should_activate: bool, time: f32, flags: u32,
    mut notify_updated: impl FnMut(&mut SwitchNodeState),
    mut notify_selected: impl FnMut(usize, u32),
    mut base_update: impl FnMut(&mut SwitchNodeState, u32)) {
    let mut state = node.switch_flags;
    if should_activate { state |= 2; } else { state &= !2; }
    node.switch_flags = state;
    node.switch_value = time;
    if node.switch_flags & 1 != 0 {
        node.revision += 1;
        if should_activate {
            // 有効化時の内部処理シーム相当: 呼び出し側フックへ委ねる余地として記録する。
            let _ = flags;
        }
        notify_updated(node);
        if node.active_index >= 0 {
            let i = node.active_index as usize;
            if let Some(child) = node.children.get(i).and_then(|c| *c) {
                notify_selected(i, flags);
                node.revision_marks.push((node.active_index, node.revision));
                node.world_bound = child.bound;
            }
        }
    } else {
        base_update(node, flags);
    }
}

/// 下方向更新 (G069-305)。bit0 有効時は保存フラグを差し替えて基底処理し、
/// アクティブ子のフラグ bit1/bit4 で子の更新種別を選ぶ。
#[allow(clippy::too_many_arguments)]
pub fn switch_update_downward(node: &mut SwitchNodeState, time: f32, update_flag_byte: &mut u8,
    mut base_process: impl FnMut(&mut SwitchNodeState),
    mut post_process: impl FnMut(&mut SwitchNodeState),
    mut child_update_a: impl FnMut(usize),
    mut child_update_b: impl FnMut(usize),
    mut base_downward: impl FnMut(&mut SwitchNodeState)) {
    node.switch_value = time;
    if node.switch_flags & 1 != 0 {
        let flags = node.children.len() as u32;
        let _ = flags;
        node.revision += 1;
        let saved = *update_flag_byte;
        *update_flag_byte = ((node.world_bound[0].to_bits() >> 3) & 1) as u8;
        base_process(node);
        *update_flag_byte = saved;
        post_process(node);
        if node.active_index < 0 { return; }
        let i = node.active_index as usize;
        let Some(child) = node.children.get(i).and_then(|c| *c) else { return };
        let child_flags = child.flags;
        if (child_flags >> 1) & 1 != 0 {
            if (child_flags >> 4) & 1 != 0 { child_update_a(i); } else { child_update_b(i); }
        }
        node.revision_marks.push((node.active_index, node.revision));
        node.world_bound = child.bound;
    } else {
        base_downward(node);
    }
}

/// 下方向更新の別形 (G069-306)。有効化フラグを一時的に差し替えて基底処理し、
/// 選択的更新の子だけを更新して境界を引き継ぐ。
pub fn switch_update_downward_alt(node: &mut SwitchNodeState, time: f32, flags: u32,
    update_enabled: bool, should_activate: &mut bool,
    mut base_process: impl FnMut(&mut SwitchNodeState),
    mut update_world_data: impl FnMut(&mut SwitchNodeState),
    mut child_downward: impl FnMut(usize, u32),
    mut base_downward: impl FnMut(&mut SwitchNodeState, u32)) {
    node.switch_value = time;
    if node.switch_flags & 1 != 0 {
        node.revision += 1;
        let saved = *should_activate;
        *should_activate = update_enabled;
        base_process(node);
        *should_activate = saved;
        update_world_data(node);
        if node.active_index >= 0 {
            let i = node.active_index as usize;
            if let Some(child) = node.children.get(i).and_then(|c| *c) {
                if child.selective_update { child_downward(i, flags); }
                node.revision_marks.push((node.active_index, node.revision));
                node.world_bound = child.bound;
            }
        }
    } else {
        base_downward(node, flags);
    }
}

/// 時間コントローラ更新 (G069-307)。bit0 有効時はアクティブ子のみ、無効時は全子シーム。
pub fn switch_update_time_controllers(node: &SwitchNodeState,
    mut update_own: impl FnMut(), mut update_child: impl FnMut(usize),
    mut update_all_children: impl FnMut()) {
    if node.switch_flags & 1 != 0 {
        if node.active_index >= 0 {
            update_own();
            let i = node.active_index as usize;
            if node.children.get(i).and_then(|c| *c).is_some() { update_child(i); }
        }
    } else {
        update_all_children();
    }
}

/// 既定構築 (G069-308): フラグ 0、添字 -1、値 0、配列長 1、フラグに 3 を立てる。
pub fn new_switch_node() -> SwitchNodeState {
    let mut node = SwitchNodeState { active_index: -1, switch_value: 0.0, length: 1, ..Default::default() };
    node.switch_flags |= 3;
    node
}

/// ノード構築の追加処理 (G069-310): 基底構築シームの後、更新フラグを 1 にして空要素を 1 つ追加する。
pub fn construct_switch_node(base: impl FnOnce(&mut SwitchNodeState)) -> SwitchNodeState {
    let mut node = new_switch_node();
    base(&mut node);
    node.update_only_flag = 1;
    node.children.push(None);
    node
}

/// 添字位置へ子を設定する (G069-311)。リビジョン配列を必要なら伸ばして空を入れ、
/// 本体の子設定はシームへ委ねる。
pub fn set_child_at_index(node: &mut SwitchNodeState, index: usize, child: Option<SwitchChild>,
    revision_slots: &mut Vec<Option<u32>>, growth: usize,
    mut set_child_base: impl FnMut(&mut SwitchNodeState, usize, Option<SwitchChild>)) {
    node.revision = 1;
    if index >= revision_slots.len() {
        revision_slots.resize(growth + index, None);
    }
    if index < revision_slots.len() { revision_slots[index] = None; }
    set_child_base(node, index, child);
}

/// スイッチノードの複製 (G069-312): 新規構築して基底複写し、フラグと添字を写す。
pub fn clone_switch_node(src: &SwitchNodeState) -> SwitchNodeState {
    let mut obj = new_switch_node();
    copy_switch_member_data(&mut obj, src, |_| {});
    obj.children = src.children.clone();
    obj
}

/// バイナリ読み込み (G069-314)。旧版 (<0x0A000102) は旧フラグを 6 ビットずらして 0x1ff で切る。
pub fn load_switch_binary(node: &mut SwitchNodeState, file_version: u32, legacy_flags: u32,
    read_flags: u16, read_index: i32) {
    if file_version < 0x0a00_0102 {
        node.switch_flags = ((legacy_flags >> 6) & 0x1ff) as u16;
    } else {
        node.switch_flags = read_flags;
    }
    node.active_index = read_index;
    node.switch_flags |= 2;
}

/// バイナリ保存 (G069-315): 基底保存の後にフラグと添字を書く。戻り値は書いた順序の記録。
pub fn save_switch_binary(node: &SwitchNodeState, mut write: impl FnMut(u32)) -> (u16, i32) {
    write(node.switch_flags as u32);
    write(node.active_index as u32);
    (node.switch_flags, node.active_index)
}

/// デバッグ文字列の追加 (G069-316): 基底の後にクラス名、添字、有効子のみ更新フラグを追加する。
pub fn switch_debug_strings(node: &SwitchNodeState, base: Vec<String>) -> Vec<String> {
    let mut out = base;
    out.push("NiSwitchNode".to_string());
    out.push(format!("m_iIndex = {}", node.active_index));
    out.push(format!("m_bUpdateOnlyActive = {}", node.switch_flags & 1 != 0));
    out
}
