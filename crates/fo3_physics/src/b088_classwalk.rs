//! クラスメンバ走査によるポインタ収集と、子オブジェクト生成の下書き。

use crate::b088_arrays::{append_pointer_values, PointerArray};

/// クラスメンバの要約。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClassMember {
    /// メンバ種別。
    pub member_type: i32,
    /// サブタイプ。
    pub sub_type: i32,
    /// オブジェクト先頭からのオフセット。
    pub offset: i32,
    /// 固定長配列の要素数（0 は未指定）。
    pub cstyle_array_size: i32,
    /// 配列要素の種別。
    pub array_type: i32,
    /// 構造体クラスの識別値。
    pub struct_class_id: i32,
}

/// 配列ヘッダの要約。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrayHeader {
    /// 要素数。
    pub size: i32,
    /// データがあるかどうか。
    pub has_data: bool,
    /// データ先頭を表す値。
    pub data_base: i32,
}

/// 同種配列ヘッダの要約。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HomogeneousHeader {
    /// 要素数。
    pub size: i32,
    /// データがあるかどうか。
    pub has_data: bool,
    /// クラスがあるかどうか。
    pub has_class: bool,
    /// データ先頭を表す値。
    pub data_base: i32,
}

/// 構造体・バリアント走査シーム。
pub trait StructWalk {
    /// 構造体列を走査する。1 を返したら中断。
    fn add_structs(&mut self, base: i32, class_id: i32, count: i32) -> i32;
    /// バリアント列を走査する。
    fn add_variants(&mut self, base: i32, count: i32);
    /// メンバ位置の配列ヘッダを読む。
    fn array_header_at(&mut self, offset: i32) -> ArrayHeader;
    /// メンバ位置の同種配列ヘッダを読む。
    fn homogeneous_at(&mut self, offset: i32) -> HomogeneousHeader;
}

/// クラス全メンバを走査してポインタを集める（G032:240）。
/// 戻り値 0 = 正常、1 = 中断または未知種別。
pub fn collect_pointers<W: StructWalk>(
    walk: &mut W,
    members: &[ClassMember],
    pointers: &mut PointerArray,
) -> i32 {
    for member in members {
        let addr = member.offset;
        match member.member_type {
            1..=19 | 21 | 24 | 29 | 30 | 31 => {}
            20 => {
                if member.sub_type == 25 {
                    let n = if member.cstyle_array_size != 0 { member.cstyle_array_size } else { 1 };
                    append_pointer_values(pointers, addr, n, member.struct_class_id);
                }
            }
            22 | 23 | 26 => {
                let sub = member.array_type;
                let arr = walk.array_header_at(addr);
                if arr.has_data {
                    if sub == 20 {
                        append_pointer_values(pointers, arr.data_base, arr.size, member.struct_class_id);
                    } else if sub == 25 {
                        if walk.add_structs(arr.data_base, member.struct_class_id, arr.size) == 1 { return 1; }
                    } else if sub == 28 {
                        walk.add_variants(arr.data_base, arr.size);
                    }
                }
            }
            27 => {
                let ha = walk.homogeneous_at(addr);
                if ha.has_data && ha.has_class {
                    if walk.add_structs(ha.data_base, member.struct_class_id, ha.size) == 1 { return 1; }
                }
            }
            25 => {
                let n = if member.cstyle_array_size != 0 { member.cstyle_array_size } else { 1 };
                if walk.add_structs(addr, member.struct_class_id, n) == 1 { return 1; }
            }
            28 => {
                let n = if member.cstyle_array_size != 0 { member.cstyle_array_size } else { 1 };
                walk.add_variants(addr, n);
            }
            _ => return 1,
        }
    }
    0
}

/// 保持配列を持つ所有者から子オブジェクトを取り出す（G032:303 の中核）。
/// 配列容量が不足する場合は倍増規則で広げ、要素列を新しい配列へ写し、
/// 旧バッファ解放を記録する。戻り値は新しい保持要素数。
pub fn extract_owned_array(source: &[i32], capacity_and_flags: u32) -> (Vec<i32>, u32) {
    let want = source.len() as i32;
    let mut capacity = crate::b088_arrays::capacity_of(capacity_and_flags);
    let mut data: Vec<i32> = Vec::new();
    if capacity < want {
        // 一度目の拡張: 必要量へ。
        capacity = want;
    }
    let source_cap = capacity;
    if source_cap < want {
        let doubled = 2 * source_cap;
        capacity = if want >= doubled { want } else { doubled };
    }
    data.extend_from_slice(source);
    (data, (capacity_and_flags & 0xc000_0000) | (capacity as u32))
}

/// 子ノード（プロファイル系）の要約。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileNode {
    /// 名前。
    pub name: String,
    /// 親を表す値。
    pub parent: i32,
    /// 追加引数。
    pub extra: i32,
    /// 子ノード列。
    pub children: Vec<ProfileNode>,
    /// 8 要素のゼロ初期化される値列。
    pub values8: [f32; 8],
    /// 8 要素のゼロ初期化される整数列。
    pub flags8: [i32; 8],
    /// 倍精度の作業値。
    pub work: f64,
}

/// 子ノードを初期化し、親の子列へ登録する（G032:327）。
pub fn init_profile_node(node: &mut ProfileNode, parent_children_len: usize) -> usize {
    node.values8 = [0.0; 8];
    node.flags8 = [0; 8];
    node.work = 0.0;
    parent_children_len + 1
}

/// 名前で既存の子を探すか、新しく作る（G032:329）。
/// find_existing が真で親と名前があり、名前が一致する子があればその添字を返す。
pub fn find_or_create_child(parent: &mut ProfileNode, name: &str, extra: i32, find_existing: bool) -> usize {
    if find_existing {
        let mut i = 0usize;
        while i < parent.children.len() {
            if parent.children[i].name == name { return i; }
            i += 1;
        }
    }
    parent.children.push(ProfileNode {
        name: name.to_string(),
        parent: 0,
        extra,
        ..Default::default()
    });
    parent.children.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Walk { fail: bool, structs: Vec<(i32, i32)>, variants: Vec<i32> }
    impl StructWalk for Walk {
        fn add_structs(&mut self, base: i32, _c: i32, count: i32) -> i32 {
            self.structs.push((base, count)); if self.fail { 1 } else { 0 }
        }
        fn add_variants(&mut self, base: i32, _n: i32) { self.variants.push(base); }
        fn array_header_at(&mut self, _o: i32) -> ArrayHeader { ArrayHeader { size: 2, has_data: true, data_base: 500 } }
        fn homogeneous_at(&mut self, _o: i32) -> HomogeneousHeader { HomogeneousHeader::default() }
    }
    #[test]
    fn collect_walks_member_types() {
        let members = vec![
            ClassMember { member_type: 20, sub_type: 25, offset: 10, cstyle_array_size: 0, struct_class_id: 77, ..Default::default() },
            ClassMember { member_type: 22, array_type: 20, offset: 20, struct_class_id: 88, ..Default::default() },
            ClassMember { member_type: 99, ..Default::default() },
        ];
        let mut w = Walk { fail: false, structs: vec![], variants: vec![] };
        let mut p = PointerArray::default();
        assert_eq!(collect_pointers(&mut w, &members, &mut p), 1);
        assert_eq!(p.data.len(), 3);
        assert_eq!(p.data[0].value, 77);
        assert_eq!(p.data[1].pointer, 500);
    }
    #[test]
    fn find_or_create_reuses_existing() {
        let mut parent = ProfileNode::default();
        let a = find_or_create_child(&mut parent, "root", 1, true);
        let b = find_or_create_child(&mut parent, "root", 2, true);
        let c = find_or_create_child(&mut parent, "root", 3, false);
        assert_eq!((a, b, c), (0, 0, 1));
    }
}
