//! B028 ドラフト: 結合境界体積と衝突オブジェクト (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。

/// 追加時に容量不足なら拡張する文字列配列のモデル。
#[derive(Clone, Debug, Default)]
pub struct StringArray {
    /// 格納済み文字列。
    pub items: Vec<String>,
    /// 現在の容量。
    pub capacity: usize,
    /// 拡張単位。
    pub grow_by: usize,
}

impl StringArray {
    /// 末尾追加。index が容量以上なら index + grow_by まで拡張する。
    pub fn add(&mut self, value: String) {
        let index = self.items.len();
        if index >= self.capacity {
            self.capacity = index + self.grow_by;
        }
        self.items.push(value);
    }
}

/// 非ソート形状リストを持つ結合境界体積。
#[derive(Clone, Debug, Default)]
pub struct UnionBoundingVolume {
    /// 形状種別。
    pub type_id: u32,
    /// 非ソート形状リスト (要素は同一性トークン)。
    pub unsorted_geometry: Vec<u32>,
    /// 子境界体積の種別トークン列。
    pub bounding_volumes: Vec<u32>,
}

impl UnionBoundingVolume {
    /// 等価判定: 相手の種別が 4 でない、または要素数が違う、または
    /// いずれかの要素が異なれば false。全て一致すれば true。
    pub fn equals_unsorted(&self, other: &UnionBoundingVolume) -> bool {
        if other.type_id != 4 {
            return false;
        }
        if self.unsorted_geometry.len() != other.unsorted_geometry.len() {
            return false;
        }
        for i in 0..self.unsorted_geometry.len() {
            if self.unsorted_geometry[i] != other.unsorted_geometry[i] {
                return false;
            }
        }
        true
    }

    /// 表示文字列を追加する: 先頭に "<接頭辞> = UNION_BV" (確保長は
    /// 接頭辞長 + 12)、続いて子ごとに " child <i>" (確保長 13) を作り、
    /// 子の表示文字列追加を呼ぶ (子呼び出しはイベントとして記録)。
    pub fn add_viewer_strings(&self, prefix: &str, strings: &mut StringArray, events: &mut Vec<String>) {
        strings.add(format!("{} = UNION_BV", prefix));
        for i in 0..self.bounding_volumes.len() {
            let child_prefix = format!(" child {}", i);
            events.push(format!("child_viewer:{}:{}", self.bounding_volumes[i], child_prefix));
        }
    }
}

/// ペア配列の要素wise 委譲: i の昇順に obj[i] へ (相手[i], 文脈) を渡す。
/// 呼び出し記録は各要素の `calls` に残る。
pub fn dispatch_pairs(objects: &mut [Vec<(i64, i64)>], args: &[i64], context: i64) {
    for i in 0..objects.len() {
        let arg = args[i];
        objects[i].push((arg, context));
    }
}

/// シェーダオブジェクト生成: 新規オブジェクトに値を設定して返す。
pub fn create_shader_object(value: u32, events: &mut Vec<String>) -> u32 {
    events.push(format!("set_something:{}", value));
    value
}

/// 保存可能オブジェクト配列の保存: 基底保存の後、要素数を書き、
/// null でない要素だけ順に保存する。
pub fn save_savable_array(element_count: u16, objects: &[Option<u32>], events: &mut Vec<String>) {
    events.push("save_value".to_string());
    events.push(format!("serialize_count:{}", element_count));
    for obj in objects.iter().take(element_count as usize) {
        if let Some(id) = obj {
            events.push(format!("save_binary:{}", id));
        }
    }
}

/// オブジェクト配列の読み込み: 基底読み込みの後、個数 (4 バイト) を読み、
/// 個数分だけ要素を生成し、既存ポインタ列に同値があっても無くても
/// (走査のみで分岐しない) 末尾へ追加する。
pub fn load_object_array(
    stream_bytes_written: &mut u32,
    count: u32,
    mut make_item: impl FnMut() -> Option<u32>,
    existing: &[u32],
    items: &mut Vec<u32>,
    events: &mut Vec<String>,
) {
    events.push("load_base".to_string());
    *stream_bytes_written += 4;
    for _ in 0..count {
        if let Some(item) = make_item() {
            for j in 0..existing.len() {
                let _found = item == existing[j];
            }
            items.push(item);
        }
    }
}

/// シェーダ配列所有者の初期化: 配列は (grow=2, 割当=1) で初期化し、
/// エントリは null。
#[derive(Clone, Debug)]
pub struct ShaderArrayOwner {
    /// 配列の拡張単位。
    pub array_grow: u32,
    /// 配列の初期割当。
    pub array_alloc: u32,
    /// 現在のエントリ。
    pub entry: Option<u32>,
}

impl Default for ShaderArrayOwner {
    fn default() -> Self {
        Self { array_grow: 2, array_alloc: 1, entry: None }
    }
}

/// 衝突オブジェクト: シーンオブジェクトへの参照を持つ。
#[derive(Clone, Debug, Default)]
pub struct CollisionObject {
    /// シーンオブジェクトのトークン。
    pub scene_object: Option<u32>,
}

impl CollisionObject {
    /// 生成: シーンオブジェクトを保持し、相手側の衝突参照が自分でなければ割り当てる。
    pub fn new(scene_object: Option<u32>, peer_collision: Option<u32>, self_token: u32, events: &mut Vec<String>) -> Self {
        let obj = Self { scene_object };
        if let Some(peer) = scene_object {
            if peer_collision != Some(self_token) {
                events.push(format!("assign_collision:{}", peer));
            }
        }
        obj
    }

    /// シーンオブジェクト設定: 代入の後、相手側の衝突参照が自分でなければ割り当てる。
    pub fn set_scene_object(&mut self, object: Option<u32>, peer_collision: Option<u32>, self_token: u32, events: &mut Vec<String>) {
        self.scene_object = object;
        if let Some(peer) = object {
            if peer_collision != Some(self_token) {
                events.push(format!("assign_collision:{}", peer));
            }
        }
    }

    /// リンク: 基底リンクの後、読み込み済みオブジェクトをシーンオブジェクトにする。
    pub fn link_object(&mut self, loaded: Option<u32>, events: &mut Vec<String>) {
        events.push("base_link_object".to_string());
        self.scene_object = loaded;
    }

    /// 別型リンク: 基底リンクの後、保持フィールドを引数に補助呼び出しを行う。
    pub fn link_object_aux(&self, field: u32, events: &mut Vec<String>) {
        events.push("base_link_object".to_string());
        events.push(format!("aux_link:{}", field));
    }

    /// バイナリ読み込み: 基底読み込みの後、ストリーム状態をリセットする。
    pub fn load_binary(&self, events: &mut Vec<String>) {
        events.push("base_load_binary".to_string());
        events.push("reset_stream_state".to_string());
    }

    /// 表示文字列: 基底、型名、追加分 (シーム) の順に追加する。
    pub fn add_viewer_strings(&self, type_name: &str, strings: &mut StringArray, events: &mut Vec<String>) {
        events.push("base_viewer_strings".to_string());
        strings.add(type_name.to_string());
        events.push("extra_viewer_strings".to_string());
    }

    /// デバッグ書き出し: 型名文字列と "m_pkSceneObject" 文字列を、
    /// それぞれ容量不足なら拡張してから位置指定で書き込む。
    pub fn write_debug_strings(&self, type_name: &str, scene_value: &str, strings: &mut StringArray) {
        strings.add(type_name.to_string());
        strings.add(format!("m_pkSceneObject = {}", scene_value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_equals_type_gate() {
        let a = UnionBoundingVolume { type_id: 4, unsorted_geometry: vec![1, 2], bounding_volumes: vec![] };
        let b = UnionBoundingVolume { type_id: 3, unsorted_geometry: vec![1, 2], bounding_volumes: vec![] };
        assert!(!a.equals_unsorted(&b));
        let c = UnionBoundingVolume { type_id: 4, unsorted_geometry: vec![1, 9], bounding_volumes: vec![] };
        assert!(!a.equals_unsorted(&c));
        let d = UnionBoundingVolume { type_id: 4, unsorted_geometry: vec![1, 2], bounding_volumes: vec![] };
        assert!(a.equals_unsorted(&d));
    }

    #[test]
    fn union_viewer_strings() {
        let u = UnionBoundingVolume { type_id: 4, unsorted_geometry: vec![], bounding_volumes: vec![7, 8] };
        let mut s = StringArray { items: vec![], capacity: 4, grow_by: 2 };
        let mut ev = vec![];
        u.add_viewer_strings("Root", &mut s, &mut ev);
        assert_eq!(s.items, vec!["Root = UNION_BV".to_string()]);
        assert_eq!(ev, vec!["child_viewer:7: child 0".to_string(), "child_viewer:8: child 1".to_string()]);
    }

    #[test]
    fn dispatch_pairs_order() {
        let mut objs: Vec<Vec<(i64, i64)>> = vec![vec![], vec![]];
        dispatch_pairs(&mut objs, &[10, 20], 99);
        assert_eq!(objs, vec![vec![(10, 99)], vec![(20, 99)]]);
    }

    #[test]
    fn save_array_skips_null() {
        let mut ev = vec![];
        save_savable_array(3, &[Some(1), None, Some(3)], &mut ev);
        assert_eq!(ev, vec!["save_value", "serialize_count:3", "save_binary:1", "save_binary:3"]);
    }

    #[test]
    fn collision_set_scene_assigns_when_peer_differs() {
        let mut ev = vec![];
        let mut c = CollisionObject::default();
        c.set_scene_object(Some(5), Some(9), 1, &mut ev);
        assert_eq!(c.scene_object, Some(5));
        assert_eq!(ev, vec!["assign_collision:5"]);
        let mut ev2 = vec![];
        c.set_scene_object(Some(5), Some(1), 1, &mut ev2);
        assert!(ev2.is_empty());
    }

    #[test]
    fn shader_array_owner_defaults() {
        let o = ShaderArrayOwner::default();
        assert_eq!((o.array_grow, o.array_alloc, o.entry), (2, 1, None));
    }
}
