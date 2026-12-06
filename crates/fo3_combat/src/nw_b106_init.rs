//! B106: アクター初期化 (台帳 G018, VA 00703c20 / 0070c750)。
//! 初期化は代入列が本体のため、フィールド構造体へ原典の順序で
//! 代入する。生成・登録などの副作用はシームで分離する。
//! テストの期待値は台帳トレースだけから先に決めた。

/// VA 00703c20 で初期化されるフィールド群 (抜粋ではなく全代入対象)。
#[derive(Clone, Debug, Default)]
pub struct ActorInitFields {
    pub flags008: u32,
    pub has_process: bool,
    pub f108: f32,
    pub i114: i32,
    pub i0fc: i32,
    pub i100: i32,
    pub f0b0: f32,
    pub i10c: i32,
    pub f14c: f32,
    pub i0ac: i32,
    pub i0b4: i32,
    pub i0bc: i32,
    pub b119: u8,
    pub b118: u8,
    pub i0b8: i32,
    pub p068: usize,
    pub p13c: usize,
    pub b11a: u8,
    pub i140: i32,
    pub i150: i32,
    pub f06c: f64,
    pub i110: i32,
    pub i164: i32,
    pub f160: f32,
    pub pos154: (f32, f32, f32),
    pub f0c0: f32,
    pub b168: u8,
    pub b169: u8,
    pub i104: u32,
    pub i0f8: i32,
    pub b141: u8,
    pub i0a4: i32,
    pub has_obj0a8: bool,
    pub f16c: f32,
    pub f170: f32,
    pub f174: f32,
    pub f178: f32,
    pub f17c: f32,
    pub i180: i32,
    pub f148: f32,
    pub i144: i32,
    pub b0e5: u8,
    pub b139: u8,
    pub b13a: u8,
    pub b076: u8,
    pub b0e4: u8,
    pub i194: i32,
    pub i198: i32,
    pub b181: u8,
    pub b11b: u8,
    pub i11c: i32,
    pub i120: i32,
    pub i124: i32,
    pub i19c: i32,
    pub b182: u8,
    pub i188: i32,
    pub b151: u8,
    pub i18c: i32,
    pub b138: u8,
}

/// VA 00703c20 のシーム群。
pub struct InitSeams<'a> {
    /// プレイヤー登録分岐の判定 (原典 FUN_00724400)。
    pub registered: bool,
    /// 乱数の生値 (原典 rng->FUN_0086c4b0(-1) の戻り値。
    /// 2.3283064365386963e-10 = 2^-32 を掛けて使う)。
    pub rng_unit: f64,
    /// 乱数範囲の下限/上限 (原典 DAT_0107addc / DAT_0107adf4)。
    pub lo: f64,
    pub hi: f64,
    /// v215 判定 (偽なら v135 を呼ぶ)。
    pub v215: bool,
    pub ops: &'a mut Vec<&'static str>,
}

/// VA 00703c20: アクター初期化本体。
pub fn actor_init(f: &mut ActorInitFields, arg: bool, s: &mut InitSeams) {
    f.flags008 |= 0x200000;
    f.has_process = true;
    s.ops.push("new_process");
    if arg {
        if s.registered {
            s.ops.push("register_a");
        } else {
            s.ops.push("register_b");
        }
    }
    f.f108 = -1.0;
    f.i114 = 0;
    f.i0fc = 0;
    f.i100 = 0;
    f.f0b0 = 0.0;
    f.i10c = 0;
    f.f14c = 0.0;
    f.i0ac = 8;
    f.i0b4 = 1;
    f.i0bc = 0;
    f.b119 = 0;
    f.b118 = 0;
    f.i0b8 = 0;
    f.p068 = 0;
    f.p13c = 0;
    f.b11a = 1;
    f.i140 = 0;
    f.i150 = 1;
    f.f06c = s.lo + (s.hi - s.lo) * s.rng_unit * 2.3283064365386963e-10;
    f.i110 = 0;
    f.i164 = 0;
    f.f160 = 0.0;
    f.pos154 = (0.0, 0.0, 0.0);
    f.f0c0 = 0.0;
    f.b168 = 0;
    f.b169 = 1;
    f.i104 = 0xff;
    s.ops.push("v304");
    f.i0f8 = 0;
    if !s.v215 {
        s.ops.push("v135");
    }
    f.b141 = 0;
    f.i0a4 = 0;
    f.has_obj0a8 = true;
    s.ops.push("new_obj917");
    f.f16c = -1.0;
    f.f170 = -1.0;
    f.f174 = -1.0;
    f.f178 = -1.0;
    f.f17c = -1.0;
    f.i180 = 0;
    s.ops.push("v240");
    s.ops.push("init_721970");
    f.f148 = 0.0;
    f.i144 = 0;
    f.b0e5 = 0;
    s.ops.push("modifiers_init");
    f.b139 = 0;
    f.b13a = 0;
    f.b076 = 0;
    f.b0e4 = 0;
    f.i194 = 0;
    f.i198 = 0;
    f.b181 = 0;
    f.b11b = 0;
    f.i11c = 0;
    f.i120 = 0;
    f.i124 = 0;
    f.i19c = 0;
    f.b182 = 0;
    f.i188 = 0;
    f.b151 = 1;
    f.i18c = 0;
    f.b138 = 0;
}

/// VA 0070c750: コンストラクタ。00703c20 を呼ぶだけの行。
pub fn actor_construct(arg: i32, init: &mut dyn FnMut(bool)) {
    init(arg != 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_defaults() {
        let mut f = ActorInitFields::default();
        let mut ops = vec![];
        let mut s = InitSeams { registered: false, rng_unit: 0.0, lo: 10.0, hi: 20.0, v215: true, ops: &mut ops };
        actor_init(&mut f, false, &mut s);
        assert_eq!(f.flags008, 0x200000);
        assert!(f.has_process);
        assert_eq!(f.f108, -1.0);
        assert_eq!(f.i0ac, 8);
        assert_eq!(f.i0b4, 1);
        assert_eq!(f.b11a, 1);
        assert_eq!(f.i150, 1);
        assert_eq!(f.b169, 1);
        assert_eq!(f.i104, 0xff);
        assert_eq!(f.f06c, 10.0);
        assert_eq!(f.f16c, -1.0);
        assert_eq!(f.b151, 1);
        assert_eq!(ops, vec!["new_process", "v304", "new_obj917", "v240", "init_721970", "modifiers_init"]);
    }

    #[test]
    fn init_arg_and_rng() {
        let mut f = ActorInitFields::default();
        let mut ops = vec![];
        // rng_unit は原典では 32bit 乱数を 2^-32 倍した値が入る前の
        // 生の乱数として扱われるため、ここでは 2^32 を渡して
        // f06c = lo + (hi-lo) * 1.0 になることを確認する。
        let mut s = InitSeams { registered: true, rng_unit: 4294967296.0, lo: 0.0, hi: 4.0, v215: false, ops: &mut ops };
        actor_init(&mut f, true, &mut s);
        assert!((f.f06c - 4.0).abs() < 1e-9);
        assert_eq!(ops[1], "register_a");
        assert!(ops.contains(&"v135"));
    }

    #[test]
    fn construct_forwards() {
        let mut got = None;
        actor_construct(1, &mut |a| got = Some(a));
        assert_eq!(got, Some(true));
        actor_construct(0, &mut |a| got = Some(a));
        assert_eq!(got, Some(false));
    }
}
