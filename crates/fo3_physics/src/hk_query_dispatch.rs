//! 問い合わせ・委譲・形状の外接計算の下書き群 (台帳 G025 行 141〜183)。
//!
//! 根拠は各行のトレース。未モデル化の呼び出しはシームに分離し、
//! 条件・引数順序・算術 (平方根の精度を含む) をトレースどおりに写す。

/// VA 0090c2c0: 結果は false で始める。本体シームから collider を取り
/// (本体が無ければ 0)、collider があれば result = 判定シーム
/// (token08) とし、result を返す。0090ad80 と同型だが別アドレス。
pub fn va_0090c2c0_check(collider: Option<u64>, test: impl Fn(u64) -> bool) -> bool {
    let mut result = false;
    if let Some(c) = collider {
        result = test(c);
    }
    result
}

/// VA 0090c700: (tag != 0xff) + 1。tag はバイト。
pub fn va_0090c700_tag_level(tag: u8) -> i32 {
    ((tag != 0xff) as i32) + 1
}

/// VA 0090c730: +0xd0 の部分オブジェクトの Set(v) へ委譲する。
pub fn va_0090c730_set(v: f32, set: impl Fn(f32)) {
    set(v);
}

/// VA 0090c750 (HELD・SET-ARGSTORE): value = v の自明な格納。
/// 正典本体が 1 命令で完全に決まるため下書きに含める (STATUS 参照)。
pub fn va_0090c750_store(value: &mut f32, v: f32) {
    *value = v;
}

/// VA 0090c760 (HELD・SET-ARGSTORE): value = v の自明な格納。
/// 0090c750 とは別アドレスの別フィールド。
pub fn va_0090c760_store(value: &mut f32, v: f32) {
    *value = v;
}

/// VA 0090c770: +0xd0 のインターフェースの target(p) へ委譲する。
pub fn va_0090c770_target(p: u64, target: impl Fn(u64)) {
    target(p);
}

/// VA 0090c790: メンバの Dispatch(p) へ委譲する。
pub fn va_0090c790_dispatch(p: u64, dispatch: impl Fn(u64)) {
    dispatch(p);
}

/// AABB (min / max の 4 成分)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aabb {
    pub min: [f32; 4],
    pub max: [f32; 4],
}

/// VA 0090c830: 単位変換 (恒等) で形状の AABB を取り、extents に
/// 各成分の差を書き、中心差と半径を計算して m_radius へ格納する。
/// extents.w も差で書く。中心 c は (min + max) * 0.5 (x, y, z)。
/// d = c - m_center。r = sqrtf(ex*ex + ey*ey + ez*ez) は単精度、
/// l = sqrt((double) で計算) は倍精度で、m_radius = l + r * 0.5。
/// aabb は getAabb シームの結果として受ける。
pub fn va_0090c830_radius(aabb: &Aabb, center: [f32; 3], extents: &mut [f32; 4]) -> f32 {
    let ex = aabb.max[0] - aabb.min[0];
    extents[0] = ex;
    let ey = aabb.max[1] - aabb.min[1];
    extents[1] = ey;
    let ez = aabb.max[2] - aabb.min[2];
    extents[2] = ez;
    extents[3] = aabb.max[3] - aabb.min[3];
    let mut c = [
        aabb.min[0] + aabb.max[0],
        aabb.min[1] + aabb.max[1],
        aabb.min[2] + aabb.max[2],
    ];
    c[0] *= 0.5;
    c[1] *= 0.5;
    c[2] *= 0.5;
    let d = [c[0] - center[0], c[1] - center[1], c[2] - center[2]];
    let r = (ex * ex + ey * ey + ez * ez).sqrt();
    let half = r * 0.5;
    let l = ((d[0] as f64) * (d[0] as f64)
        + (d[1] as f64) * (d[1] as f64)
        + (d[2] as f64) * (d[2] as f64))
        .sqrt() as f32;
    l + half
}

/// VA 0090cbf0: キューがありアクティブなら {owner, a, b, c, 種別 4}
/// のコマンドをキューへ入れ、そうでなければ直接処理シームを呼ぶ。
pub fn va_0090cbf0_dispatch(
    queue_active: bool,
    a: bool,
    b: bool,
    c: bool,
    enqueue: impl Fn(bool, bool, bool, u8),
    direct: impl Fn(bool, bool, bool),
) {
    if queue_active {
        enqueue(a, b, c, 4);
    } else {
        direct(a, b, c);
    }
}

/// VA 0090cdf0: type が 6 か 7 なら val、そうでなければ 0。
pub fn va_0090cdf0_typed_value(ty: i32, val: i32) -> i32 {
    if ty == 6 || ty == 7 {
        val
    } else {
        0
    }
}

/// VA 0090ce10: 0090cdf0 と同型 (別アドレス・別オブジェクト)。
pub fn va_0090ce10_typed_value(ty: i32, val: i32) -> i32 {
    if ty == 6 || ty == 7 {
        val
    } else {
        0
    }
}

/// VA 0090cea0 / 0090cf80 (同型の別アドレス): マネージャがあり
/// アクティブなら (this, point) のイベントをキューへ入れ、そうで
/// なければ本体処理シーム → fallback 通知シームの順に呼ぶ。
pub fn va_0090cea0_notify(
    manager_active: bool,
    point: [f32; 3],
    enqueue: impl Fn([f32; 3]),
    body: impl Fn(),
    notify: impl Fn([f32; 3]),
) {
    if manager_active {
        enqueue(point);
    } else {
        body();
        notify(point);
    }
}

/// VA 0090cf80: 0090cea0 と同型の別アドレス版。
pub fn va_0090cf80_notify(
    manager_active: bool,
    point: [f32; 3],
    enqueue: impl Fn([f32; 3]),
    body: impl Fn(),
    notify: impl Fn([f32; 3]),
) {
    va_0090cea0_notify(manager_active, point, enqueue, body, notify)
}

/// VA 0090cf10: ワールドがありアクティブなら {種別 0x1a, obj,
/// pos = p の xyz} のコマンドをキューへ入れて戻り、そうでなければ
/// 本体処理シーム → sub の SetPos(p) の順に呼ぶ。
pub fn va_0090cf10_set_pos(
    world_active: bool,
    p: [f32; 3],
    enqueue: impl Fn(u8, [f32; 3]),
    body: impl Fn(),
    set_pos: impl Fn([f32; 3]),
) {
    if world_active {
        enqueue(0x1a, p);
        return;
    }
    body();
    set_pos(p);
}

/// VA 0090d680: +0xd0 の部分オブジェクトの Slot15(a) を呼び、
/// 続けて後処理シームを呼ぶ。
pub fn va_0090d680_slot(a: i32, slot15: impl Fn(i32), after: impl Fn()) {
    slot15(a);
    after();
}

/// VA 0090d6b0: ワールドが無いか非アクティブなら直接シーム
/// (position, rotation) を呼ぶ。そうでなければ {種別 0x17, owner,
/// data = 確保した 2 本の Vec4 (position, rotation の順)} の
/// コマンドをキューへ入れる。確保はシームで、書き込み順序を写す。
pub fn va_0090d6b0_set_transform(
    world_active: bool,
    position: [f32; 4],
    rotation: [f32; 4],
    direct: impl Fn([f32; 4], [f32; 4]),
    enqueue: impl Fn(u8, [[f32; 4]; 2]),
) {
    if !world_active {
        direct(position, rotation);
    } else {
        let mut data = [[0.0; 4]; 2];
        data[0] = position;
        data[1] = rotation;
        enqueue(0x17, data);
    }
}

/// VA 0090d750: ワールドがあり操作ロック中なら {body, [p, imp]}
/// の操作をキューへ入れて戻り、そうでなければ本体処理シーム →
/// モーションの applyPointImpulse(imp, p) の順に呼ぶ。
/// キュー用配列の格納順序は [0] = p、[1] = imp。
pub fn va_0090d750_impulse(
    world_locked: bool,
    imp: [f32; 4],
    p: [f32; 4],
    enqueue: impl Fn([[f32; 4]; 2]),
    body: impl Fn(),
    apply: impl Fn([f32; 4], [f32; 4]),
) {
    if world_locked {
        let mut arr = [[0.0; 4]; 2];
        arr[0] = p;
        arr[1] = imp;
        enqueue(arr);
        return;
    }
    body();
    apply(imp, p);
}

/// VA 0090d800: source (unk10) があれば type (unkd8) と source の
/// kind (unk0c) を読み、type が 7 でも 6 でもなく kind が 0xb か 9
/// なら source->vf14()->vf04() を呼ぶ。続けて (else でなく独立に)
/// kind が 8 なら unk10->unk10 の vf04、kind が 0xa なら
/// source->unk10 の vf04 を呼ぶ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ev90d800 {
    Vf14Vf04,
    Inner8Vf04,
    InnerAVf04,
}

/// VA 0090d800 本体。
pub fn va_0090d800_release(source: Option<(i32, i32)>, events: &mut Vec<Ev90d800>) {
    if let Some((ty, kind)) = source {
        if ty != 7 && ty != 6 && (kind == 0xb || kind == 9) {
            events.push(Ev90d800::Vf14Vf04);
        }
        if kind == 8 {
            events.push(Ev90d800::Inner8Vf04);
        } else if kind == 0xa {
            events.push(Ev90d800::InnerAVf04);
        }
    }
}

/// VA 0090d8d0: コンストラクタ。kind = 3 を格納する
/// (引数 a, b は本体で使われない)。
pub fn va_0090d8d0_kind() -> i32 {
    3
}

/// VA 0090d900: コンストラクタ。kind = 9 を格納する
/// (引数 a, b は本体で使われない)。
pub fn va_0090d900_kind() -> i32 {
    9
}

/// VA 0090da80: this があり body があれば、変換シームで一時変換を
/// 作って out へ変換適用シームで書き、out の xyz へ
/// t.m[12..14] * 6.999040126800537 を (float) で格納する。
/// 変換は 16 成分の配列で表し、スケール定数は倍精度リテラル。
pub fn va_0090da80_position(
    has_body: bool,
    make_transform: impl Fn() -> [f64; 16],
    apply_out: impl Fn(&[f64; 16]),
    out: &mut [f32; 3],
) {
    if has_body {
        let t = make_transform();
        apply_out(&t);
        out[0] = (t[12] * 6.999_040_126_800_537) as f32;
        out[1] = (t[13] * 6.999_040_126_800_537) as f32;
        out[2] = (t[14] * 6.999_040_126_800_537) as f32;
    }
}

/// VA 0090daf0: まず out の初期化シームを呼び、this があり body が
/// あれば変換シームで一時変換を作り、out の変換へコピーシームで移す。
pub fn va_0090daf0_transform(
    has_body: bool,
    init_out: impl Fn(),
    make_transform: impl Fn() -> [f64; 16],
    copy_to_out: impl Fn(&[f64; 16]),
) {
    init_out();
    if has_body {
        let t = make_transform();
        copy_to_out(&t);
    }
}

/// VA 0090e2f0: s があれば (s->unk20, s->unk00) で新オブジェクトを
/// 作るシーム → Add シーム → 初期化シーム → Remove(s) シームの順。
pub fn va_0090e2f0_replace(
    s: Option<(u64, u64)>,
    create: impl Fn(u64, u64) -> u64,
    add: impl Fn(u64),
    init: impl Fn(u64),
    remove: impl Fn(u64),
    s_id: u64,
) {
    if let Some((unk20, unk00)) = s {
        let o = create(unk20, unk00);
        add(o);
        init(o);
        remove(s_id);
    }
}

/// VA 0090e600: s が無ければ戻る。そうでなければ s の表引きシームで
/// 値を取り、(s->a4, 値) で新オブジェクトを作るシーム → AddThing →
/// 初期化 → Use(s) の順。
pub fn va_0090e600_replace(
    s: Option<(u64, u64)>,
    table_lookup: impl Fn(u64) -> u64,
    create: impl Fn(u64, u64) -> u64,
    add: impl Fn(u64),
    init: impl Fn(u64),
    use_: impl Fn(u64),
    s_id: u64,
) {
    let (key, a4) = match s {
        None => return,
        Some(v) => v,
    };
    let looked = table_lookup(key);
    let o = create(a4, looked);
    add(o);
    init(o);
    use_(s_id);
}

/// VA 0090e7c0: 形状のサポート関数。恒等変換で AABB を取り、
/// h = (max - min) * 0.5、c = (max + min) * 0.5 を計算し、
/// h の各成分の符号ビットを dir の符号ビットで xor し、
/// h = c + h として dir との内積を返す。
/// aabb は getAabb シームの結果として受ける。
pub fn va_0090e7c0_support(aabb: &Aabb, dir: [f32; 3]) -> f32 {
    let mut h = [
        aabb.max[0] - aabb.min[0],
        aabb.max[1] - aabb.min[1],
        aabb.max[2] - aabb.min[2],
    ];
    h[0] *= 0.5;
    h[1] *= 0.5;
    h[2] *= 0.5;
    let mut c = [
        aabb.max[0] + aabb.min[0],
        aabb.max[1] + aabb.min[1],
        aabb.max[2] + aabb.min[2],
    ];
    c[0] *= 0.5;
    c[1] *= 0.5;
    c[2] *= 0.5;
    for i in 0..3 {
        h[i] = f32::from_bits(h[i].to_bits() ^ (dir[i].to_bits() & 0x8000_0000));
    }
    h[0] = c[0] + h[0];
    h[1] = c[1] + h[1];
    h[2] = c[2] + h[2];
    dir[0] * h[0] + dir[1] * h[1] + dir[2] * h[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn tag_and_typed() {
        assert_eq!(va_0090c700_tag_level(0xff), 1);
        assert_eq!(va_0090c700_tag_level(0x00), 2);
        assert_eq!(va_0090cdf0_typed_value(6, 42), 42);
        assert_eq!(va_0090cdf0_typed_value(7, 42), 42);
        assert_eq!(va_0090cdf0_typed_value(5, 42), 0);
        assert_eq!(va_0090ce10_typed_value(6, -3), -3);
    }

    #[test]
    fn radius_0090c830() {
        // min=(0,0,0,0), max=(2,4,6,8), center=(1,2,3):
        // extents=(2,4,6,8), c=(1,2,3), d=(0,0,0), l=0,
        // r=sqrt(4+16+36)=sqrt(56), radius = sqrt(56)/2。
        let aabb = Aabb { min: [0.0; 4], max: [2.0, 4.0, 6.0, 8.0] };
        let mut ext = [0.0; 4];
        let r = va_0090c830_radius(&aabb, [1.0, 2.0, 3.0], &mut ext);
        assert_eq!(ext, [2.0, 4.0, 6.0, 8.0]);
        assert_eq!(r, 56.0f32.sqrt() * 0.5);
        // center=(0,0,0): d=(1,2,3), l=sqrt(14)。
        let r2 = va_0090c830_radius(&aabb, [0.0, 0.0, 0.0], &mut ext);
        assert_eq!(r2, 14.0f32.sqrt() + 56.0f32.sqrt() * 0.5);
    }

    #[test]
    fn support_0090e7c0() {
        // AABB [-1,1]^3: h=(1,1,1), c=(0,0,0)。
        // dir=(1,0,0) → h.x 符号そのまま → 内積 = 1。
        let aabb = Aabb { min: [-1.0, -1.0, -1.0, 0.0], max: [1.0, 1.0, 1.0, 0.0] };
        assert_eq!(va_0090e7c0_support(&aabb, [1.0, 0.0, 0.0]), 1.0);
        // dir=(-1,0,0) → h.x が反転して -1 → 内積 = (-1)*(-1) = 1。
        assert_eq!(va_0090e7c0_support(&aabb, [-1.0, 0.0, 0.0]), 1.0);
        // dir=(0,-2,0) → h.y 反転 -1 → 内積 = (-2)*(-1) = 2。
        assert_eq!(va_0090e7c0_support(&aabb, [0.0, -2.0, 0.0]), 2.0);
    }

    #[test]
    fn dispatch_0090cbf0() {
        let log = RefCell::new(Vec::new());
        va_0090cbf0_dispatch(true, true, false, true, |a, b, c, t| {
            log.borrow_mut().push(format!("q {} {} {} {}", a, b, c, t))
        }, |_, _, _| log.borrow_mut().push("d".into()));
        va_0090cbf0_dispatch(false, true, false, true, |_, _, _, _| {}, |a, b, c| {
            log.borrow_mut().push(format!("d {} {} {}", a, b, c))
        });
        assert_eq!(*log.borrow(), vec!["q true false true 4", "d true false true"]);
    }

    #[test]
    fn release_0090d800() {
        let mut ev = Vec::new();
        va_0090d800_release(Some((5, 9)), &mut ev);
        assert_eq!(ev, vec![Ev90d800::Vf14Vf04]);
        let mut ev = Vec::new();
        va_0090d800_release(Some((6, 9)), &mut ev);
        assert!(ev.is_empty());
        let mut ev = Vec::new();
        va_0090d800_release(Some((5, 8)), &mut ev);
        assert_eq!(ev, vec![Ev90d800::Inner8Vf04]);
        let mut ev = Vec::new();
        va_0090d800_release(Some((5, 0xa)), &mut ev);
        assert_eq!(ev, vec![Ev90d800::InnerAVf04]);
        let mut ev = Vec::new();
        va_0090d800_release(None, &mut ev);
        assert!(ev.is_empty());
    }

    #[test]
    fn kinds() {
        assert_eq!(va_0090d8d0_kind(), 3);
        assert_eq!(va_0090d900_kind(), 9);
    }

    #[test]
    fn position_0090da80_scale() {
        let mut out = [0.0f32; 3];
        let mut t = [0.0f64; 16];
        t[12] = 1.0;
        t[13] = 2.0;
        t[14] = 3.0;
        va_0090da80_position(true, || t, |_| {}, &mut out);
        assert_eq!(out[0], 6.999_040_126_800_537f32);
        assert_eq!(out[1], (2.0 * 6.999_040_126_800_537) as f32);
        assert_eq!(out[2], (3.0 * 6.999_040_126_800_537) as f32);
        let mut out2 = [9.0f32; 3];
        va_0090da80_position(false, || t, |_| {}, &mut out2);
        assert_eq!(out2, [9.0; 3]);
    }

    #[test]
    fn impulse_0090d750_order() {
        let got = RefCell::new(Vec::new());
        va_0090d750_impulse(true, [1.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], |arr| {
            got.borrow_mut().push(arr);
        }, || {}, |_, _| {});
        assert_eq!(*got.borrow(), vec![[[0.0, 2.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]]]);
    }

    #[test]
    fn set_transform_0090d6b0() {
        let got = RefCell::new(Vec::new());
        va_0090d6b0_set_transform(true, [1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], |_, _| {}, |t, data| {
            got.borrow_mut().push((t, data));
        });
        assert_eq!(*got.borrow(), vec![(0x17, [[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]])]);
    }
}
