//! 影形状の追加。
//!
//! シェーダが目標の型チェーンに属する場合だけ処理する。
//! プロパティ種別が範囲内なら、反復位置（無ければ先頭）から
//! リストを探し、一致すればそのノードを反復位置の前へ移して
//! 処理する。一致しなければ、種別 12 のフラグが立たないか
//! 種別が 4 の場合に、保持体経由で処理してからリストへ追加する。

use crate::b055_shadow_light::{is_type_in_chain, TypeChain};

/// バウンドが無い場合に使う既定バウンドの識別子。
pub const DEFAULT_GEOMETRY_BOUND: usize = usize::MAX;

/// 形状のプロパティ状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeometryProperty {
    /// プロパティ種別値。プロパティが無い場合は呼び出し側で -1 とする。
    pub type_value: i32,
    /// 種別 12 に対するフラグ判定の結果。
    pub flag_12: bool,
}

/// 追加対象の形状。
#[derive(Clone, Copy, Debug)]
pub struct GeometryItem {
    /// シェーダの型チェーン。シェーダが無い場合は `None`。
    pub shader_type_chain: Option<&'static TypeChain>,
    /// プロパティ状態。無い場合は `None`。
    pub property: Option<GeometryProperty>,
    /// バウンドの識別子。無い場合は `None`。
    pub bound: Option<usize>,
}

/// 形状リスト。順序と反復位置を持つ。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeometryList {
    /// 形状識別子の順序。
    pub order: Vec<usize>,
    /// 反復位置（順序への添字）。
    pub iter: Option<usize>,
}

/// 形状追加。処理と追加はシーム（クロージャ）へ委ねる。
/// `process` は形状識別子とバウンド識別子を受け取る。
/// `append` は保持体経由の追加を表し、形状識別子を受け取る。
pub fn add_geometry(
    list: &mut GeometryList,
    geometries: &[GeometryItem],
    geometry: usize,
    shader_target: usize,
    mut process: impl FnMut(usize, usize),
    mut append: impl FnMut(usize),
) {
    let item = &geometries[geometry];
    let chain = match item.shader_type_chain {
        Some(chain) => chain,
        None => return,
    };
    if !is_type_in_chain(Some(chain), shader_target) {
        return;
    }
    let (type_value, flag_12) = match item.property {
        Some(property) => (property.type_value, property.flag_12),
        None => (-1, false),
    };
    if type_value.wrapping_sub(1) as u32 > 10 {
        return;
    }
    let bound = item.bound.unwrap_or(DEFAULT_GEOMETRY_BOUND);
    let start = list.iter;
    let mut position = start.unwrap_or(0);
    let mut found = None;
    while position < list.order.len() {
        let current = position;
        position += 1;
        if list.order[current] == geometry {
            found = Some(current);
            break;
        }
    }
    if let Some(current) = found {
        if let Some(start_position) = start {
            if current != start_position {
                let moved = list.order.remove(current);
                list.order.insert(start_position, moved);
            }
        }
        process(geometry, bound);
        return;
    }
    if !flag_12 || type_value == 4 {
        process(geometry, bound);
        append(geometry);
    }
}
