//! B133 下書きパートB: オブジェクトメソッド群（前半）。
//! テスト期待値は実装前に原典トレースだけから導出した。

/// 005acdb0: 先頭バイトに 1、+8 に引数を書く。
pub struct FlagValue5acdb0 { pub flag: u8, pub value: i32 }
impl FlagValue5acdb0 {
    pub fn set_5acdb0(&mut self, a: i32) { self.flag = 1; self.value = a; }
}

/// 005abd40: コンストラクタは f0,f8,fc,f4 の順に 0 を書く。
#[derive(Default, PartialEq, Debug)]
pub struct Quad5abd40 { pub f0: i32, pub f4: i32, pub f8: i32, pub fc: i32 }
impl Quad5abd40 {
    pub fn new_5abd40() -> Self { Self { f0: 0, f8: 0, fc: 0, f4: 0 } }
}

/// 005acd40: type が 0xff か 1 なら 0、それ以外は value。
pub struct TypedValue5acd40 { pub ty: u8, pub value: i32 }
impl TypedValue5acd40 {
    pub fn get_5acd40(&self) -> i32 {
        if self.ty == 0xff || self.ty == 1 { return 0; }
        self.value
    }
}

/// 005ad740: unk0 == 1 のときだけ unk4 = value。
pub struct Gate5ad740 { pub gate: u8, pub value: i32 }
impl Gate5ad740 {
    pub fn set_5ad740(&mut self, value: i32) { if self.gate == 1 { self.value = value; } }
}

/// 005ad730: unk00 == 0 のときだけ unk04 = a。
pub struct GateInv5ad730 { pub gate: i8, pub value: i32 }
impl GateInv5ad730 {
    pub fn set_5ad730(&mut self, a: i32) { if self.gate == 0 { self.value = a; } }
}

/// 005acd60: unk0 が 0xff か 1 なら何もせず、それ以外は unk4 = value。
pub struct GateSet5acd60 { pub ty: u8, pub value: i32 }
impl GateSet5acd60 {
    pub fn set_5acd60(&mut self, value: i32) {
        if self.ty == 0xff || self.ty == 1 { return; }
        self.value = value;
    }
}

/// 005acd90: unk0 = 0、unk8 = a。
pub struct Pair5acd90 { pub flag: u8, pub value: i32 }
impl Pair5acd90 {
    pub fn set_5acd90(&mut self, a: i32) { self.flag = 0; self.value = a; }
}

/// 005accd0: unk00=0xff、unk04=0、unk08=0 を書いて 0 を返す。
pub struct Triple5accd0 { pub a: u8, pub b: i32, pub c: i32 }
impl Triple5accd0 {
    pub fn reset_5accd0(&mut self) -> i32 { self.a = 0xff; self.b = 0; self.c = 0; 0 }
}

/// 005acc50: unk00=3、unk04=0、unk08=0 を書く（self 相当を返す）。
pub struct Triple3_5acc50 { pub a: u8, pub b: i32, pub c: i32 }
impl Triple3_5acc50 {
    pub fn init_5acc50(&mut self) { self.a = 3; self.b = 0; self.c = 0; }
}

/// 005aaac0: unk8=0.0、unk0=0xdfea58、unk4=0 の順に書く。
pub struct VtblFloat5aaac0 { pub tag: i32, pub n: i32, pub f: f32 }
impl VtblFloat5aaac0 {
    pub fn init_5aaac0(&mut self) { self.f = 0.0; self.tag = 0x00df_ea58; self.n = 0; }
}

/// 005aadc0: 先頭 int に 0xdfea88、バイト4=1、バイト5=0。
pub struct VtblBytes5aadc0 { pub tag: i32, pub b4: u8, pub b5: u8 }
impl VtblBytes5aadc0 {
    pub fn init_5aadc0(&mut self) { self.tag = 0x00df_ea88; self.b4 = 1; self.b5 = 0; }
}

/// 005aaae0: unk08=a2、vtable=0xdfea58、unk04=0 の順に書く。
pub struct FollowData5aaae0 { pub tag: i32, pub n: i32, pub f: f32 }
impl FollowData5aaae0 {
    pub fn init_5aaae0(&mut self, a2: f32) { self.f = a2; self.tag = 0x00df_ea58; self.n = 0; }
}

/// 005abc60: old=unk04、r = (old != a) ? old : 0、unk04=r、r を返す。
pub struct Toggle5abc60 { pub a: i32, pub value: i32 }
impl Toggle5abc60 {
    pub fn apply_5abc60(&mut self, a: i32) -> i32 {
        let old = self.value;
        let r = if old != a { old } else { 0 };
        self.value = r;
        r
    }
}

/// 005ad560: unk04 をバイトスワップして格納し、その値を返す。
pub struct Swap5ad560 { pub a: i32, pub b: u32 }
impl Swap5ad560 {
    pub fn swap_5ad560(&mut self) -> u32 { self.b = self.b.swap_bytes(); self.b }
}

/// 005acc30: unk4 と unk8 をそれぞれバイトスワップする。
pub struct Swap2_5acc30 { pub a: i32, pub b: u32, pub c: u32 }
impl Swap2_5acc30 {
    pub fn swap_5acc30(&mut self) { self.b = self.b.swap_bytes(); self.c = self.c.swap_bytes(); }
}

/// 005ada50: 既定 9、kind <= 1 か kind == 2 なら 13。
pub struct Kind5ada50 { pub kind: u8 }
impl Kind5ada50 {
    pub fn value_5ada50(&self) -> i32 {
        let mut result = 9;
        if self.kind <= 1 || self.kind == 2 { result = 13; }
        result
    }
}

/// 005b37f0: 配列の先頭 3 要素をサブシームへ渡す。
pub struct Sub3_5b37f0 { pub handle: i32 }
impl Sub3_5b37f0 {
    pub fn call_5b37f0(&self, a1: &[f32; 3], sub: impl Fn(f32, f32, f32) -> i8) -> i8 {
        sub(a1[0], a1[1], a1[2])
    }
}

/// 005ae140: callee(a, b, &b, 0) の結果を返す。
pub fn worker_5ae140(a: i32, b: i32, callee: impl Fn(i32, i32, i32, i32) -> i32) -> i32 {
    callee(a, b, b, 0)
}

/// 005bf000: callee != -1 のとき true。
pub fn check_5bf000(a2: &[f32], a3: i32, callee: impl Fn(&[f32], i32) -> i16) -> bool {
    callee(a2, a3) != -1
}

/// 005ae450: 28 バイトを memmove する。
pub fn copy28_5ae450(dst: &mut [u8; 28], src: &[u8; 28]) {
    dst.copy_from_slice(src);
}

/// 005ae470: memcmp が非 0（相違）のとき true を返す。
pub fn key_differs_5ae470(a: &[u8; 28], b: &[u8; 28]) -> bool {
    a != b
}

/// 005bce30: 両フィールドが等しければ 1、そうでなければ 0。
pub struct Value5bce30 { pub a: u32, pub b: u16 }
impl Value5bce30 {
    pub fn eq_5bce30(&self, other: &Self) -> i32 {
        if self.a == other.a && self.b == other.b { 1 } else { 0 }
    }
}

/// 005b3dd0: unk1c != 0 かつ unk18 != 0 のとき真（u8）。
pub struct Flags5b3dd0 { pub f18: i32, pub f1c: i32 }
impl Flags5b3dd0 {
    pub fn any_5b3dd0(&self) -> u8 { (self.f1c != 0 && self.f18 != 0) as u8 }
}

/// 005aa800: コンストラクタは unk04=0、unk08=200。
#[derive(PartialEq, Debug)]
pub struct EscortData5aa800 { pub a: i32, pub b: i32 }
impl EscortData5aa800 {
    pub fn new_5aa800() -> Self { Self { a: 0, b: 200 } }
}

/// 005ad570: コンストラクタ初期化リスト state0=-1,state1=-1,state2=0,state3=-1,value=0。
#[derive(PartialEq, Debug)]
pub struct Header5ad570 { pub s0: i8, pub s1: i8, pub s2: i8, pub s3: i8, pub value: i32 }
impl Header5ad570 {
    pub fn new_5ad570() -> Self { Self { s0: -1, s1: -1, s2: 0, s3: -1, value: 0 } }
}

/// 005b0020: x=y=z=w=0.0 を書く。
#[derive(PartialEq, Debug, Default)]
pub struct Vec4_5b0020 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Vec4_5b0020 {
    pub fn zero_5b0020(&mut self) { self.x = 0.0; self.y = 0.0; self.z = 0.0; self.w = 0.0; }
}

/// 005a67e0: kind が 2..=5 か 26 のとき true。
pub struct KindRange5a67e0 { pub kind: i32 }
impl KindRange5a67e0 {
    pub fn test_5a67e0(&self) -> bool {
        if self.kind >= 2 && (self.kind <= 5 || self.kind == 26) { return true; }
        false
    }
}

/// 005a6340: unk20 != 2 なら 0x100、それ以外は unk28[2]。
pub struct Mode5a6340 { pub mode: u8, pub table: [i32; 3] }
impl Mode5a6340 {
    pub fn get_5a6340(&self) -> i32 {
        if self.mode != 2 { return 0x100; }
        self.table[2]
    }
}

/// 005af3c0: delta += value、value = delta、value > limit なら false、それ以外 true。
pub struct Accum5af3c0 { pub limit: f32, pub value: f32 }
impl Accum5af3c0 {
    pub fn add_5af3c0(&mut self, delta: f32) -> bool {
        let delta = delta + self.value;
        self.value = delta;
        if self.value > self.limit { return false; }
        true
    }
}

/// 005adb60: unk00 <= 1 のとき unk04 = resolve(unk04)。
pub struct Resolve5adb60 { pub mode: u8, pub id: u32 }
impl Resolve5adb60 {
    pub fn resolve_5adb60(&mut self, resolve: impl Fn(u32) -> u32) {
        if self.mode <= 1 { self.id = resolve(self.id); }
    }
}

/// 005adc50: mode <= 1 のとき value = id != 0 ? resolve(id) : 0。
pub struct ResolvedMode5adc50 { pub mode: u8, pub id: u32, pub value: usize }
impl ResolvedMode5adc50 {
    pub fn resolve_5adc50(&mut self, resolve: impl Fn(u32) -> usize) {
        if self.mode <= 1 {
            self.value = if self.id != 0 { resolve(self.id) } else { 0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t_gates() {
        let mut g = Gate5ad740 { gate: 1, value: 0 };
        g.set_5ad740(9); assert_eq!(g.value, 9);
        let mut g2 = Gate5ad740 { gate: 0, value: 3 };
        g2.set_5ad740(9); assert_eq!(g2.value, 3);
        let mut t = TypedValue5acd40 { ty: 1, value: 7 };
        assert_eq!(t.get_5acd40(), 0);
        t.ty = 2; assert_eq!(t.get_5acd40(), 7);
    }
    #[test]
    fn t_toggle() {
        let mut t = Toggle5abc60 { a: 0, value: 5 };
        assert_eq!(t.apply_5abc60(5), 0);
        let mut t2 = Toggle5abc60 { a: 0, value: 5 };
        assert_eq!(t2.apply_5abc60(6), 5);
    }
    #[test]
    fn t_swap() {
        let mut s = Swap5ad560 { a: 0, b: 0x11223344 };
        assert_eq!(s.swap_5ad560(), 0x44332211);
    }
    #[test]
    fn t_kind() {
        assert_eq!(Kind5ada50 { kind: 2 }.value_5ada50(), 13);
        assert_eq!(Kind5ada50 { kind: 3 }.value_5ada50(), 9);
        assert!(KindRange5a67e0 { kind: 26 }.test_5a67e0());
        assert!(!KindRange5a67e0 { kind: 6 }.test_5a67e0());
    }
    #[test]
    fn t_accum() {
        let mut a = Accum5af3c0 { limit: 10.0, value: 4.0 };
        assert!(a.add_5af3c0(5.0));
        assert!(!a.add_5af3c0(2.0));
    }
    #[test]
    fn t_ctors() {
        assert_eq!(EscortData5aa800::new_5aa800(), EscortData5aa800 { a: 0, b: 200 });
        assert_eq!(Header5ad570::new_5ad570().s2, 0);
        assert_eq!(Quad5abd40::new_5abd40(), Quad5abd40::default());
    }
    #[test]
    fn t_mode() {
        assert_eq!(Mode5a6340 { mode: 1, table: [0, 0, 77] }.get_5a6340(), 0x100);
        assert_eq!(Mode5a6340 { mode: 2, table: [0, 0, 77] }.get_5a6340(), 77);
    }
    #[test]
    fn t_key() {
        let a = [1u8; 28]; let mut b = [1u8; 28];
        assert!(!key_differs_5ae470(&a, &b));
        b[0] = 2; assert!(key_differs_5ae470(&a, &b));
    }
    #[test]
    fn t_resolve() {
        let mut r = ResolvedMode5adc50 { mode: 0, id: 0, value: 99 };
        r.resolve_5adc50(|_| 5); assert_eq!(r.value, 0);
        let mut r2 = ResolvedMode5adc50 { mode: 2, id: 3, value: 99 };
        r2.resolve_5adc50(|_| 5); assert_eq!(r2.value, 99);
    }
}
