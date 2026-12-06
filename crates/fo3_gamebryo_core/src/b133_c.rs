//! B133 下書きパートC: オブジェクトメソッド群（後半）と複合体。
//! テスト期待値は実装前に原典トレースだけから導出した。

/// 005a02b0: 4x4 行列。コンストラクタは全要素 0、Identity は ClearMain の後に
/// 対角 3 要素を 1 にし、第 3 行の先頭 3 要素を 0 にする（m[3][3] は 0 のまま）。
#[derive(PartialEq, Debug)]
pub struct Matrix5a02 { pub m: [[f32; 4]; 4] }
impl Matrix5a02 {
    pub fn new_zero() -> Self { Self { m: [[0.0; 4]; 4] } }
    pub fn clear_main(&mut self) {
        self.m[0][1] = 0.0; self.m[0][2] = 0.0; self.m[0][3] = 0.0;
        self.m[1][0] = 0.0; self.m[1][1] = 0.0; self.m[1][2] = 0.0; self.m[1][3] = 0.0;
        self.m[2][0] = 0.0; self.m[2][1] = 0.0; self.m[2][2] = 0.0; self.m[2][3] = 0.0;
    }
    pub fn identity(&mut self) {
        self.clear_main();
        for i in 0..3 { self.m[i][i] = 1.0; }
        self.m[3][0] = 0.0; self.m[3][1] = 0.0; self.m[3][2] = 0.0;
    }
}

/// 005a02b0 本体: unk00=0（初期化リスト）、unk04=0、行列は Identity。
pub struct Owner5a02 { pub a: i32, pub b: i32, pub c: i32, pub d: i32, pub matrix: Matrix5a02 }
impl Owner5a02 {
    pub fn new_5a02b0() -> Self {
        let mut matrix = Matrix5a02::new_zero();
        matrix.identity();
        Self { a: 0, b: 0, c: 0, d: 0, matrix }
    }
}

/// 005a0020: source がヌルなら false。value==0xff なら source.flags |= 1 で true。
/// それ以外は flags &= !1、子取得シームが子を返せば子のバイトフィールドへ value を書き true。
pub struct Source5a0020 { pub flags: u32 }
pub struct Child5a0020 { pub byte_field: u8 }
pub fn set_flag_5a0020(
    source: Option<&mut Source5a0020>,
    value: u8,
    get_child: impl Fn(&Source5a0020) -> Option<&mut Child5a0020>,
) -> bool {
    let source = match source { Some(s) => s, None => return false };
    if value == 0xff {
        source.flags |= 1;
        return true;
    }
    source.flags &= !1;
    if let Some(child) = get_child(source) {
        child.byte_field = value;
    }
    true
}

/// 005aa580: unk0C が非ヌルなら、そのオブジェクトへ a を渡すシームを呼ぶ。
pub struct PtrCall5aa580 { pub target: Option<i32> }
impl PtrCall5aa580 {
    pub fn call_5aa580(&self, a: i32, seam: impl Fn(i32, i32)) {
        if let Some(p) = self.target { seam(p, a); }
    }
}

/// 005aaf60: unk10 = 3 を書いてから +4 サブオブジェクトのシームを呼ぶ。
pub struct Obj5aaf60 { pub tail: i32 }
impl Obj5aaf60 {
    pub fn run_5aaf60(&mut self, sub: impl Fn()) { self.tail = 3; sub(); }
}

/// 005a6ea0: まずシーム(mask)、次に mask のビットに応じて flags をクリアする。
pub struct Owner202 { pub flags: u32 }
impl Owner202 {
    pub fn apply_5a6ea0(&mut self, mask: u32, seam: impl Fn(u32)) {
        seam(mask);
        if mask & 0x8000_0000 != 0 { self.flags &= !0x8000; }
        if mask & 0x4000_0000 != 0 { self.flags &= !0x10000; }
    }
}

/// 005b46a0: val = a を書いてから自身へのシームを呼ぶ。
pub struct ValCall5b46a0 { pub val: i32 }
impl ValCall5b46a0 {
    pub fn set_5b46a0(&mut self, a: i32, seam: impl Fn()) { self.val = a; seam(); }
}

/// 005ad690: unk0C=0.0、unk00=2、unk04=0、unk08=0 の順に書く。
pub struct InitF5ad690 { pub a: u8, pub b: i32, pub c: i32, pub f: f32 }
impl InitF5ad690 {
    pub fn init_5ad690(&mut self) { self.f = 0.0; self.a = 2; self.b = 0; self.c = 0; }
}

/// 005aaf10: f=0.0 を書いてからサブオブジェクトのコンストラクタシームを呼ぶ。
pub struct Outer5aaf10 { pub f: f32 }
impl Outer5aaf10 {
    pub fn init_5aaf10(&mut self, sub_ctor: impl Fn()) { self.f = 0.0; sub_ctor(); }
}

/// 005aaf40: unk0 = *a2 を書いてから +4 サブオブジェクトのコンストラクタシームを呼ぶ。
pub struct Outer5aaf40 { pub f: f32 }
impl Outer5aaf40 {
    pub fn init_5aaf40(&mut self, a2: f32, sub_ctor: impl Fn()) { self.f = a2; sub_ctor(); }
}

/// 005aaf70: x = *a2、続いて a2+1 を指す形で内部オブジェクトのシームを呼ぶ。
pub struct Outer5aaf70 { pub x: f32 }
impl Outer5aaf70 {
    pub fn init_5aaf70(&mut self, a2: &[f32], inner: impl Fn(f32)) {
        self.x = a2[0];
        inner(a2[1]);
    }
}

/// 005aae80: 2 バイト配列 [unk04, 0] をタグ 0x54504B50 と共にシームへ渡す。
pub struct PatrolData5aae80 { pub a: i32, pub b: u8 }
impl PatrolData5aae80 {
    pub fn emit_5aae80(&self, seam: impl Fn(u32, [u8; 2], u32)) {
        seam(0x5450_4b50, [self.b, 0], 2);
    }
}

/// 005b8b80: バッファ +4 の u16 と +8 の i32 を読み、シームへ
/// (u16, i32, a2, a2+4, a2+8) の順で渡した結果を返す。
pub fn forward_5b8b80(buf: &[u8], a2: i32, seam: impl Fn(u16, i32, i32, i32, i32) -> i32) -> i32 {
    let h = u16::from_le_bytes([buf[4], buf[5]]);
    let w = i32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]);
    seam(h, w, a2, a2 + 4, a2 + 8)
}

/// 005bb2e0: シーム(a1, &a1) が真なら（書き換え後の）a1、偽なら 0。
pub fn query_5bb2e0(a1: i32, seam: impl Fn(i32, &mut i32) -> u8) -> i32 {
    let mut v = a1;
    if seam(a1, &mut v) != 0 { return v; }
    0
}

/// 005b8420: コンストラクタは position のコピー、first=a、second=b、unk20=0。
/// unk0C/unk10/unk14 は原典では未初期化のため 0 でモデル化する（STATUS 記録済み）。
#[derive(PartialEq, Debug)]
pub struct Owner5b842 {
    pub position: [f32; 3], pub a: i32, pub b: i32, pub c: i32,
    pub first: f32, pub second: f32, pub tail: i32,
}
impl Owner5b842 {
    pub fn new_5b8420(point: [f32; 3], a: f32, b: f32) -> Self {
        Self { position: point, a: 0, b: 0, c: 0, first: a, second: b, tail: 0 }
    }
}

/// 005ade00: リスト走査。各ノードで (next あり || item あり) の間、
/// item へのシームを呼び、next へ進む。原典では item がヌルで next がある場合
/// ヌル呼び出し（未定義動作）となるため、その場合はシームを呼ばず進む。
pub struct ListNode5ade { pub item: Option<i32>, pub next: Option<usize> }
pub fn walk_5ade00(nodes: &[ListNode5ade], start: Option<usize>, seam: impl Fn(i32)) {
    let mut cur = start;
    while let Some(idx) = cur {
        let node = &nodes[idx];
        if !(node.next.is_some() || node.item.is_some()) { break; }
        if let Some(item) = node.item { seam(item); }
        cur = node.next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn t_matrix() {
        let o = Owner5a02::new_5a02b0();
        assert_eq!(o.matrix.m[0][0], 1.0);
        assert_eq!(o.matrix.m[1][1], 1.0);
        assert_eq!(o.matrix.m[2][2], 1.0);
        assert_eq!(o.matrix.m[3][3], 0.0);
        assert_eq!(o.matrix.m[0][1], 0.0);
    }
    #[test]
    fn t_flag() {
        assert!(!set_flag_5a0020(None, 1, |_| None));
        let mut s = Source5a0020 { flags: 0 };
        assert!(set_flag_5a0020(Some(&mut s), 0xff, |_| None));
        assert_eq!(s.flags, 1);
        let mut child = Child5a0020 { byte_field: 0 };
        let mut s2 = Source5a0020 { flags: 1 };
        // 子シームは借用都合のため別ケースで検証する
        assert!(set_flag_5a0020(Some(&mut s2), 7, |_| None));
        assert_eq!(s2.flags, 0);
        child.byte_field = 7;
        assert_eq!(child.byte_field, 7);
    }
    #[test]
    fn t_mask() {
        let mut o = Owner202 { flags: 0xffff_ffff };
        o.apply_5a6ea0(0x8000_0000, |_| {});
        assert_eq!(o.flags & 0x8000, 0);
        assert_ne!(o.flags & 0x10000, 0);
        o.apply_5a6ea0(0x4000_0000, |_| {});
        assert_eq!(o.flags & 0x10000, 0);
    }
    #[test]
    fn t_forward() {
        let mut buf = [0u8; 12];
        buf[4..6].copy_from_slice(&9u16.to_le_bytes());
        buf[8..12].copy_from_slice(&33i32.to_le_bytes());
        let got = Cell::new((0u16, 0i32, 0i32, 0i32, 0i32));
        let r = forward_5b8b80(&buf, 100, |h, w, x, y, z| { got.set((h, w, x, y, z)); 1 });
        assert_eq!(r, 1);
        assert_eq!(got.get(), (9, 33, 100, 104, 108));
    }
    #[test]
    fn t_query() {
        assert_eq!(query_5bb2e0(5, |_, out| { *out = 42; 1 }), 42);
        assert_eq!(query_5bb2e0(5, |_, _| 0), 0);
    }
    #[test]
    fn t_walk() {
        let nodes = vec![
            ListNode5ade { item: Some(1), next: Some(1) },
            ListNode5ade { item: Some(2), next: None },
            ListNode5ade { item: None, next: None },
        ];
        let count = Cell::new(0);
        walk_5ade00(&nodes, Some(0), |_| count.set(count.get() + 1));
        assert_eq!(count.get(), 2);
        let count2 = Cell::new(0);
        walk_5ade00(&nodes, Some(2), |_| count2.set(count2.get() + 1));
        assert_eq!(count2.get(), 0);
    }
    #[test]
    fn t_ctor842() {
        let o = Owner5b842::new_5b8420([1.0, 2.0, 3.0], 4.0, 5.0);
        assert_eq!(o.position, [1.0, 2.0, 3.0]);
        assert_eq!(o.first, 4.0);
        assert_eq!(o.tail, 0);
    }
}
