//! 生成・構築系の下書き。確保失敗（null）を Option でモデル化し、
//! 確保サイズと初期化シーム呼び出しの順序を再現する。

/// 確保シーム: サイズを受け取り、成功すれば true を返す。
pub type AllocSeam<'a> = dyn FnMut(usize) -> bool + 'a;

/// 衝突オブジェクト構築（ledger-G345:225）:
/// vtable トークンを置き、点フィールドを 0 にして self を返す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollisionObject {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 点フィールド。
    pub point_b: i32,
}

impl CollisionObject {
    /// 構築する。
    pub fn construct(vtable_token: usize) -> Self {
        Self { vtable_token, point_b: 0 }
    }
}

/// LOD データ生成（ledger-G345:239）: 0x10 確保、初期化後に
/// vtable トークンを置き、オフセット 0xc を 0 にする。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LodData {
    /// vtable トークン。
    pub vtable_token: usize,
    /// オフセット 0xc。
    pub field_0c: i32,
}

/// 生成する。確保失敗なら None。
pub fn create_lod_data(alloc: &mut AllocSeam, vtable_token: usize) -> Option<LodData> {
    if !alloc(0x10) {
        return None;
    }
    let mut obj = LodData::default();
    obj.vtable_token = vtable_token;
    obj.field_0c = 0;
    Some(obj)
}

/// 生成オブジェクト（ledger-G345:242）: 0x34 確保、基底初期化シームの後、
/// vtable と各フィールドを順に書き、0x18 には -1 を書く。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnedObject {
    /// vtable トークン。
    pub vtable_token: usize,
    /// フィールド列（0x08..0x30、0x18 は -1）。
    pub fields: [i32; 10],
}

/// フィールド順: 08,0c,10,14,1c,20,24,28,30 を 0、18 を -1。
pub fn create_spawned_object(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut init_base: impl FnMut(),
) -> Option<SpawnedObject> {
    if !alloc(0x34) {
        return None;
    }
    init_base();
    Some(SpawnedObject {
        vtable_token,
        fields: [0, 0, 0, 0, -1, 0, 0, 0, 0, 0],
    })
}

/// 大きな生成オブジェクト（ledger-G345:246）: 0xd0 確保、構築シームの後、
/// vtable を置き 0xc4, 0xc8, 0xcc を 0 にする。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LargeSpawned {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 末尾 3 フィールド。
    pub tail: [i32; 3],
}

/// 生成する。
pub fn create_large_spawned(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut construct: impl FnMut(),
) -> Option<LargeSpawned> {
    if !alloc(0xd0) {
        return None;
    }
    construct();
    Some(LargeSpawned { vtable_token, tail: [0, 0, 0] })
}

/// 既定構築オブジェクト生成（ledger-G345:248）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefaultObject {
    /// 初期化済みか。
    pub initialized: bool,
}

/// 生成する（new 相当）。
pub fn create_default_object() -> DefaultObject {
    DefaultObject { initialized: true }
}

/// フェードノード生成（ledger-G345:250）: 0xc4 確保、初期化シームの後
/// vtable トークンを置く。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeNode {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 確保サイズ。
    pub size: usize,
}

/// 生成する。
pub fn create_fade_node(
    alloc: &mut AllocSeam,
    size: usize,
    vtable_token: usize,
    mut init: impl FnMut(),
) -> Option<FadeNode> {
    if !alloc(size) {
        return None;
    }
    init();
    Some(FadeNode { vtable_token, size })
}

/// バッファ保持体（ledger-G345:251）: サイズが非 0 なら確保シームで
/// バッファを用意し、カーソルを先頭へ、使用量を 0 にする。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteBuffer {
    /// サイズ。
    pub size: u32,
    /// バッファ（確保失敗・サイズ 0 では None）。
    pub buffer: Option<Vec<u8>>,
    /// カーソル位置。
    pub cursor: usize,
    /// 使用量。
    pub used: i32,
}

impl ByteBuffer {
    /// 構築する。
    pub fn new(size: u32, mut allocate: impl FnMut(u32) -> Option<Vec<u8>>) -> Self {
        let buffer = if size != 0 { allocate(size) } else { None };
        Self { size, buffer, cursor: 0, used: 0 }
    }
}

/// バッファ付き初期化（ledger-G345:256）:
/// 基底初期化シーム (length, a1, 0, a2, a3, a4, a5) を呼び、vtable を置き、
/// バッファ引数が非 0 ならそれを使い、そうでなければ確保して
/// `(~i) & 1` パターンを長さ分書く。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferBackedText {
    /// vtable トークン。
    pub vtable_token: usize,
    /// バッファ内容。
    pub buffer: Vec<u8>,
}

/// 初期化する。
pub fn init_with_buffer(
    length: i32,
    rest: [i32; 5],
    provided: Option<Vec<u8>>,
    vtable_token: usize,
    mut base_init: impl FnMut(i32, i32, i32, i32, i32, i32, i32),
    mut allocate: impl FnMut(u16) -> Vec<u8>,
) -> BufferBackedText {
    base_init(length, rest[0], 0, rest[1], rest[2], rest[3], rest[4]);
    let buffer = match provided {
        Some(b) => b,
        None => {
            let us_length = length as u16;
            let mut buf = allocate(us_length);
            for i in 0..us_length {
                buf[i as usize] = (!(i as i32) & 1) as u8;
            }
            buf
        }
    };
    BufferBackedText { vtable_token, buffer }
}

/// ペア保持体生成（ledger-G345:257）: 0x44 確保、初期化シームの後
/// vtable を置き末尾フィールドを 0 にする。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairHolder {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 末尾フィールド。
    pub tail: i32,
}

/// 生成する。
pub fn create_pair_holder(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut init: impl FnMut(),
) -> Option<PairHolder> {
    if !alloc(0x44) {
        return None;
    }
    init();
    Some(PairHolder { vtable_token, tail: 0 })
}

/// 引数からのフェードノード生成（ledger-G345:271）:
/// 引数オブジェクトが null、またはそのフィールド 0c が 0 なら null。
/// そうでなければ生成し、2 値を書き、サブ初期化シームと参照設定シームを呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FadeNodeArg {
    /// フィールド 0c。
    pub field_0c: i32,
}

/// 生成結果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreatedFadeNode {
    /// 値 A。
    pub value_a: i32,
    /// 値 B。
    pub value_b: i32,
}

/// 生成する。
pub fn create_fade_node_from_arg(
    value_a: i32,
    value_b: i32,
    arg: Option<&FadeNodeArg>,
    mut init_sub: impl FnMut(&FadeNodeArg),
    mut set_ref: impl FnMut(&FadeNodeArg),
) -> Option<CreatedFadeNode> {
    let arg = arg?;
    if arg.field_0c == 0 {
        return None;
    }
    let obj = CreatedFadeNode { value_a, value_b };
    init_sub(arg);
    set_ref(arg);
    Some(obj)
}

/// 追加データ生成（ledger-G345:284）: 0x1c 確保、補助初期化シームの後、
/// 0x18, vtable, 0x14, 0x10, 0x0c の順に 0.0 / トークンを書く。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtraDataFloats {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 浮動小数フィールド (0x0c, 0x10, 0x14, 0x18)。
    pub floats: [f32; 4],
}

/// 生成する。
pub fn create_extra_data(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut init_helper: impl FnMut(),
) -> Option<ExtraDataFloats> {
    if !alloc(0x1c) {
        return None;
    }
    init_helper();
    Some(ExtraDataFloats { vtable_token, floats: [0.0, 0.0, 0.0, 0.0] })
}

/// パーティクルメッシュ生成（ledger-G345:290）: 0xcc 確保、初期化シームの後
/// vtable を置きフラグへ 1 を書く。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParticleMeshes {
    /// vtable トークン。
    pub vtable_token: usize,
    /// フラグ。
    pub flag: i32,
}

/// 生成する。
pub fn create_particle_meshes(
    alloc: &mut AllocSeam,
    vtable_token: usize,
    mut init: impl FnMut(),
) -> Option<ParticleMeshes> {
    if !alloc(0xcc) {
        return None;
    }
    init();
    Some(ParticleMeshes { vtable_token, flag: 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alloc_failure_returns_none() {
        let mut fail = |_: usize| false;
        assert!(create_lod_data(&mut fail, 7).is_none());
        assert!(create_spawned_object(&mut fail, 7, || {}).is_none());
        assert!(crate::b091_factories2::create_alpha_accumulator(&mut fail, 7, || {}).is_none());
    }

    #[test]
    fn spawned_fields_literal() {
        let mut ok = |_: usize| true;
        let o = create_spawned_object(&mut ok, 42, || {}).unwrap();
        assert_eq!(o.vtable_token, 42);
        assert_eq!(o.fields, [0, 0, 0, 0, -1, 0, 0, 0, 0, 0]);
        let a = crate::b091_factories2::create_alpha_accumulator(&mut ok, 3, || {}).unwrap();
        assert_eq!(a.tail, [1, 0, 0]);
    }

    #[test]
    fn byte_buffer_zero_size() {
        let b = ByteBuffer::new(0, |_| panic!());
        assert!(b.buffer.is_none());
        let b2 = ByteBuffer::new(3, |n| Some(vec![0u8; n as usize]));
        assert_eq!(b2.buffer.unwrap().len(), 3);
    }

    #[test]
    fn buffer_pattern() {
        let t = init_with_buffer(4, [1, 2, 3, 4, 5], None, 9,
            |len, a1, zero, a2, a3, a4, a5| {
                assert_eq!((len, a1, zero, a2, a3, a4, a5), (4, 1, 0, 2, 3, 4, 5));
            },
            |n| vec![0u8; n as usize]);
        assert_eq!(t.buffer, vec![1, 0, 1, 0]);
        let t2 = init_with_buffer(4, [0; 5], Some(vec![8, 8]), 9, |_, _, _, _, _, _, _| {}, |n| vec![0u8; n as usize]);
        assert_eq!(t2.buffer, vec![8, 8]);
    }

    #[test]
    fn fade_from_arg_guards() {
        assert!(create_fade_node_from_arg(1, 2, None, |_| {}, |_| {}).is_none());
        let zero = FadeNodeArg { field_0c: 0 };
        assert!(create_fade_node_from_arg(1, 2, Some(&zero), |_| {}, |_| {}).is_none());
        let ok_arg = FadeNodeArg { field_0c: 5 };
        let calls = std::cell::Cell::new(0);
        let r = create_fade_node_from_arg(1, 2, Some(&ok_arg), |_| calls.set(calls.get() + 1), |_| calls.set(calls.get() + 10));
        assert_eq!(r, Some(CreatedFadeNode { value_a: 1, value_b: 2 }));
        assert_eq!(calls.get(), 11);
    }


}
