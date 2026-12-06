//! B038 下書き: ノードコピーと小規模生成の計算トレース移植。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// ノードのフィールド群。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeFields {
    /// ブロック 20（バイト列で保持）。
    pub blk20: Vec<u8>,
    /// ブロック 60。
    pub blk60: Vec<u8>,
    /// フィールド 11c。
    pub f11c: i32,
    /// フィールド 12c。
    pub f12c: i32,
    /// フィールド 130。
    pub f130: i32,
    /// フィールド 104。
    pub f104: i32,
    /// フィールド 108。
    pub f108: i32,
    /// フィールド f8。
    pub ff8: i32,
    /// フィールド a2。
    pub fa2: i32,
    /// ハンドル対象のフィールド 4。
    pub handle_field4: i32,
}

/// ノードコピー: 行き先が無ければ生成シームで作る。2 ブロックと
/// 5 フィールドをコピーし、f8 設定シームを呼ぶ。倍率が 1 でなければ
/// スケールシームを呼ぶ。ハンドルがあれば対象を取得して 3 つの
/// シームを順に呼び、対象のカウンタを減らす。最後に仕上げシーム。
#[allow(clippy::too_many_arguments)]
pub fn copy_node(
    src: &NodeFields,
    dst: Option<NodeFields>,
    make_node: &mut dyn FnMut() -> NodeFields,
    set_f8: &mut dyn FnMut(&mut NodeFields, i32),
    scale: &mut dyn FnMut(f32, &mut NodeFields),
    scale_factor: f32,
    handle: Option<i32>,
    handle_target: &mut dyn FnMut(&mut NodeFields, i32),
    finish: &mut dyn FnMut(&NodeFields),
) -> (NodeFields, i32) {
    let mut dst = match dst {
        Some(d) => d,
        None => make_node(),
    };
    dst.blk20 = src.blk20.clone();
    dst.blk60 = src.blk60.clone();
    dst.f11c = src.f11c;
    dst.f12c = src.f12c;
    dst.f130 = src.f130;
    dst.f104 = src.f104;
    dst.f108 = src.f108;
    set_f8(&mut dst, src.ff8);
    if scale_factor != 1.0 {
        scale(scale_factor, &mut dst);
    }
    let mut handle_counter = 0i32;
    if let Some(target) = handle {
        handle_target(&mut dst, target);
        handle_target(&mut dst, target);
        handle_target(&mut dst, target);
        if src.handle_field4 != 0 {
            handle_counter -= 1;
        }
        dst.fa2 = src.fa2;
    }
    finish(&dst);
    (dst, handle_counter)
}

/// 3 ベクトルからオブジェクトを生成して追加し、参照を解放して
/// 仕上げシームを呼ぶタスク追加。ベクトルの順序は a, c, b。
pub fn add_task_object(
    info: Option<(Vec4, Vec4, Vec4)>,
    objects: &mut Vec<(Vec4, Vec4, Vec4, i32)>,
    finish: &mut dyn FnMut(),
) {
    let Some((a, b, c)) = info else { return };
    objects.push((a, c, b, 1));
    let last = objects.len() - 1;
    objects[last].3 -= 1;
    finish();
}

/// ディスパッチ用オブジェクト生成: (a, b, c, 共有定数) で作り、
/// ディスパッチシーム、解放シームの順に呼ぶ。呼出順は記録される。
pub fn dispatch_object(
    a: i32,
    b: i32,
    c: f32,
    shared_const: usize,
    events: &mut Vec<String>,
) -> (i32, i32, f32, usize) {
    let obj = (a, b, c, shared_const);
    events.push("dispatch".to_string());
    events.push("release".to_string());
    obj
}

/// リストエージェント: 有効な子形状の添字を集め、末尾に番兵
/// 0xffffffff を置いて処理シームへ渡す。
pub fn list_agent_collect(
    child_enabled: &[bool],
    process: &mut dyn FnMut(&[u32]),
) {
    let mut hit_list: Vec<u32> = Vec::with_capacity(child_enabled.len() + 1);
    for (i, enabled) in child_enabled.iter().enumerate() {
        if *enabled {
            hit_list.push(i as u32);
        }
    }
    hit_list.push(0xffffffff);
    process(&hit_list);
}

/// 高さフィールドエージェントの接触点ループ（逆順）。
/// 距離が許容差を超えた点は除去し、それ以外は接触点を確定する。
pub fn height_field_agent_loop(
    spheres: &[Vec4],
    collide_out: &[Vec4],
    tolerance: f32,
    contact_ids: &mut [u16],
    remove_point: &mut dyn FnMut(u16),
    add_point: &mut dyn FnMut() -> u16,
    committed: &mut Vec<(Vec4, f32, u16)>,
) {
    let n = spheres.len() as i32;
    let mut i = n - 1;
    while i >= 0 {
        let idx = i as usize;
        let out = collide_out[idx];
        let sphere = spheres[idx];
        if out[3] > tolerance {
            if contact_ids[idx] != 0xffff {
                remove_point(contact_ids[idx]);
                contact_ids[idx] = 0xffff;
            }
        } else {
            let radius = sphere[3];
            let position = [
                sphere[0] + out[0] * (-radius),
                sphere[1] + out[1] * (-radius),
                sphere[2] + out[2] * (-radius),
                sphere[3] + out[3] * (-radius),
            ];
            if contact_ids[idx] == 0xffff {
                contact_ids[idx] = add_point();
                if contact_ids[idx] != 0xffff {
                    committed.push((position, out[3], contact_ids[idx]));
                }
            } else {
                committed.push((position, out[3], contact_ids[idx]));
            }
        }
        i -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_object_vector_order() {
        let mut objects = Vec::new();
        let mut finished = false;
        add_task_object(
            Some(([1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [3.0, 0.0, 0.0, 0.0])),
            &mut objects,
            &mut || finished = true,
        );
        // a, c, b の順で格納され、参照は解放済み。
        assert_eq!(objects[0].0[0], 1.0);
        assert_eq!(objects[0].1[0], 3.0);
        assert_eq!(objects[0].2[0], 2.0);
        assert_eq!(objects[0].3, 0);
        assert!(finished);
    }

    #[test]
    fn dispatch_order() {
        let mut events = Vec::new();
        dispatch_object(1, 2, 0.5, 42, &mut events);
        assert_eq!(events, vec!["dispatch", "release"]);
    }

    #[test]
    fn list_agent_sentinel() {
        let mut got = Vec::new();
        list_agent_collect(&[true, false, true], &mut |hits| got = hits.to_vec());
        assert_eq!(got, vec![0, 2, 0xffffffff]);
    }

    #[test]
    fn height_field_removes_far_points() {
        let spheres = [[0.0, 0.0, 0.0, 1.0]];
        let out = [[0.0, 0.0, 1.0, 5.0]];
        let mut ids = [3u16];
        let mut removed = Vec::new();
        let mut committed = Vec::new();
        height_field_agent_loop(
            &spheres,
            &out,
            0.1,
            &mut ids,
            &mut |id| removed.push(id),
            &mut || 9,
            &mut committed,
        );
        assert_eq!(removed, vec![3]);
        assert_eq!(ids, [0xffff]);
        assert!(committed.is_empty());
    }
}

/// BV ツリーの相手方ループ: 準備シームで得た相手方を順に辿り、
/// 子形状取得シームで形状を引き、修正済みボディへ設定してから
/// 衝突処理シームを呼ぶ。
pub fn bv_tree_partners_loop(
    partner_keys: &[u32],
    get_child_shape: &mut dyn FnMut(u32) -> usize,
    set_shape: &mut dyn FnMut(usize, u32),
    process: &mut dyn FnMut(u32),
) {
    for &key in partner_keys {
        let shape = get_child_shape(key);
        set_shape(shape, key);
        process(key);
    }
}

