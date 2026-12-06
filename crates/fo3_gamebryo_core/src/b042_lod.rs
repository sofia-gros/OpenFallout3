//! # 詳細度（LOD）切り替えノード
//!
//! ワールドデータ更新時の対象選択、対象番号の解決と切り替え子の更新、
//! 名前が変わった子のワールドデータだけを更新する走査、参照の読み込み、
//! 複製、等価判定、範囲データの読み込みと表示文字列を実装する。

use crate::b042_obb_leaf::Point3;

/// 参照カウント付きオブジェクトへの参照を差し替える。
/// 旧参照と異なれば旧を減らし、新を増やす。
pub fn replace_ref_counted(
    slot: &mut Option<u64>,
    new: Option<u64>,
    dec: &mut dyn FnMut(u64),
    inc: &mut dyn FnMut(u64),
) {
    let previous = *slot;
    if previous != new {
        if let Some(old) = previous {
            dec(old);
        }
        *slot = new;
        if let Some(value) = new {
            inc(value);
        }
    }
}

/// LOD ノードの状態。
#[derive(Clone, Debug, Default)]
pub struct LodNodeState {
    /// 選択ヘルパへの参照
    pub helper: Option<u64>,
    /// 切り替え対象番号
    pub index: i32,
    /// 対象配列
    pub targets: Vec<Option<u64>>,
    /// 修正子が有効かどうか
    pub modifier_active: bool,
    /// 対象オブジェクトへの参照
    pub target: Option<u64>,
    /// LOD データへの参照
    pub lod_data: Option<u64>,
    /// 子の数
    pub child_count: u16,
}

impl LodNodeState {
    /// ワールドデータ更新: 基底更新の後、ヘルパがあれば選択を呼ぶ。
    pub fn update_world_data(
        &mut self,
        base_update: &mut dyn FnMut(),
        select: &mut dyn FnMut(u64, u64),
        self_id: u64,
    ) {
        base_update();
        if let Some(helper) = self.helper {
            select(helper, self_id);
        }
    }

    /// 対象番号の解決: 対象から番号を取り、全体番号があれば差し替え、
    /// 負でなくなるまで空でない要素を探して減らしていく。最後に切り替え子を更新する。
    pub fn update_target_index(
        &mut self,
        arg_third: u32,
        global_index: i32,
        query_target: &dyn Fn(u32) -> i32,
        query_global: &dyn Fn(i32) -> i32,
        update_switch_child: &mut dyn FnMut(),
    ) {
        if self.modifier_active && self.target.is_some() {
            self.index = query_target(arg_third);
            if global_index >= 0 {
                self.index = query_global(global_index);
            }
            if self.index >= 0 {
                let n = self.targets.len() as i32;
                while self.index >= 0
                    && (self.index >= n || self.targets[self.index as usize].is_none())
                {
                    self.index -= 1;
                }
            }
        }
        update_switch_child();
    }
}

/// 子ワールドデータ更新用のデータ。
#[derive(Clone, Copy, Debug, Default)]
pub struct ChildUpdateData {
    /// 時刻
    pub time: f32,
    /// フラグ 0
    pub flag0: bool,
    /// フラグ 1
    pub flag1: bool,
    /// フラグ 2
    pub flag2: bool,
    /// フラグ 3
    pub flag3: bool,
    /// フラグ 4
    pub flag4: bool,
}

/// 名前配列を持つノードの子走査。
/// 現在名と子の名前が異なる子だけ、名前を差し替えてからワールドデータを更新する。
pub fn update_children_world_data(
    time: f32,
    flag_byte: u8,
    children: &[Option<u64>],
    names: &[String],
    current_name: &str,
    set_name: &mut dyn FnMut(usize, &str),
    update_child: &mut dyn FnMut(u64, &ChildUpdateData),
) {
    let data = ChildUpdateData {
        time,
        flag0: ((flag_byte >> 1) & 1) != 0,
        flag1: false,
        flag2: false,
        flag3: false,
        flag4: false,
    };
    for (index, child) in children.iter().enumerate() {
        if let Some(child_id) = child {
            let name = &names[index];
            if name != current_name {
                set_name(index, current_name);
                update_child(*child_id, &data);
            }
        }
    }
}

/// 参照の読み込み: 基底読み込みの後、版が新しければ参照を差し替える。
pub fn load_ref_from_stream(
    slot: &mut Option<u64>,
    version: u32,
    base_load: &mut dyn FnMut(),
    read_ref: &mut dyn FnMut() -> Option<u64>,
    dec: &mut dyn FnMut(u64),
    inc: &mut dyn FnMut(u64),
) {
    base_load();
    if version >= 0x0A00010C {
        let replacement = read_ref();
        replace_ref_counted(slot, replacement, dec, inc);
    }
}

/// ストリームへ LOD 対象参照（ヘルパ参照）を書き出すラッパ。
pub fn save_lod_target_ref(
    base_save: &mut dyn FnMut(),
    write_ref: &mut dyn FnMut(u64),
    helper: u64,
) {
    base_save();
    write_ref(helper);
}

/// 複製時のヘルパ参照の移し替え。
/// 元にヘルパがあれば複製して参照差し替え、なければ行き先の参照を外す。
pub fn clone_lod_helper(
    dest_helper: &mut Option<u64>,
    src_helper: Option<u64>,
    clone_helper: &dyn Fn(u64) -> u64,
    dec: &mut dyn FnMut(u64),
    inc: &mut dyn FnMut(u64),
) {
    if let Some(src) = src_helper {
        let cloned = clone_helper(src);
        replace_ref_counted(dest_helper, Some(cloned), dec, inc);
    } else {
        replace_ref_counted(dest_helper, None, dec, inc);
    }
}

/// 等価判定: 基底が一致し、保持参照の有無が一致し、両方ある場合は
/// 種別が一致して内容比較が「異ならない」ことを確かめる。
pub fn lod_equals(
    base_equal: bool,
    self_ref: Option<u64>,
    other_ref: Option<u64>,
    kind_of: &dyn Fn(u64) -> u32,
    differs: &dyn Fn(u64, u64) -> bool,
) -> bool {
    if !base_equal {
        return false;
    }
    if (self_ref.is_some() && other_ref.is_none())
        || (self_ref.is_none() && other_ref.is_some())
    {
        return false;
    }
    if let (Some(a), Some(b)) = (self_ref, other_ref) {
        if kind_of(a) == kind_of(b) && !differs(a, b) {
            return false;
        }
    }
    true
}

/// 複製 LOD ノードの生成結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct CreatedLodNode {
    /// 生成されたかどうか
    pub created: bool,
    /// 時刻フィールド（初期値 0）
    pub time_field: i32,
    /// 有効フラグ（初期値 1）
    pub enabled: bool,
}

/// 複製ノードを作り、初期値を入れてから複製処理シームを呼ぶ。
pub fn create_clone_lod_node(
    allocate_ok: bool,
    clone_into: &mut dyn FnMut(&mut CreatedLodNode),
) -> CreatedLodNode {
    let mut node = CreatedLodNode {
        created: allocate_ok,
        time_field: 0,
        enabled: true,
    };
    if allocate_ok {
        node.time_field = 0;
        node.enabled = true;
    }
    clone_into(&mut node);
    node
}

/// 既定の LOD ノードを生成する（生成できなければなし）。
pub fn create_default_lod_node(allocate_ok: bool) -> Option<CreatedLodNode> {
    if allocate_ok {
        Some(CreatedLodNode {
            created: true,
            time_field: 0,
            enabled: true,
        })
    } else {
        None
    }
}

/// 範囲 LOD データ。
#[derive(Clone, Debug, Default)]
pub struct RangeLodData {
    /// 格子位置（中心）
    pub center: Point3,
    /// 範囲（近・遠）の列
    pub ranges: Vec<(f32, f32)>,
}

/// 範囲 LOD データの読み込み。
/// 旧版では中心・範囲数・各範囲を読み込んで設定し、新版では別経路シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn load_range_lod(
    version: u32,
    base_load: &mut dyn FnMut(),
    read_center: &mut dyn FnMut() -> Point3,
    read_count: &mut dyn FnMut() -> u32,
    read_pair: &mut dyn FnMut() -> (f32, f32),
    set_data: &mut dyn FnMut(RangeLodData),
    load_new: &mut dyn FnMut(),
) {
    base_load();
    if version <= 0x0A00010B {
        let mut data = RangeLodData::default();
        data.center = read_center();
        let count = read_count();
        if count > 0 {
            data.ranges.reserve(count as usize);
            for _ in 0..count {
                let (near, far) = read_pair();
                data.ranges.push((near, far));
            }
        }
        set_data(data);
    } else {
        load_new();
    }
}

/// 表示文字列: 基底分と種別名を加え、LOD データがあればその分、
/// なければ「NULL LOD Data」を加える。
pub fn lod_viewer_strings(
    strings: &mut Vec<String>,
    base: &dyn Fn(&mut Vec<String>),
    type_name: &str,
    lod_data_strings: Option<&dyn Fn(&mut Vec<String>)>,
) {
    base(strings);
    strings.push(type_name.to_string());
    match lod_data_strings {
        Some(f) => f(strings),
        None => strings.push("NULL LOD Data".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_index_walks_down() {
        let mut state = LodNodeState {
            modifier_active: true,
            target: Some(1),
            targets: vec![Some(1), None, None],
            index: 0,
            ..Default::default()
        };
        let mut updated = false;
        state.update_target_index(
            0,
            -1,
            &|_| 2,
            &|_| 0,
            &mut || updated = true,
        );
        assert_eq!(state.index, 0);
        assert!(updated);
    }

    #[test]
    fn range_load_old() {
        let mut stored = None;
        load_range_lod(
            0x0A00010B,
            &mut || {},
            &mut || Point3::new(1.0, 2.0, 3.0),
            &mut || 1,
            &mut || (5.0, 50.0),
            &mut |d| stored = Some(d),
            &mut || panic!("new path"),
        );
        let data = stored.unwrap();
        assert_eq!(data.ranges, vec![(5.0, 50.0)]);
    }

    #[test]
    fn equals_mismatch_presence() {
        assert!(!lod_equals(true, Some(1), None, &|_| 0, &|_, _| false));
        assert!(lod_equals(true, None, None, &|_| 0, &|_, _| false));
    }
}
