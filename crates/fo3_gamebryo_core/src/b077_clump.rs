//! コード選択・フィールド複製・ビットパネルの下書き群。
use std::collections::BTreeMap;

/// コード選択の入力フラグ群。
#[derive(Clone, Copy, Debug, Default)]
pub struct CodeSelectFlags {
    /// 全体有効フラグ (0なら何も返さない)。
    pub global_enabled: bool,
    /// バージョン値 (保持値と違うと保持側を更新)。
    pub version_value: i32,
    /// 引数側の真偽フラグ。
    pub arg_flag: bool,
    /// 分岐用の保持値 m7e。
    pub m7e: i32,
    /// m60。
    pub m60: i32,
    /// m61。
    pub m61: i32,
    /// m63。
    pub m63: bool,
    /// m80。
    pub m80: bool,
    /// m81。
    pub m81: bool,
    /// m83。
    pub m83: i32,
    /// m130。
    pub m130: i32,
    /// 外部フラグ (分岐で参照)。
    pub external_flag: bool,
}

/// (m80, m81, m63) から8通り表を引く補助。
fn pick(table: [[i32; 2]; 4], m80: bool, m81: bool, m63: bool) -> i32 {
    let idx = (m80 as usize) * 2 + (m81 as usize);
    table[idx][m63 as usize]
}

/// コード選択の中核ツリー (保持ターゲットの値が0のときだけ評価される部分)。
pub fn select_code(f: &CodeSelectFlags) -> i32 {
    if f.m7e != 0 {
        return 0x2bd;
    }
    if f.arg_flag {
        if f.m60 != 0 {
            if f.external_flag {
                pick(
                    [[0x2aa, 0x2a6], [0x2a8, 0x2a4], [0x2a9, 0x2a5], [0x2a7, 0x2a3]],
                    f.m80, f.m81, f.m63,
                )
            } else {
                pick(
                    [[0x2a2, 0x29e], [0x2a0, 0x29c], [0x2a1, 0x29d], [0x29f, 0x29b]],
                    f.m80, f.m81, f.m63,
                )
            }
        } else if f.m61 != 0 {
            if f.m80 { 0x23f } else { 0x240 }
        } else if f.external_flag {
            pick(
                [[0x2cb, 0x2c3], [0x2cd, 0x2c5], [0x2cc, 0x2c4], [0x2ca, 0x2c2]],
                f.m80, f.m81, f.m63,
            )
        } else {
            pick(
                [[0x2c9, 0x2bf], [0x2c7, 0x2c1], [0x2c8, 0x2c0], [0x2c6, 0x2be]],
                f.m80, f.m81, f.m63,
            )
        }
    } else if f.m60 != 0 {
        if f.external_flag {
            pick(
                [[0x297, 0x293], [0x299, 0x295], [0x298, 0x294], [0x296, 0x292]],
                f.m80, f.m81, f.m63,
            )
        } else {
            pick(
                [[0x28f, 0x28b], [0x291, 0x28d], [0x290, 0x28c], [0x28e, 0x28a]],
                f.m80, f.m81, f.m63,
            )
        }
    } else if f.m61 != 0 {
        if f.m80 { 0x23f } else { 0x240 }
    } else if f.external_flag {
        pick(
            [[0x2b9, 0x2b1], [0x2bb, 0x2b3], [0x2ba, 0x2b2], [0x2b8, 0x2b0]],
            f.m80, f.m81, f.m63,
        )
    } else {
        pick(
            [[0x2b7, 0x2ad], [0x2b5, 0x2af], [0x2b6, 0x2ae], [0x2b4, 0x2ac]],
            f.m80, f.m81, f.m63,
        )
    }
}

/// コード選択の全体: バージョン同期→リセット呼び出し→必要ならコード発行。
/// 発行はシームへ (対象, コード, 1,0,0,0,0,0) の形で記録される。
/// 戻り値: 保持ターゲットが有る場合は真。
pub fn run_code_selection(
    f: &mut CodeSelectFlags,
    stored_version: &mut i32,
    target_field: Option<&mut i32>,
    arg_id: i32,
    reset_call: impl FnOnce(i32),
    mut emit: impl FnMut(i32, i32),
    aux_pair: impl FnOnce() -> (i32, i32),
) -> bool {
    if !f.global_enabled {
        return false;
    }
    let Some(field) = target_field else { return false };
    if *stored_version != f.version_value {
        *field = 0;
        *stored_version = f.version_value;
    }
    reset_call(-1);
    if *field == 0 {
        let code = select_code(f);
        emit(arg_id, code);
        if f.m60 == 0 && f.m61 == 0 {
            let (w0, w1) = aux_pair();
            emit(w0, w1);
        }
        if f.m83 != 0 && f.m130 != 0 {
            let extra = if f.m60 != 0 {
                if f.arg_flag { 0x2ab } else { 0x29a }
            } else if f.arg_flag {
                0x2ce
            } else {
                0x2bc
            };
            emit(arg_id, extra);
        }
    }
    true
}

/// フィールド複製の対象 (名前付き語の集合＋参照フィールド＋リスト)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldBlock {
    /// 通常フィールド (名前→値)。
    pub values: BTreeMap<&'static str, i32>,
    /// 参照フィールド (名前→参照先)。
    pub refs: BTreeMap<&'static str, usize>,
    /// リスト要素 (データ参照、0は空)。
    pub list: Vec<usize>,
}

/// 通常コピーの順序 (トレース記載順)。
pub const PLAIN_COPY_ORDER: &[&str] = &[
    "f061", "f062", "f063", "f064", "f068", "f06c", "f070", "f07d", "f07c", "f07f", "f080",
    "f081", "f088", "f08c", "f090", "f094", "f098", "f09c", "f0a0", "f0a4", "f0a8", "f0ac",
    "f0b0", "f0b4", "f0b8", "f0bc", "f0c0", "f0c4", "f0c8", "f0cc", "f0d0", "f0d4", "f0d8",
    "f0dc", "f0e0", "f0e4", "f0e8", "f0ec", "f0f0", "f0f4", "f0f8", "f0fc", "f100", "f104",
    "f108", "f10c", "f110", "f114", "f118", "f124", "f11c", "f120", "f074", "f078", "f082",
];

/// フィールド複製: 基底コピー→参照f148→通常群→参照4つ→通常2つ→リスト再構築。
pub fn copy_field_block(
    src: &FieldBlock,
    dst: &mut FieldBlock,
    base_copy: impl FnOnce(&mut FieldBlock),
    assign_ref: impl Fn(&mut FieldBlock, &'static str, usize),
    append_copy: impl Fn(&mut Vec<usize>, usize),
) {
    base_copy(dst);
    assign_ref(dst, "f148", src.refs.get("f148").copied().unwrap_or(0));
    for name in PLAIN_COPY_ORDER {
        if let Some(v) = src.values.get(name) {
            dst.values.insert(name, *v);
        }
    }
    for name in ["f13c", "f140", "f138", "f144"] {
        assign_ref(dst, name, src.refs.get(name).copied().unwrap_or(0));
    }
    for name in ["f084", "f083"] {
        if let Some(v) = src.values.get(name) {
            dst.values.insert(name, *v);
        }
    }
    dst.list.clear();
    let mut appended = Vec::new();
    for &data in &src.list {
        if data != 0 {
            append_copy(&mut appended, data);
        }
    }
    dst.list = appended;
}

/// パネルノード (オフセット8の真偽を持つ)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanelNode {
    /// 現在の表示フラグ。
    pub field08: bool,
}

/// 1枚のパネルへマスクを適用する: マスクが0でなければ11組のノードを走査し、
/// フラグが立っているノードだけへ「ビットが0かどうか」を書き込む。最後に更新シーム。
pub fn apply_panel_mask(mask: u32, nodes: &mut [Option<&mut PanelNode>], refresh: impl FnOnce()) {
    if mask == 0 {
        return;
    }
    // 走査ポインタは先頭の次の要素から始まり、[-1]と[0]で組を作る = 組 (0,1),(2,3),…
    let mut bit_idx: u32 = 2;
    for rem in 0..11usize {
        let first = rem * 2;
        if let Some(Some(node)) = nodes.get_mut(first) {
            if node.field08 {
                node.field08 = (mask & (1u32 << (bit_idx - 1))) == 0;
            }
        }
        if let Some(Some(node)) = nodes.get_mut(first + 1) {
            if node.field08 {
                node.field08 = (mask & (1u32 << bit_idx)) == 0;
            }
        }
        bit_idx += 2;
    }
    refresh();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags() -> CodeSelectFlags {
        CodeSelectFlags { global_enabled: true, ..Default::default() }
    }
    #[test]
    fn code_tree_samples() {
        let mut f = flags();
        f.m7e = 3;
        assert_eq!(select_code(&f), 0x2bd);
        let mut f = flags();
        f.arg_flag = true;
        f.m60 = 1;
        f.external_flag = true;
        assert_eq!(select_code(&f), 0x2aa); // m80=0,m81=0,m63=false
        f.m63 = true;
        assert_eq!(select_code(&f), 0x2a6);
        f.m80 = true;
        f.m81 = true;
        assert_eq!(select_code(&f), 0x2a3);
        let mut g = flags();
        g.m61 = 1;
        assert_eq!(select_code(&g), 0x240);
        g.m80 = true;
        assert_eq!(select_code(&g), 0x23f);
        let mut h = flags();
        assert_eq!(select_code(&h), 0x2b7);
        h.m63 = true;
        assert_eq!(select_code(&h), 0x2ad);
    }
    #[test]
    fn run_selection_flow() {
        let mut f = flags();
        f.version_value = 9;
        let mut stored = 0;
        let mut field = 5;
        let emitted = std::cell::RefCell::new(Vec::new());
        let ok = run_code_selection(
            &mut f,
            &mut stored,
            Some(&mut field),
            77,
            |_| {},
            |a, c| emitted.borrow_mut().push((a, c)),
            || (1, 2),
        );
        assert!(ok);
        assert_eq!(stored, 9);
        // fieldは0へ戻され、コードと補助ペアが発行される
        assert_eq!(emitted.borrow()[0], (77, 0x2b7));
        assert_eq!(emitted.borrow()[1], (1, 2));
        let mut f2 = flags();
        f2.global_enabled = false;
        let mut s2 = 0;
        assert!(!run_code_selection(&mut f2, &mut s2, None, 0, |_| {}, |_, _| {}, || (0, 0)));
    }
    #[test]
    fn field_copy() {
        let mut src = FieldBlock::default();
        src.values.insert("f061", 11);
        src.values.insert("f083", 12);
        src.refs.insert("f148", 55);
        src.list = vec![0, 7, 8];
        let mut dst = FieldBlock::default();
        dst.list = vec![99];
        copy_field_block(&src, &mut dst, |_| {}, |d, n, v| {
            d.refs.insert(n, v);
        }, |v, data| v.push(data * 10));
        assert_eq!(dst.values.get("f061"), Some(&11));
        assert_eq!(dst.refs.get("f148"), Some(&55));
        assert_eq!(dst.list, vec![70, 80]);
    }
    #[test]
    fn panel_mask() {
        let mut n0 = PanelNode { field08: true };
        let mut n1 = PanelNode { field08: true };
        let mut nodes: Vec<Option<&mut PanelNode>> = vec![Some(&mut n0), Some(&mut n1)];
        apply_panel_mask(0b100, &mut nodes, || {});
        // bit_idx=2: nodes[0] は bit1(=2) で判定 → mask&2==0 → true
        // nodes[1] は bit2(=4) で判定 → mask&4!=0 → false
        assert!(nodes[0].as_ref().unwrap().field08);
        assert!(!nodes[1].as_ref().unwrap().field08);
    }
}
