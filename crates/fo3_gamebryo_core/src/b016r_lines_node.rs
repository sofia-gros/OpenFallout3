//! # ライン形状データとシーンノード
//!
//! ライン形状データの等価判定・読み込み・保存・ビューア文字列、
//! ノードへの子追加、自己と親への仮想呼び出し、プロパティ状態の
//! 下方向伝播、ノード等価判定を扱う。外部依存は名前つきシームとして
//! 分離し、走査順序と分岐を再現する。

/// オブジェクト識別子（0 は無し）。
pub type ObjectHandle = u32;

/// ライン形状データ。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinesData {
    /// 頂点ごとのフラグ列。
    pub flags: Vec<u8>,
    /// 頂点数。
    pub vertex_count: usize,
    /// 名前文字列（無い場合もある）。
    pub name: Option<Vec<u8>>,
    /// 名前の長さ。
    pub name_len: u16,
}

impl LinesData {
    /// 等価判定。基底等価シームが偽なら偽。名前の有無が食い違えば偽。
    /// 名前があれば長さぶんを1文字ずつ比較し、異なれば偽、
    /// すべて等しければ真を返す。
    pub fn is_lines_equal(
        &self,
        other: &LinesData,
        base_equal: &dyn Fn(&LinesData, &LinesData) -> bool,
    ) -> bool {
        if !base_equal(self, other) {
            return false;
        }
        if self.name.is_some() && other.name.is_none() {
            return false;
        }
        if self.name.is_none() && other.name.is_some() {
            return false;
        }
        if let (Some(mine), Some(theirs)) = (&self.name, &other.name) {
            for i in 0..self.name_len as usize {
                if mine.get(i) != theirs.get(i) {
                    return false;
                }
            }
        }
        true
    }
}

/// ライン形状の読み込みシーム。
pub trait LinesLoadStream {
    /// 基底部分のバイナリ読み込み。
    fn read_base(&mut self, data: &mut LinesData);
    /// フラグ列を読み込む。
    fn read_flags(&mut self, count: usize) -> Vec<u8>;
}

/// ライン形状データを読み込む。基底読み込みの後、頂点数ぶんの
/// フラグ列を確保して読み込む。
pub fn load_lines_data(data: &mut LinesData, stream: &mut dyn LinesLoadStream) {
    stream.read_base(data);
    let count = data.vertex_count;
    data.flags = stream.read_flags(count);
}

/// ライン形状の保存シーム（入出力オブジェクト）。
pub trait LinesSaveIo {
    /// バイト列を書き込み、書いた要素数を返す。
    fn write(&mut self, buffer: &[u8], element_count: usize) -> usize;
    /// 書き込み位置カウンタを進める。
    fn advance_counter(&mut self, amount: usize);
}

/// ライン形状データを保存する。基底保存シームの後、名前バッファを
/// 名前長ぶん書き込み、書き込み結果で位置カウンタを進める。
pub fn save_lines_data(
    data: &LinesData,
    base_save: &mut dyn FnMut(&LinesData),
    io: &mut dyn LinesSaveIo,
) {
    base_save(data);
    if let Some(name) = &data.name {
        let len = (data.name_len as usize).min(name.len());
        let written = io.write(&name[..len], 1);
        io.advance_counter(written);
    }
}

/// ライン形状のビューア文字列を登録する。基底登録シームの後、
/// 種別名と「フラグ」項目名を加える。
pub fn register_lines_viewer_strings(
    out: &mut Vec<String>,
    base_register: &mut dyn FnMut(&mut Vec<String>),
    type_name: &str,
    has_flags: bool,
) {
    base_register(out);
    out.push(type_name.to_string());
    out.push(format!("m_pkFlags: {}", if has_flags { "present" } else { "none" }));
}

/// 子追加のシーム。
pub trait NodeInsertSeams {
    /// 子を挿入し、保持されたオブジェクト（あれば）を返す。
    fn insert_child(&mut self, node: ObjectHandle, child: ObjectHandle) -> Option<ObjectHandle>;
    /// 保持オブジェクトの参照カウントを減らす。
    fn dec_ref_count(&mut self, object: ObjectHandle);
}

/// ノードへ子を追加する。挿入の結果として保持オブジェクトが
/// 返ってきた場合は、その参照カウントを減らす。
pub fn insert_child_into_node(
    seams: &mut dyn NodeInsertSeams,
    node: ObjectHandle,
    child: ObjectHandle,
) {
    let retained = seams.insert_child(node, child);
    if let Some(object) = retained {
        seams.dec_ref_count(object);
    }
}

/// 仮想呼び出しのシーム（ノード自身と親への呼び出し）。
pub trait NodeVirtualSeams {
    /// 自分自身への仮想スロット呼び出し（更新系）。
    fn call_self_virtual(&mut self, node: ObjectHandle);
    /// 親への仮想スロット呼び出し（通知系）。
    fn call_parent_virtual(&mut self, parent: ObjectHandle);
}

/// 自分への仮想呼び出しを行い、親があれば親への仮想呼び出しを行う。
pub fn update_node_and_parent(
    seams: &mut dyn NodeVirtualSeams,
    node: ObjectHandle,
    parent: Option<ObjectHandle>,
) {
    seams.call_self_virtual(node);
    if let Some(parent) = parent {
        seams.call_parent_virtual(parent);
    }
}

/// プロパティ状態伝播のシーム。
pub trait PropertyPassSeams {
    /// 基底クラスの下方向伝播を行う。
    fn base_downward_pass(&mut self, node: ObjectHandle, state: ObjectHandle);
    /// ローカル状態を構築し、識別子を返す。
    fn build_property_state(&mut self, node: ObjectHandle, state: ObjectHandle) -> ObjectHandle;
    /// 子へ下方向伝播する。
    fn child_downward_pass(&mut self, child: ObjectHandle, state: ObjectHandle);
    /// ローカル状態を破棄する。
    fn destroy_property_state(&mut self, state: ObjectHandle);
}

/// ノードのプロパティ状態を子へ下方向に伝播させる。
///
/// 基底伝播の後、ローカル状態を構築し、子列を順にたどって存在する
/// 子へローカル状態で伝播する。最後に、入力状態とローカル状態が
/// 異なればローカル状態を破棄する。
pub fn update_properties_downward_pass(
    seams: &mut dyn PropertyPassSeams,
    node: ObjectHandle,
    state: ObjectHandle,
    children: &[ObjectHandle],
) {
    seams.base_downward_pass(node, state);
    let local_state = seams.build_property_state(node, state);
    for &child in children {
        if child != 0 {
            seams.child_downward_pass(child, local_state);
        }
    }
    if state != local_state {
        seams.destroy_property_state(local_state);
    }
}

/// 子列を持つノードの等価判定モデル。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeWithChildren {
    /// 子列（要素は子ノードへの参照モデル）。
    pub children: Vec<Option<NodeEqView>>,
}

/// 等価判定で見る子ノードのビュー。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeEqView {
    /// 子自身の等価判定結果（基底等価シームで得る）。
    pub base_equal: bool,
    /// 子の子列。
    pub children: Vec<Option<NodeEqView>>,
}

/// ノード同士の等価判定。
///
/// 基底等価シームが偽なら偽。子件数が異なれば偽。各子について
/// 有無の食い違いがあれば偽、両方あれば子の等価判定が偽のときに
/// 偽を返す。すべて通過すれば真を返す。
pub fn is_node_equal(
    mine: &NodeWithChildren,
    other: &NodeWithChildren,
    base_equal: bool,
) -> bool {
    if !base_equal {
        return false;
    }
    if mine.children.len() != other.children.len() {
        return false;
    }
    for i in 0..mine.children.len() {
        let child0 = &mine.children[i];
        let child1 = &other.children[i];
        if (child0.is_some() && child1.is_none()) || (child0.is_none() && child1.is_some()) {
            return false;
        }
        if let (Some(c0), Some(c1)) = (child0, child1) {
            let view0 = NodeWithChildren { children: c0.children.clone() };
            let view1 = NodeWithChildren { children: c1.children.clone() };
            if !is_node_equal(&view0, &view1, c0.base_equal) {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_equal_name_cases() {
        let base = |_: &LinesData, _: &LinesData| true;
        let a = LinesData { name: Some(vec![b'a', b'b']), name_len: 2, ..Default::default() };
        let b = LinesData { name: Some(vec![b'a', b'b']), name_len: 2, ..Default::default() };
        let c = LinesData { name: Some(vec![b'a', b'c']), name_len: 2, ..Default::default() };
        let d = LinesData { name: None, ..Default::default() };
        assert!(a.is_lines_equal(&b, &base));
        assert!(!a.is_lines_equal(&c, &base));
        assert!(!a.is_lines_equal(&d, &base));
    }

    #[test]
    fn node_equal_child_cases() {
        let leaf = |eq: bool| NodeEqView { base_equal: eq, children: vec![] };
        let a = NodeWithChildren { children: vec![Some(leaf(true)), None] };
        let b = NodeWithChildren { children: vec![Some(leaf(true)), None] };
        let c = NodeWithChildren { children: vec![Some(leaf(true)), Some(leaf(true))] };
        let d = NodeWithChildren { children: vec![Some(leaf(false)), None] };
        assert!(is_node_equal(&a, &b, true));
        assert!(!is_node_equal(&a, &c, true));
        assert!(!is_node_equal(&d, &a, true));
        assert!(!is_node_equal(&a, &b, false));
    }

    struct InsertSeams {
        retained: Option<ObjectHandle>,
        dec: Vec<ObjectHandle>,
    }

    impl NodeInsertSeams for InsertSeams {
        fn insert_child(&mut self, _n: ObjectHandle, _c: ObjectHandle) -> Option<ObjectHandle> {
            self.retained
        }
        fn dec_ref_count(&mut self, object: ObjectHandle) {
            self.dec.push(object);
        }
    }

    #[test]
    fn insert_child_decrements_retained() {
        let mut seams = InsertSeams { retained: Some(9), dec: vec![] };
        insert_child_into_node(&mut seams, 1, 2);
        assert_eq!(seams.dec, vec![9]);
    }
}
