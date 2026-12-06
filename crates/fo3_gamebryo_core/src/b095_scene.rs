//! シーングラフ・クローン・ハンドルまわり（台帳 G023 トレース準拠）。

/// VA 008c63f0 のクローン先オブジェクト表現。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CloneObj {
    pub flags: u32,
    pub unk10: u32,
    pub name: u32,
    pub block: [u8; 32],
    pub pointers: [Option<u32>; 3],
}

/// フラグのビット読み出し (flags >> bit) & 1。
pub fn get_bit(flags: u32, bit: u32) -> u32 {
    (flags >> bit) & 1
}

/// フラグのビット書き込み。
pub fn set_bit(flags: &mut u32, value: u32, bit: u32) {
    if value != 0 {
        *flags |= 1 << bit;
    } else {
        *flags &= !(1 << bit);
    }
}

/// フィールド読み出し: (flags & mask) >> pos。mask は呼び出し側で (幅から) 与える seam。
pub fn get_field(flags: u32, mask: u32, pos: u32) -> u32 {
    (flags & mask) >> pos
}

/// フィールド書き込み: flags = (flags & ~mask) | (value << pos)。
pub fn set_field(flags: &mut u32, value: u32, mask: u32, pos: u32) {
    *flags = (*flags & !mask) | (value << pos);
}

/// VA 008c63f0: オブジェクトクローン複写。
/// base clone seam の後、flags 複写、ビット1 と フィールド(mask 6, pos 1) の再導出、
/// unk10 複写、name を定数 seam 値へ、block 複写、3 ポインタを clone seam で深複写。
/// トレースの SetField(GetField(6,1),6,1) は mask=6/pos=1 として解釈する（行別表に注記）。
pub fn f_008c63f0(src: &CloneObj, dest: &mut CloneObj, empty_name: u32, clone_ptr: &mut dyn FnMut(u32) -> u32, base_clone: &mut dyn FnMut(&mut CloneObj)) {
    base_clone(dest);
    dest.flags = src.flags;
    let b = get_bit(src.flags, 1);
    set_bit(&mut dest.flags, b, 1);
    let f = get_field(src.flags, 6, 1);
    set_field(&mut dest.flags, f, 6, 1);
    dest.unk10 = src.unk10;
    dest.name = empty_name;
    dest.block = src.block;
    for i in 0..3 {
        if let Some(p) = src.pointers[i] {
            dest.pointers[i] = Some(clone_ptr(p));
        }
    }
}

/// VA 008da090: クローン複写（補間オブジェクト版）。
/// base clone seam、unk0c 複写、補間オブジェクトは clone-process マップにあれば再利用、
/// なければ Clone seam、attach seam へ渡す。
pub fn f_008da090(src_unk0c: u32, has_interp: bool, map_hit: Option<u32>, clone_seam: &mut dyn FnMut() -> u32, attach: &mut dyn FnMut(u32)) -> Option<u32> {
    let _ = src_unk0c;
    if has_interp {
        let clone = match map_hit {
            Some(c) => c,
            None => clone_seam(),
        };
        attach(clone);
        return Some(clone);
    }
    None
}

/// VA 008d3f70: 物理エンティティハンドルの割り当て。
/// raw>>16 があればそれ、なければ table[raw & 0x7f]、それも 0 ならカウンタを進めて使う
/// （0 に巻き戻ったら 0xa）。state にキャッシュし、通知した場合は true。
pub struct HandleState {
    pub handle10: u32,
    pub counter: u16,
    pub notified: Vec<u32>,
}
pub fn f_008d3f70(st: &mut HandleState, raw: u32, table: &[u32; 128]) -> bool {
    let mut notified = false;
    let mut answer = raw >> 16;
    if st.handle10 == 0 {
        if answer == 0 {
            let index = (raw & 0x7f) as usize;
            answer = table[index];
            if answer == 0 {
                let mut next = (st.counter as u32 + 1) & 0xffff;
                st.counter = next as u16;
                if next == 0 {
                    next = 0xa;
                    st.counter = next as u16;
                }
                answer = next;
            }
            notified = true;
        }
        st.handle10 = answer;
    } else {
        answer = st.handle10;
        notified = true;
    }
    if notified {
        st.notified.push(answer);
    }
    notified
}

/// VA 008da3b0: アタッチフラグの再帰マーキング。後方順に子をたどる。
pub struct MarkNode {
    pub attach_flags: Option<u32>,
    pub children: Vec<usize>,
}
pub fn f_008da3b0(nodes: &mut [MarkNode], idx: Option<usize>, flag: bool) {
    let Some(i) = idx else { return };
    if let Some(f) = nodes[i].attach_flags.as_mut() {
        *f |= 0x40;
    }
    if flag {
        let children = nodes[i].children.clone();
        let mut k = children.len();
        while k != 0 {
            k -= 1;
            f_008da3b0(nodes, Some(children[k]), true);
            if k == 0 {
                break;
            }
        }
    }
}

/// VA 008da450: 最初に見つかった結果を返す深さ優先探索。
/// ノード自身の結果 (extra の seam) があればそれ、なければ子を順に探す。
pub fn f_008da450(nodes: &[SearchNode], idx: Option<usize>) -> Option<u32> {
    let i = idx?;
    let result = nodes[i].own_result;
    if result.is_some() {
        return result;
    }
    for &c in &nodes[i].children {
        let r = f_008da450(nodes, Some(c));
        if r.is_some() {
            return r;
        }
    }
    None
}

/// VA 008da450 用ノード。
pub struct SearchNode {
    pub own_result: Option<u32>,
    pub children: Vec<usize>,
}

/// VA 008da4c0: 再帰シーンノード更新。controller が active か force なら更新し、
/// 子には force=true を伝える。finish は復路で呼ばれる（呼び出し順を log に残す）。
pub struct UpdateNode {
    pub controller_active: bool,
    pub children: Vec<usize>,
}
pub fn f_008da4c0(nodes: &[UpdateNode], idx: Option<usize>, mut force: bool, log: &mut Vec<String>) {
    let Some(i) = idx else { return };
    let active = nodes[i].controller_active;
    if active || force {
        log.push(format!("update:{i}"));
        force = true;
    }
    let children = nodes[i].children.clone();
    for c in children {
        f_008da4c0(nodes, Some(c), force, log);
    }
    log.push(format!("finish:{i}"));
}

/// VA 008da5d0: 値の前方順再帰伝播。変換 seam で得た body へ node の unk08 を書く。
pub struct PropNode {
    pub unk08: u32,
    pub converted_body: Option<usize>,
    pub children: Vec<usize>,
}
pub fn f_008da5d0(nodes: &[PropNode], idx: Option<usize>, bodies: &mut [u32]) {
    let Some(i) = idx else { return };
    if let Some(b) = nodes[i].converted_body {
        bodies[b] = nodes[i].unk08;
    }
    let children = nodes[i].children.clone();
    for c in children {
        f_008da5d0(nodes, Some(c), bodies);
    }
}

/// VA 008d9d50: TLS 状態ゲート付きノード更新の分岐判定。
/// 戻り値: 実行すべきアクション列 ("v0ac","v0a8","v0a4","clear40","child")。
pub fn f_008d9d50(tls_state: i32, flags0c: u32, test_b4: bool, has_child: bool) -> (Vec<&'static str>, u32) {
    let mut acts = vec![];
    let mut flags = flags0c;
    if tls_state != 3 {
        if (flags >> 6) & 1 != 0 {
            if tls_state != 2 {
                acts.push("v0ac");
                acts.push("v0a8");
                flags &= !0x40;
                acts.push("clear40");
                return (acts, flags);
            }
        } else if flags & 1 != 0 {
            if test_b4 {
                if tls_state != 2 {
                    acts.push("v0a8");
                    return (acts, flags);
                }
            } else if tls_state != 1 {
                acts.push("v0a4");
                return (acts, flags);
            }
        }
    }
    if has_child {
        acts.push("child");
    }
    (acts, flags)
}

/// VA 008dd390: 型付き子収集。root の値を first へ、型チェーンが一致する子の値を second へ。
pub fn f_008dd390(has_root: bool, root_value: u32, children: &[(bool, u32)], first: &mut Vec<u32>, second: &mut Vec<u32>) {
    if has_root {
        first.push(root_value);
        for (is_type, value) in children {
            if *is_type {
                second.push(*value);
            }
        }
    }
}

/// VA 008d3ee0 は phys_small に実装済み（ここでは再掲しない）。

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clone_obj() {
        let src = CloneObj { flags: 0b110, unk10: 77, name: 5, block: [3u8; 32], pointers: [Some(10), None, Some(30)] };
        let mut dest = CloneObj::default();
        f_008c63f0(&src, &mut dest, 999, &mut |p| p + 1000, &mut |_| {});
        assert_eq!(dest.flags, src.flags);
        assert_eq!(dest.name, 999);
        assert_eq!(dest.unk10, 77);
        assert_eq!(dest.pointers, [Some(1010), None, Some(1030)]);
    }
    #[test]
    fn handle_alloc() {
        let table = [0u32; 128];
        let mut st = HandleState { handle10: 0, counter: 0, notified: vec![] };
        assert!(f_008d3f70(&mut st, 0, &table));
        assert_eq!(st.handle10, 1);
        assert_eq!(st.notified, vec![1]);
        let mut st2 = HandleState { handle10: 0, counter: 0xffff, notified: vec![] };
        assert!(f_008d3f70(&mut st2, 0, &table));
        assert_eq!(st2.handle10, 0xa);
        // raw>>16 がある場合は通知しない (トレース: answer!=0 の分岐では notified は立たない)
        let mut st4 = HandleState { handle10: 0, counter: 0, notified: vec![] };
        let n = f_008d3f70(&mut st4, 0x30000, &table);
        assert!(!n);
        assert_eq!(st4.handle10, 3);
    }
    #[test]
    fn mark_reverse() {
        let mut nodes = vec![
            MarkNode { attach_flags: Some(0), children: vec![1, 2] },
            MarkNode { attach_flags: Some(0), children: vec![] },
            MarkNode { attach_flags: None, children: vec![] },
        ];
        f_008da3b0(&mut nodes, Some(0), true);
        assert_eq!(nodes[0].attach_flags, Some(0x40));
        assert_eq!(nodes[1].attach_flags, Some(0x40));
    }
    #[test]
    fn search_and_update() {
        let nodes = vec![
            SearchNode { own_result: None, children: vec![1, 2] },
            SearchNode { own_result: None, children: vec![] },
            SearchNode { own_result: Some(42), children: vec![] },
        ];
        assert_eq!(f_008da450(&nodes, Some(0)), Some(42));
        assert_eq!(f_008da450(&nodes, None), None);
        let un = vec![
            UpdateNode { controller_active: false, children: vec![1] },
            UpdateNode { controller_active: false, children: vec![] },
        ];
        let mut log = vec![];
        f_008da4c0(&un, Some(0), true, &mut log);
        assert_eq!(log, vec!["update:0", "update:1", "finish:1", "finish:0"]);
        let mut log2 = vec![];
        f_008da4c0(&un, Some(0), false, &mut log2);
        assert_eq!(log2, vec!["finish:1", "finish:0"]);
    }
    #[test]
    fn tls_gate() {
        let (a, f) = f_008d9d50(3, 0x40, false, true);
        assert_eq!(a, vec!["child"]);
        assert_eq!(f, 0x40);
        let (a2, f2) = f_008d9d50(0, 0x40, false, false);
        assert_eq!(a2, vec!["v0ac", "v0a8", "clear40"]);
        assert_eq!(f2, 0);
        let (a3, _) = f_008d9d50(0, 0x1, false, false);
        assert_eq!(a3, vec!["v0a4"]);
        let (a4, _) = f_008d9d50(0, 0x1, true, false);
        assert_eq!(a4, vec!["v0a8"]);
    }
    #[test]
    fn collect() {
        let mut first = vec![];
        let mut second = vec![];
        f_008dd390(true, 9, &[(true, 1), (false, 2), (true, 3)], &mut first, &mut second);
        assert_eq!(first, vec![9]);
        assert_eq!(second, vec![1, 3]);
    }
}
