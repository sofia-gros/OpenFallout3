//! 背面→前面アキュムレータのクイックソートと BSP ノードの下書き。
//!
//! ジオメトリ配列とソート値配列を並行に交換する中央値ピボット方式、
//! 平面のワールド化、変換適用時の子への伝播順序を再現する。

use crate::b019_obb::{Mat3, Vec3};

/// ソート対象。ジオメトリ識別子とソート値の並行配列。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GeometrySortArrays {
    /// ジオメトリ識別子列。
    pub geometries: Vec<i32>,
    /// ソート値列。
    pub values: Vec<f32>,
}

/// ピボット値を得る。左・中央・右の中央値を分岐ツリーで選ぶ。
pub fn get_pivot_value(values: &[f32], left: usize, right: usize) -> f32 {
    let mid = (left + right) >> 1;
    if values[left] < values[mid] {
        if values[mid] < values[right] {
            return values[mid];
        }
        if values[left] < values[right] {
            return values[right];
        }
        return values[left];
    }
    if values[left] < values[right] {
        return values[left];
    }
    if values[mid] < values[right] {
        return values[right];
    }
    values[mid]
}

/// クイックソート本体。右が左より大きい間だけ処理し、ピボットで分割して
/// ジオメトリと値を同時に交換する。分割位置が右端と一致すれば左側だけ、
/// そうでなければ左右双方へ再帰する。
pub fn quick_sort(arrays: &mut GeometrySortArrays, left: i32, right: i32) {
    if right > left {
        let mut i_left = left - 1;
        let mut i = right + 1;
        let pivot = get_pivot_value(&arrays.values, left as usize, right as usize);
        loop {
            loop {
                i -= 1;
                if !(arrays.values[i as usize] > pivot) {
                    break;
                }
            }
            loop {
                i_left += 1;
                if !(arrays.values[i_left as usize] < pivot) {
                    break;
                }
            }
            if i_left >= i {
                break;
            }
            arrays.geometries.swap(i_left as usize, i as usize);
            arrays.values.swap(i_left as usize, i as usize);
        }
        if i == right {
            quick_sort(arrays, left, i - 1);
        } else {
            quick_sort(arrays, left, i);
            quick_sort(arrays, i + 1, right);
        }
    }
}

/// 全項目の解放。解放対象がある場合だけ：全体フックシーム→項目を末尾から
/// 取り出して解放シームへ渡す→リンクリストを先頭から解放プールへ戻す→
/// 末尾処理シーム、の順序でイベントを記録する。
pub fn release_all_items(
    has_target: bool,
    items: &mut Vec<i32>,
    list_nodes: &mut Vec<i32>,
    events: &mut Vec<String>,
) {
    if has_target {
        events.push("global_release".to_string());
        let mut cur = items.len();
        let mut item = if cur > 0 {
            cur -= 1;
            items[cur]
        } else {
            0
        };
        while item != 0 {
            events.push(format!("release_item:{item}"));
            item = if cur > 0 {
                cur -= 1;
                items[cur]
            } else {
                0
            };
        }
        items.clear();
        while !list_nodes.is_empty() {
            let node = list_nodes.remove(0);
            events.push(format!("recycle_node:{node}"));
        }
        events.push("tail_process".to_string());
    }
}

/// 背面→前面ソートの準備。未設定なら未ソートリストを採用し、件数を記録、
/// 0件なら戻る。容量不足なら配列を作り直す（イベントで表現）。リストを
/// 走査して視線方向との内積をソート値とし、最後にクイックソートを呼ぶ。
pub fn sort_geometries_back_to_front(
    list_values: &[f32],
    view_dir: Vec3,
    item_directions: &[Vec3],
    arrays: &mut GeometrySortArrays,
    capacity: &mut usize,
    events: &mut Vec<String>,
) {
    let count = list_values.len();
    if count == 0 {
        return;
    }
    if count > *capacity {
        events.push("realloc".to_string());
        *capacity = count;
    }
    arrays.geometries.clear();
    arrays.values.clear();
    for i in 0..count {
        arrays.geometries.push(i as i32);
        let d = item_directions[i];
        arrays
            .values
            .push(d.x * view_dir.x + d.y * view_dir.y + d.z * view_dir.z);
    }
    quick_sort(arrays, 0, count as i32 - 1);
}

/// 複製シーム。生成→基底複写シーム→返却の順序をイベントで表す。
pub fn clone_accumulator(events: &mut Vec<String>) -> bool {
    events.push("create".to_string());
    events.push("copy_base".to_string());
    true
}

/// BSP ノードの更新。基底のワールドデータ更新シームの後に、平面の
/// ワールド化を行う順序をイベントで表す。
pub fn update_bsp_node(events: &mut Vec<String>) {
    events.push("update_world_data".to_string());
    events.push("update_world_plane".to_string());
}

/// BSP ノードのワールド平面。モデル法線を回転し、平行移動との内積へ
/// スケール×モデル定数を加えたものをワールド定数とする。
pub fn update_world_plane(
    rotation: &Mat3,
    translation: Vec3,
    scale: f32,
    model_normal: Vec3,
    model_constant: f32,
) -> (Vec3, f32) {
    let normal = rotation.apply(model_normal);
    let mut world_constant = translation.dot(normal);
    let old = world_constant;
    world_constant = old + scale * model_constant;
    (normal, world_constant)
}

/// 平面への変換適用結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneTransformResult {
    /// 変換後の法線。
    pub normal: Vec3,
    /// 変換後の定数。
    pub constant: f32,
}

/// 平面へ変換を適用する。逆行列シームで法線を変換し、定数へ
/// 変換後法線と平行移動の内積を加える。
pub fn apply_plane_transform(
    normal: Vec3,
    constant: f32,
    inverse: &Mat3,
    translation: Vec3,
    use_transform_normal: bool,
    transform_normal: impl FnOnce(&Mat3, Vec3) -> Vec3,
) -> PlaneTransformResult {
    let new_normal = if use_transform_normal {
        transform_normal(inverse, normal)
    } else {
        // 行列×法線（転置なしの素の適用）
        inverse.apply(normal)
    };
    PlaneTransformResult {
        normal: new_normal,
        constant: constant + new_normal.dot(translation),
    }
}

/// 子への変換伝播順序の決定。左側フラグが真なら合成変換を全子へ真で伝播、
/// 偽なら元の変換を全子へ真で伝播する。平面適用の種別も返す。
pub fn apply_transform_propagation(on_left: bool, child_count: usize) -> (bool, Vec<bool>) {
    (on_left, vec![true; child_count])
}

/// ストリーム読み込み時の子処理順序。分類シームの結果が 2 なら
/// 第2子→第1子の順、それ以外は第1子→第2子の順。
pub fn stream_child_order(classify_first: i32, classify_second: impl FnOnce() -> i32) -> Vec<u8> {
    let mut r = classify_first;
    if r == 0 {
        r = classify_second();
    }
    if r == 2 {
        vec![2, 1]
    } else {
        vec![1, 2]
    }
}

/// BSP ノードの生成・複製に使う初期化イベント列。確保→基底初期化→
/// 2つの部分オブジェクト初期化→子ノード初期化（容量2）→複写シーム→
/// 平面4値のコピー、の順序を返す。
pub fn create_bsp_node_events() -> Vec<&'static str> {
    vec![
        "alloc:0xcc",
        "base_init",
        "sub_init_a",
        "sub_init_b",
        "children_init:2",
        "copy_members",
        "copy_plane_quad",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pivot_is_median() {
        assert_eq!(get_pivot_value(&[1.0, 5.0, 9.0], 0, 2), 5.0);
        assert_eq!(get_pivot_value(&[9.0, 5.0, 1.0], 0, 2), 5.0);
        assert_eq!(get_pivot_value(&[5.0, 9.0, 1.0], 0, 2), 5.0);
        assert_eq!(get_pivot_value(&[5.0, 1.0, 9.0], 0, 2), 5.0);
    }

    #[test]
    fn quick_sort_orders_values() {
        let mut arrays = GeometrySortArrays {
            geometries: vec![0, 1, 2, 3, 4],
            values: vec![5.0, 1.0, 4.0, 2.0, 3.0],
        };
        quick_sort(&mut arrays, 0, 4);
        assert_eq!(arrays.values, vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        // 値とジオメトリの対応が保たれている
        for (g, v) in arrays.geometries.iter().zip(arrays.values.iter()) {
            let original = [5.0, 1.0, 4.0, 2.0, 3.0][*g as usize];
            assert_eq!(&original, v);
        }
    }

    #[test]
    fn release_order() {
        let mut items = vec![10, 20];
        let mut nodes = vec![1, 2];
        let mut events = Vec::new();
        release_all_items(true, &mut items, &mut nodes, &mut events);
        assert_eq!(
            events,
            vec![
                "global_release",
                "release_item:20",
                "release_item:10",
                "recycle_node:1",
                "recycle_node:2",
                "tail_process"
            ]
        );
        let mut events2 = Vec::new();
        release_all_items(false, &mut vec![], &mut vec![], &mut events2);
        assert!(events2.is_empty());
    }

    #[test]
    fn world_plane_math() {
        let identity = Mat3 {
            col0: Vec3::new(1.0, 0.0, 0.0),
            col1: Vec3::new(0.0, 1.0, 0.0),
            col2: Vec3::new(0.0, 0.0, 1.0),
        };
        let (n, c) = update_world_plane(
            &identity,
            Vec3::new(1.0, 2.0, 3.0),
            2.0,
            Vec3::new(0.0, 1.0, 0.0),
            4.0,
        );
        assert_eq!(n, Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(c, 2.0 + 8.0);
    }

    #[test]
    fn child_order_branches() {
        assert_eq!(stream_child_order(2, || 0), vec![2, 1]);
        assert_eq!(stream_child_order(1, || 0), vec![1, 2]);
        assert_eq!(stream_child_order(0, || 2), vec![2, 1]);
        assert_eq!(stream_child_order(0, || 1), vec![1, 2]);
    }
}
