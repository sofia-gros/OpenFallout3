//! 遅延生成・参照問い合わせ・形状境界計算の下書き群 (台帳 G025 行
//! 178〜204)。根拠は各行のトレース。生成・確保はシームに分離し、
//! 条件・順序・算術を写す。

/// VA 0090e3a0 の Init 要素: buffer = 0、count = 0、
/// capacity = 0x8000_0000、unk00 = 0、unk04 = 0、type = 2、
/// a と b をゼロ化する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DataE3a0 {
    pub buffer: u64,
    pub count: i32,
    pub capacity: u32,
    pub unk00: i32,
    pub unk04: i32,
    pub ty: i32,
    pub a: [f32; 4],
    pub b: [f32; 4],
}

impl DataE3a0 {
    /// Init 本体。
    pub fn init(&mut self) {
        self.buffer = 0;
        self.count = 0;
        self.capacity = 0x8000_0000;
        self.unk00 = 0;
        self.unk04 = 0;
        self.ty = 2;
        self.a = [0.0; 4];
        self.b = [0.0; 4];
    }
}

/// VA 0090e3a0 本体: data が無ければ Allocate シーム → Init →
/// data へ格納し、active なら登録シームを呼び、*made = 1。
/// data があれば *made = 0。どちらも data を返す。
/// allocate は配置計算済みの識別子を返すシーム (配置の算術は
/// va_0090e3a0_align_offset を参照)。
pub fn va_0090e3a0_get_or_create(
    data: &mut Option<DataE3a0>,
    active: bool,
    allocate: impl Fn() -> DataE3a0,
    register: impl Fn(&DataE3a0),
    made: &mut u8,
) {
    if data.is_none() {
        let mut value = allocate();
        value.init();
        *data = Some(value);
        if active {
            register(data.as_ref().unwrap());
        }
        *made = 1;
        return;
    }
    *made = 0;
}

/// VA 0090e3a0 の Allocate の配置算術: offset = 16 - (raw & 15)、
/// 配置先 = raw + offset、先行バイトへ offset を書く。
/// raw は確保シームの返したアドレス。
pub fn va_0090e3a0_align_offset(raw: usize) -> (usize, usize) {
    let mut offset: usize = 16;
    let low = (raw as u32 & 15) as usize;
    offset -= low;
    (raw + offset, offset)
}

/// VA 0090e570: ロック → 生成シーム → 初期化 (object, argument)
/// シーム → ロック解放 → object を返す。009017a0 と同型だが
/// 初期化先が異なる別アドレス。
pub fn va_0090e570_create<T>(
    argument: u32,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    init: impl Fn(&mut T, u32),
) -> T {
    lock();
    let mut object = create();
    init(&mut object, argument);
    unlock();
    object
}

/// VA 0090ead0: 0090e570 と同じ生成パターン (初期化が Attach)。
pub fn va_0090ead0_create<T>(
    argument: u32,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    attach: impl Fn(&mut T, u32),
) -> T {
    va_0090e570_create(argument, lock, unlock, create, attach)
}

/// VA 009112e0: 0090e570 と同じ生成パターン (対象型が異なる)。
pub fn va_009112e0_create<T>(
    argument: u32,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    attach: impl Fn(&mut T, u32),
) -> T {
    va_0090e570_create(argument, lock, unlock, create, attach)
}

/// VA 009124e0 用の生成パターンも同型 (hk_describe_build で使用)。
pub fn va_009124e0_create<T>(
    argument: u32,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    attach: impl Fn(&mut T, u32),
) -> T {
    va_0090e570_create(argument, lock, unlock, create, attach)
}

/// VA 0090ea20: 表引きシームで v を取り、v があれば
/// v->scale *= second->scale し、その後に必ず後処理シーム
/// (first, second) を呼ぶ。scale の乗算は v がある場合のみ。
pub fn va_0090ea20_apply(
    found_scale: Option<f32>,
    second_scale: f32,
    apply_scale: impl Fn(f32),
    after: impl Fn(),
) {
    if let Some(s) = found_scale {
        apply_scale(s * second_scale);
    }
    after();
}

/// VA 0090eb60: unk0C が 0 なら 8 バイト確保シームで item を作り、
/// 成功すれば item->unk00 = 0、item->unk04 = 0x00f7a690 を格納する
/// (失敗したら item = 0)。unk0C = item とし、unk08 が非 0 なら
/// 登録シーム (item) を呼び *created = true、そうでなければ
/// *created = false。最後に unk0C を返す。
pub fn va_0090eb60_get_or_create(
    unk0c: &mut u64,
    unk08: u32,
    allocate: impl Fn() -> Option<u64>,
    set_fields: impl Fn(u64, i32, u32),
    register: impl Fn(u64),
    created: &mut bool,
) -> u64 {
    if *unk0c == 0 {
        let item = match allocate() {
            Some(p) => {
                set_fields(p, 0, 0x00f7_a690);
                p
            }
            None => 0,
        };
        *unk0c = item;
        if unk08 != 0 {
            register(item);
            *created = true;
        } else {
            *created = false;
        }
    }
    *unk0c
}

/// VA 0090ee80: a2->body があり、その desc があり、body->unk08 が
/// 非 0 で desc->type == 0x1a なら、desc->shape があればローカル
/// {unk10 = 1.0, unk14 = -1, unk20 = -1, unk40 = 0} を作って
/// shape の Query シームを呼び、その述語シームが真なら
/// ハンドラシーム (a2, local) を呼ぶ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QueryLocal {
    pub unk10: f32,
    pub unk14: i32,
    pub unk20: i32,
    pub unk40: i32,
}

/// VA 0090ee80 本体。body は (unk08, desc) 、desc は (type, shape)。
pub fn va_0090ee80_query(
    body: Option<(i32, Option<(i32, Option<u64>)>)>,
    query: impl Fn(u64, &mut QueryLocal) -> bool,
    handle: impl Fn(&QueryLocal),
) {
    if let Some((unk08, desc)) = body {
        if let Some((ty, shape)) = desc {
            if unk08 != 0 && ty == 0x1a {
                if let Some(s) = shape {
                    let mut local = QueryLocal { unk10: 1.0, unk14: -1, unk20: -1, unk40: 0 };
                    if query(s, &mut local) {
                        handle(&local);
                    }
                }
            }
        }
    }
}

/// VA 0090ef10: コマンド {value, source} を組み立て、src の
/// index 番目のスロットからノードを取り (ノードが無ければ inner
/// は 0)、inner->object の Act シームへコマンドを渡した結果を返す。
/// inner が 0 の場合は正典でも成立しないため、モデルでは
/// Act を呼ばず 0 を返す形にせず、呼び出し側シームで受ける。
pub fn va_0090ef10_act(
    value: i32,
    node_inner_object: Option<u64>,
    act: impl Fn(u64, i32) -> i32,
) -> i32 {
    match node_inner_object {
        Some(obj) => act(obj, value),
        None => 0,
    }
}

/// VA 0090efc0 (HELD・ACC-CONSTRET): 0x16 を返す定数関数。
/// 正典本体が 1 命令で完全に決まるため下書きに含める (STATUS 参照)。
pub fn va_0090efc0_const() -> i32 {
    0x16
}

/// VA 0090f0a0: 新しい Product を作って返す (生成シーム)。
pub fn va_0090f0a0_create<T>(create: impl Fn() -> T) -> T {
    create()
}

/// setAll3 要素: x = y = z = r、w = 0.0。
pub fn set_all3(r: f32) -> [f32; 4] {
    [r, r, r, 0.0]
}

/// mul4 要素: 成分ごとの乗算。
pub fn mul4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

/// setMin4 要素: 成分ごとの小さい方 (a < b ? a : b)。
pub fn set_min4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        if a[0] < b[0] { a[0] } else { b[0] },
        if a[1] < b[1] { a[1] } else { b[1] },
        if a[2] < b[2] { a[2] } else { b[2] },
        if a[3] < b[3] { a[3] } else { b[3] },
    ]
}

/// setMax4 要素: 成分ごとの大きい方 (a > b ? a : b)。
pub fn set_max4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        if a[0] > b[0] { a[0] } else { b[0] },
        if a[1] > b[1] { a[1] } else { b[1] },
        if a[2] > b[2] { a[2] } else { b[2] },
        if a[3] > b[3] { a[3] } else { b[3] },
    ]
}

/// VA 0090f290: 形状境界の再計算。変換をコピー (シーム側) し、
/// m_radius = m_scale.x とし、AABB を min = +FLT_MAX 相当
/// (3.40282e38)、max = その負数で初期化して、全頂点を
/// scale 倍 → 変換 (シーム) の順に通し min/max を更新する。
/// 変換シームは (頂点) → 変換後頂点。
pub fn va_0090f290_bounds(
    vertices: &[[f32; 4]],
    scale: [f32; 4],
    transform_point: impl Fn([f32; 4]) -> [f32; 4],
) -> ([f32; 4], [f32; 4], f32) {
    let radius = scale[0];
    let mut min = set_all3(3.40282e38);
    let mut max = set_all3(-3.40282e38);
    for v in vertices.iter() {
        let local = [v[0], v[1], v[2], v[3]];
        let scaled = mul4(local, scale);
        let world = transform_point(scaled);
        min = set_min4(min, world);
        max = set_max4(max, world);
    }
    (min, max, radius)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn e3a0_create_and_reuse() {
        let mut data: Option<DataE3a0> = None;
        let mut made = 0u8;
        let reg = RefCell::new(0);
        va_0090e3a0_get_or_create(
            &mut data,
            true,
            || DataE3a0 { buffer: 9, count: 9, capacity: 9, unk00: 9, unk04: 9, ty: 9, a: [9.0; 4], b: [9.0; 4] },
            |_| *reg.borrow_mut() += 1,
            &mut made,
        );
        assert_eq!(made, 1);
        let d = data.unwrap();
        assert_eq!(d.buffer, 0);
        assert_eq!(d.capacity, 0x8000_0000);
        assert_eq!(d.ty, 2);
        assert_eq!(d.a, [0.0; 4]);
        assert_eq!(*reg.borrow(), 1);
        let mut made2 = 9u8;
        va_0090e3a0_get_or_create(&mut data, true, || unreachable!(), |_| {}, &mut made2);
        assert_eq!(made2, 0);
    }

    #[test]
    fn e3a0_align() {
        assert_eq!(va_0090e3a0_align_offset(0x1000), (0x1010, 16));
        assert_eq!(va_0090e3a0_align_offset(0x1003), (0x1010, 13));
        assert_eq!(va_0090e3a0_align_offset(0x100f), (0x1010, 1));
    }

    #[test]
    fn eb60_paths() {
        let mut unk0c = 0u64;
        let mut created = false;
        let fields = RefCell::new(Vec::new());
        let r = va_0090eb60_get_or_create(
            &mut unk0c,
            1,
            || Some(77),
            |p, a, b| fields.borrow_mut().push((p, a, b)),
            |_| {},
            &mut created,
        );
        assert_eq!(r, 77);
        assert!(created);
        assert_eq!(*fields.borrow(), vec![(77, 0, 0x00f7_a690)]);
        // 既にある場合は何もしない。
        let mut created2 = true;
        let r2 = va_0090eb60_get_or_create(&mut unk0c, 0, || None, |_, _, _| {}, |_| {}, &mut created2);
        assert_eq!(r2, 77);
        // 確保失敗: item = 0、unk08 = 0 なら created = false。
        let mut unk0c2 = 0u64;
        let mut created3 = true;
        let r3 = va_0090eb60_get_or_create(&mut unk0c2, 0, || None, |_, _, _| {}, |_| {}, &mut created3);
        assert_eq!(r3, 0);
        assert!(!created3);
    }

    #[test]
    fn ee80_gates() {
        let log = RefCell::new(Vec::new());
        va_0090ee80_query(Some((1, Some((0x1a, Some(5))))), |_, _| true, |_| log.borrow_mut().push("h"));
        assert_eq!(*log.borrow(), vec!["h"]);
        va_0090ee80_query(Some((1, Some((0x19, Some(5))))), |_, _| true, |_| log.borrow_mut().push("x"));
        va_0090ee80_query(Some((0, Some((0x1a, Some(5))))), |_, _| true, |_| log.borrow_mut().push("x"));
        va_0090ee80_query(Some((1, Some((0x1a, None)))), |_, _| true, |_| log.borrow_mut().push("x"));
        va_0090ee80_query(None, |_, _| true, |_| log.borrow_mut().push("x"));
        assert_eq!(log.borrow().len(), 1);
    }

    #[test]
    fn ef10_and_const() {
        assert_eq!(va_0090ef10_act(3, Some(9), |obj, v| obj as i32 + v), 12);
        assert_eq!(va_0090efc0_const(), 0x16);
    }

    #[test]
    fn ea20_scale_only_when_found() {
        let log = RefCell::new(Vec::new());
        va_0090ea20_apply(Some(2.0), 3.0, |s| log.borrow_mut().push(s), || log.borrow_mut().push(-1.0));
        assert_eq!(*log.borrow(), vec![6.0, -1.0]);
        let log2 = RefCell::new(Vec::new());
        va_0090ea20_apply(None, 3.0, |s| log2.borrow_mut().push(s), || log2.borrow_mut().push(-1.0));
        assert_eq!(*log2.borrow(), vec![-1.0]);
    }

    #[test]
    fn f290_bounds() {
        let verts = [[1.0, 2.0, 3.0, 0.0], [-1.0, -2.0, -3.0, 0.0]];
        let (min, max, radius) = va_0090f290_bounds(&verts, [2.0, 2.0, 2.0, 1.0], |p| p);
        assert_eq!(radius, 2.0);
        assert_eq!(min, [-2.0, -4.0, -6.0, 0.0]);
        assert_eq!(max, [2.0, 4.0, 6.0, 0.0]);
        // 頂点が無ければ初期値のまま (w は setAll3 で 0)。
        let (min, max, _) = va_0090f290_bounds(&[], [1.0; 4], |p| p);
        assert_eq!(min, [3.40282e38, 3.40282e38, 3.40282e38, 0.0]);
        assert_eq!(max, [-3.40282e38, -3.40282e38, -3.40282e38, 0.0]);
    }

    #[test]
    fn min_max4() {
        assert_eq!(set_min4([1.0, 5.0, 3.0, 0.0], [2.0, 4.0, 3.0, 1.0]), [1.0, 4.0, 3.0, 0.0]);
        assert_eq!(set_max4([1.0, 5.0, 3.0, 0.0], [2.0, 4.0, 3.0, 1.0]), [2.0, 5.0, 3.0, 1.0]);
    }
}
