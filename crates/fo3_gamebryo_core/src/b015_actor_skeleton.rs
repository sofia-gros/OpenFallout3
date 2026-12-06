//! 骨格・姿勢まわりの行群。ノード木の再帰収集、部位ごとの姿勢適用、
//! 姿勢一括変換、骨格ホルダの構築を集める。
//!
//! 部分着地: いずれも対象グラフの実体が後段接続のため、確保計算・
//! 参照解決の分岐・ループ順序といった中核部分を着地させ、実グラフ
//! 操作は名前つきシームとして残す。

/// 16 バイト境界の確保に必要な前進量。(16 - (addr & 15)) を返す。
pub fn alignment_pad(address: usize) -> usize {
    16 - (address & 15)
}

/// 収集レコード。値・変換・インデックスを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CollectRecord {
    /// ノードの値。
    pub value: i32,
    /// 変換の先頭成分（代表値）。
    pub transform_head: f32,
    /// 検索で得たインデックス（符号つきへ詰めて保持）。
    pub index: u16,
}

/// ノード木収集のシーム群。
pub trait CollectSeams {
    /// キーでインデックスを引く。見つからなければ u32::MAX 相当。
    fn lookup_index(&mut self, key: i32) -> u32;
    /// スケールを変換へ適用する（インデックスが有効な場合のみ）。
    fn apply_scale(&mut self, record: &mut CollectRecord);
    /// ノードを出力配列へ登録する。
    fn attach_node(&mut self, node: usize, out_count: usize);
    /// 出力スロットの位置を決める。
    fn output_slot(&mut self) -> usize;
    /// ノード列へ追加する。
    fn add_node(&mut self, node: usize);
    /// 子ノード群の親を返す。なければ 0。
    fn children_parent(&mut self, node: usize) -> usize;
    /// 親の子列を返す。
    fn children_of(&mut self, parent: usize) -> Vec<usize>;
    /// 子を解決する。解決できなければ 0。
    fn resolve_child(&mut self, child: usize) -> usize;
    /// 解決済みノードのオブジェクトを返す。なければ 0。
    fn object_of(&mut self, resolved: usize) -> usize;
    /// オブジェクトが除外種別かどうか。
    fn is_excluded_kind(&mut self, object: usize) -> bool;
}

/// ノード木を再帰収集する。
///
/// 手順: 0x60 バイト確保（シーム側の前提として前進量計算を共有）に
/// 値と変換をコピーし、キー検索でインデックスを得て符号つきへ
/// 詰める。-1 でなければスケール適用シームを呼ぶ。登録シーム → 
/// 出力スロットへレコードを置く → ノード列へ追加、の順に処理し、
/// 子群の親があれば各子について「解決 → オブジェクト取得 → 除外
/// 判定」を経て、子とオブジェクトがあり除外でない場合のみ再帰する。
#[allow(clippy::too_many_arguments)]
pub fn collect_node_tree(
    node: usize,
    node_value: i32,
    node_key: i32,
    out: &mut Vec<Option<CollectRecord>>,
    out_count: usize,
    seams: &mut dyn CollectSeams,
) {
    let mut record = CollectRecord {
        value: node_value,
        transform_head: 0.0,
        index: 0,
    };
    let index = seams.lookup_index(node_key);
    record.index = index as u16;
    if (index as i32) != -1 {
        seams.apply_scale(&mut record);
    }
    seams.attach_node(node, out_count);
    let slot = seams.output_slot();
    if slot >= out.len() {
        out.resize(slot + 1, None);
    }
    out[slot] = Some(record);
    seams.add_node(node);
    let parent = seams.children_parent(node);
    if parent != 0 {
        for child in seams.children_of(parent) {
            let resolved = if child != 0 {
                seams.resolve_child(child)
            } else {
                0
            };
            let object = if resolved != 0 {
                seams.object_of(resolved)
            } else {
                0
            };
            let excluded = if object != 0 && seams.is_excluded_kind(object) {
                object
            } else {
                0
            };
            if child != 0 && object != 0 && excluded == 0 {
                collect_node_tree(child, node_value, node_key, out, out_count, seams);
            }
        }
    }
}

/// 姿勢一括変換。スケール源のスケールを取り、骨格の件数だけ
/// 「変換構築 → 平行移動へスケールを乗算 → ローカル設定」を繰り返し、
/// 最後に状態更新と一括書き出しシームを呼ぶ。
pub fn apply_pose_scale(
    scale: f32,
    count: i32,
    mut build_transform: impl FnMut(i32) -> [f32; 4],
    mut set_local: impl FnMut(i32, [f32; 4]),
    mut finish: impl FnMut(i32),
) {
    let mut index = 0;
    while index < count {
        let mut translation = build_transform(index);
        for component in translation.iter_mut() {
            *component *= scale;
        }
        set_local(index, translation);
        index += 1;
    }
    finish(count);
}

/// 骨格ホルダ構築のシーム群。
pub trait SkeletonSeams {
    /// ルートのペイロードノードを返す。
    fn root_payload(&mut self, root: usize) -> usize;
    /// 骨格が既にあるかどうか。
    fn has_skeleton(&self) -> bool;
    /// 骨格を新規生成する。
    fn create_skeleton(&mut self);
    /// 3 つの配列のサイズを一括設定する。
    fn set_sizes(&mut self, count: i32);
    /// 骨へ名前とロックを設定する。
    fn fill_bone(&mut self, index: usize, name: i32, lock_translation: bool);
    /// 参照姿勢を設定する。
    fn set_reference_pose(&mut self, index: usize, transform: [f32; 4]);
    /// 親インデックスを設定する。
    fn set_parent_index(&mut self, index: usize, parent: i32);
    /// レコードを解放する（確保先頭へ戻してから渡す）。
    fn deallocate_record(&mut self, record: usize);
    /// レコード列を空にする。
    fn remove_all_records(&mut self);
    /// 姿勢データを生成する。
    fn create_pose(&mut self);
    /// 姿勢データを初期化する。
    fn init_pose(&mut self);
    /// 変換列のサイズを設定する。
    fn set_transform_size(&mut self, count: i32);
}

/// 骨格ホルダを構築する。
///
/// 手順: ルートがなければ戻る。ペイロードを取り、収集シーム相当の
/// 前段（呼び出し側で実施）を経たレコード列が与えられた前提で、
/// 骨格が無ければ生成して 3 配列のサイズを設定し、全レコードに
/// ついて骨・参照姿勢・親インデックスを埋める。次に全レコードを
/// 解放して列を空にし、姿勢データを生成・初期化して、骨件数で
/// 変換列サイズを設定する。
pub fn build_skeleton(
    root: usize,
    records: &[(i32, [f32; 4], i32)],
    record_handles: &[usize],
    seams: &mut dyn SkeletonSeams,
) {
    if root == 0 {
        return;
    }
    let _payload = seams.root_payload(root);
    if !seams.has_skeleton() {
        seams.create_skeleton();
        let count = records.len() as i32;
        seams.set_sizes(count);
        for (i, &(name, transform, parent)) in records.iter().enumerate() {
            seams.fill_bone(i, name, true);
            seams.set_reference_pose(i, transform);
            seams.set_parent_index(i, parent);
        }
    }
    for &handle in record_handles {
        if handle != 0 {
            seams.deallocate_record(handle);
        }
    }
    seams.remove_all_records();
    seams.create_pose();
    seams.init_pose();
    seams.set_transform_size(records.len() as i32);
}

/// 部位姿勢適用の判定中核。ルートがなければ処理なし、部位の
/// フラグに 1 が立っていれば処理なし、という早期終了を先に判定し、
/// 残りは「半径 1.0 の一括設定 → 記述子選択 → ループ」の順序だけを
/// シーム越しに実行する。
pub trait SidePoseSeams {
    /// オブジェクトの半径へ 1.0 を設定する。
    fn set_radius_one(&mut self, object: usize);
    /// フレーム列を取り出す。
    fn load_frames(&mut self, side: i32) -> Vec<i32>;
    /// 1 ノード分の姿勢を適用する。
    fn apply_node(&mut self, node: usize, mapping: i32);
}

/// 部位姿勢を適用する。`mapping` が -1 の要素と、ノードが 0 の要素は
/// 読み飛ばす。有効な要素ごとに半径設定と適用を行い、処理した
/// ノード数を返す。
pub fn apply_side_pose(
    has_root: bool,
    limb_flagged: bool,
    mappings: &[i32],
    nodes: &[usize],
    seams: &mut dyn SidePoseSeams,
) -> usize {
    if !has_root {
        return 0;
    }
    if limb_flagged {
        return 0;
    }
    let mut applied = 0;
    for (i, &mapping) in mappings.iter().enumerate() {
        if mapping == -1 {
            continue;
        }
        let node = nodes.get(applied).copied().unwrap_or(0);
        if node == 0 {
            continue;
        }
        seams.set_radius_one(node);
        seams.apply_node(node, mapping);
        applied += 1;
        let _ = i;
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alignment_pad_values() {
        assert_eq!(alignment_pad(0x1000), 16);
        assert_eq!(alignment_pad(0x1001), 15);
        assert_eq!(alignment_pad(0x100f), 1);
    }

    #[test]
    fn pose_scale_multiplies_every_component_in_order() {
        let mut set = Vec::new();
        let mut finished = 0;
        apply_pose_scale(
            2.0,
            2,
            |i| [i as f32, 1.0, 2.0, 3.0],
            |i, t| set.push((i, t)),
            |c| finished = c,
        );
        assert_eq!(
            set,
            vec![(0, [0.0, 2.0, 4.0, 6.0]), (1, [2.0, 2.0, 4.0, 6.0])]
        );
        assert_eq!(finished, 2);
    }

    #[derive(Default)]
    struct Skel {
        log: Vec<String>,
        has: bool,
    }
    impl SkeletonSeams for Skel {
        fn root_payload(&mut self, _r: usize) -> usize {
            9
        }
        fn has_skeleton(&self) -> bool {
            self.has
        }
        fn create_skeleton(&mut self) {
            self.log.push("create".into());
        }
        fn set_sizes(&mut self, c: i32) {
            self.log.push(format!("sizes{c}"));
        }
        fn fill_bone(&mut self, i: usize, _n: i32, lock: bool) {
            self.log.push(format!("bone{i}:{lock}"));
        }
        fn set_reference_pose(&mut self, i: usize, _t: [f32; 4]) {
            self.log.push(format!("pose{i}"));
        }
        fn set_parent_index(&mut self, i: usize, _p: i32) {
            self.log.push(format!("parent{i}"));
        }
        fn deallocate_record(&mut self, h: usize) {
            self.log.push(format!("free{h}"));
        }
        fn remove_all_records(&mut self) {
            self.log.push("clear".into());
        }
        fn create_pose(&mut self) {
            self.log.push("newpose".into());
        }
        fn init_pose(&mut self) {
            self.log.push("initpose".into());
        }
        fn set_transform_size(&mut self, c: i32) {
            self.log.push(format!("tsize{c}"));
        }
    }

    #[test]
    fn build_skeleton_orders_all_steps() {
        let mut seams = Skel::default();
        let records = vec![(1, [0.0; 4], -1), (2, [1.0, 0.0, 0.0, 0.0], 0)];
        build_skeleton(5, &records, &[100, 0], &mut seams);
        assert_eq!(
            seams.log,
            vec![
                "create", "sizes2", "bone0:true", "pose0", "parent0", "bone1:true", "pose1",
                "parent1", "free100", "clear", "newpose", "initpose", "tsize2"
            ]
        );
        let mut seams2 = Skel::default();
        build_skeleton(0, &records, &[], &mut seams2);
        assert!(seams2.log.is_empty());
    }
}
