//! 生成パターン・名前列挙・フィルタ再計算の下書き群 (台帳 G025 行
//! 220〜241)。根拠は各行のトレース。生成・登録はシームに分離し、
//! 算術・走査・分岐順序を写す。

use crate::hk_lazy_create::va_0090e570_create;

/// VA 009124e0: 0090e570 と同じ生成パターン (対象型が異なる)。
pub fn va_009124e0_create<T>(
    argument: u32,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    attach: impl Fn(&mut T, u32),
) -> T {
    va_0090e570_create(argument, lock, unlock, create, attach)
}

/// VA 009141d0: 0090e570 と同じ生成パターン (対象型が異なる)。
pub fn va_009141d0_create<T>(
    argument: u32,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    attach: impl Fn(&mut T, u32),
) -> T {
    va_0090e570_create(argument, lock, unlock, create, attach)
}

/// VA 00912610: input があれば item 生成シーム → Take シーム →
/// item の Release (参照カウント要素) → Complete(input) シームの順。
/// Release 要素: flags が非 0 なら references を減らし、0 になったら
/// 破棄シームを呼ぶ。
pub fn va_00912610_process(
    input: Option<u64>,
    create: impl Fn(u64) -> u64,
    take: impl Fn(u64),
    release: impl Fn(u64),
    complete: impl Fn(u64),
) {
    if let Some(input) = input {
        let item = create(input);
        take(item);
        release(item);
        complete(input);
    }
}

/// 参照カウント Release 要素 (VA 00912610 のインライン):
/// flags が非 0 のときだけ減らし、0 で破棄シーム。
pub fn release_counted(flags: u32, references: &mut i32, destroy: impl Fn()) {
    if flags != 0 {
        *references -= 1;
        if *references == 0 {
            destroy();
        }
    }
}

/// VA 009132f0 の前後分割要素: front = 部品数、total = front。
/// front > 5 なら front = 5、tail = total - 5 とし、tail > 3 なら
/// tail = 3。走査は i in [0, front) の順方向と
/// i in [0, tail) で添字 total - i - 1 の逆方向。
pub fn va_009132f0_front_tail(part_count: u32) -> (u32, u32, u32) {
    let mut front = part_count;
    let total = front;
    let mut tail = 0;
    if front > 5 {
        front = 5;
        tail = total - 5;
    }
    if tail > 3 {
        tail = 3;
    }
    (front, tail, total)
}

/// VA 009132f0 本体: 前処理シーム → ハンドル追加シーム →
/// (front, total) のハンドル追加シーム → 前方 Describe →
/// 後方 Describe の順。ハンドル値はデータ側シーム。
pub fn va_009132f0_describe(
    part_count: u32,
    pre: impl Fn(),
    append_handle1: impl Fn(),
    append_handle2: impl Fn(u32),
    describe: impl Fn(u32),
) {
    pre();
    append_handle1();
    append_handle2(part_count);
    let (front, tail, total) = va_009132f0_front_tail(part_count);
    for i in 0..front {
        describe(i);
    }
    for i in 0..tail {
        describe(total - i - 1);
    }
}

/// VA 00914120: まず後処理シーム (out) を呼び、src を
/// (this があり holder があれば holder の rotation、そうでなければ
/// 既定グローバル) として out.rotation へ 4 成分コピーする。
/// 既定値はデータ側シーム値として受ける。
pub fn va_00914120_rotation(
    holder_rotation: Option<[f32; 4]>,
    default_rotation: [f32; 4],
    after: impl Fn(),
    out_rotation: &mut [f32; 4],
) {
    after();
    let src = holder_rotation.unwrap_or(default_rotation);
    *out_rotation = src;
}

/// VA 00914260: 仮想シームで t を取り、t があれば
/// t->unk10 に b->unk10 (スカラー) を mul し (成分ごと乗算)、
/// 後処理シーム (a, b) を呼ぶ。
pub fn va_00914260_mul(
    target: Option<usize>,
    vecs: &mut [[f32; 4]],
    scalar: f32,
    after: impl Fn(),
) {
    if let Some(t) = target {
        let v = &mut vecs[t];
        v[0] *= scalar;
        v[1] *= scalar;
        v[2] *= scalar;
        v[3] *= scalar;
        after();
    }
}

/// VA 009144f0: m_light が無ければ生成シームで作り、unk08 が
/// あれば適用シーム (m_light) を呼び、*created = true。
/// あれば *created = false。どちらも m_light を返す。
/// 009115a0 と同型だが適用条件が異なる別アドレス。
pub fn va_009144f0_get_or_create(
    light: &mut Option<u64>,
    has_unk08: bool,
    create: impl Fn() -> u64,
    apply: impl Fn(u64),
    created: &mut bool,
) -> u64 {
    if light.is_none() {
        let l = create();
        *light = Some(l);
        if has_unk08 {
            apply(l);
        }
        *created = true;
    } else {
        *created = false;
    }
    light.unwrap()
}

/// VA 00914570: cinfo があれば halfExtents と材質シーム値で形状を
/// 生成シームで作り、SetShape シーム → removeReference 要素 →
/// Init(cinfo) シームの順に呼ぶ。
pub fn va_00914570_set_shape(
    cinfo: Option<[f32; 4]>,
    create: impl Fn([f32; 4]) -> u64,
    set_shape: impl Fn(u64),
    remove_ref: impl Fn(u64),
    init: impl Fn(),
) {
    if let Some(half) = cinfo {
        let shape = create(half);
        set_shape(shape);
        remove_ref(shape);
        init();
    }
}

/// VA 00914950: キー列の初期化。i = 0 から、i < m_count の間
/// key.time = 時間シーム値、key.value = key.extra =
/// (float)(0.0 / 除算シーム値) を格納して i++ する do-while。
/// 終了後に m_count = 0、m_used = 0。
/// 0.0 / x は x が非 0 なら 0、0 なら NaN (IEEE 演算どおり)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key14950 {
    pub time: f32,
    pub value: f32,
    pub extra: f32,
}

/// VA 00914950 本体。戻り値は (初期化後の count, used)。
pub fn va_00914950_init_keys(keys: &mut [Key14950], time_value: f32, divisor: f32) -> (i32, i32) {
    let count = keys.len() as i32;
    let mut i: i32 = 0;
    if i < count {
        loop {
            let v = (0.0f64 / divisor as f64) as f32;
            keys[i as usize] = Key14950 { time: time_value, value: v, extra: v };
            i += 1;
            if i >= count {
                break;
            }
        }
    }
    (0, 0)
}

/// VA 00914a50: flags の最上位バイト >> 7 のビット 0 が立っていれば
/// エントリ検索シーム → 見つかれば除去シームを呼び result = true。
/// それ以外は false。
pub fn va_00914a50_maybe_remove(
    flags: u8,
    find: impl Fn() -> Option<u64>,
    remove: impl Fn(u64),
) -> bool {
    let high = (flags >> 7) & 1;
    let mut result = false;
    if high & 1 != 0 {
        if let Some(entry) = find() {
            remove(entry);
            result = true;
        }
    }
    result
}

/// VA 00915470: entries へ Append し (Append 内で容量不足なら
/// 拡張シームが呼ばれる)、flag = 0 を格納し、後処理シームを呼ぶ。
pub fn va_00915470_append(
    entries: &mut Vec<u64>,
    value: u64,
    flag: &mut i32,
    after: impl Fn(),
) {
    entries.push(value);
    *flag = 0;
    after();
}

/// VA 009156c0 のフィルタ再計算要素:
/// filter = (filter & ~0x77) | 8 とし、layer = (filter >> 8) & 31。
pub fn va_009156c0_filter_layer(filter: u32) -> (u32, u32) {
    let f = (filter & !0x77) | 8;
    let layer = (f >> 8) & 31;
    (f, layer)
}

/// VA 009156c0 のフォールバック判定要素:
/// layer = filter & 0x7f とし、(layer != 8 && layer != 29) ||
/// (filter & 0x1f00) == 0x1400 のときモード設定対象。
pub fn va_009156c0_fallback_needed(filter: u32) -> bool {
    let layer = filter & 0x7f;
    (layer != 8 && layer != 29) || (filter & 0x1f00) == 0x1400
}

/// VA 009156c0 のコントローラ設定要素: pointCount = 2、
/// points[0] = (0, 0, 0)、points[1] = (scale, first, second)
/// (x = scale、y = first、z = second の格納順序はトレースどおり
/// y, z, x)、flags = (flags & 0xfef5) | 0xc5、time = time、
/// scale = scale、phase = 0.0、weight = 1.0。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControllerState {
    pub point_count: i32,
    pub points: [[f32; 3]; 2],
    pub flags: u32,
    pub time: f32,
    pub scale: f32,
    pub phase: f32,
    pub weight: f32,
}

/// VA 009156c0 のコントローラ設定本体。
pub fn va_009156c0_setup_controller(
    state: &mut ControllerState,
    first: f32,
    second: f32,
    scale: f32,
    time: f32,
) {
    state.point_count = 2;
    state.points[0] = [0.0, 0.0, 0.0];
    state.points[1][1] = first;
    state.points[1][2] = second;
    state.points[1][0] = scale;
    state.flags &= 0xfef5;
    state.flags |= 0xc5;
    state.time = time;
    state.scale = scale;
    state.phase = 0.0;
    state.weight = 1.0;
}

/// VA 009118d0 のストリップ走査要素: グループ i について
/// a = b = c = 0、flag = 0 から、三角形列を j で読みながら
/// ストリップ展開する do-while。
/// - flag == 0: a, b, c を読み、a >= base + count なら break。
///   (a-base, b-base, c-base) を追加し j++、flag = 1。
/// - 続行形 (b == e.f0 && c == e.f1): a = b、b = c、c = e.f2 とし
///   追加して flag++、j++。
/// ループ条件は a < base + count かつ j < total_tris。
/// 戻り値は (追加された添字列, 消費した j の増分)。
pub fn va_009118d0_walk_strip(
    tris: &[[u32; 3]],
    j_start: usize,
    base: u32,
    count: u32,
) -> (Vec<u16>, usize) {
    let mut out: Vec<u16> = Vec::new();
    let mut j = j_start;
    let mut a: u32 = 0;
    let mut flag: i32 = 0;
    loop {
        if j >= tris.len() {
            break;
        }
        let e = tris[j];
        if flag == 0 {
            let (f0, f1, f2) = (e[0], e[1], e[2]);
            a = f0;
            if a >= base + count {
                break;
            }
            out.push((f0 - base) as u16);
            out.push((f1 - base) as u16);
            out.push((f2 - base) as u16);
            j += 1;
            flag = 1;
            // 続行判定は次反復の先頭要素に対して行う (トレースの
            // do-while 形)。ここでは単純化せず、正典の形に合わせて
            // 次要素での続行を試みる。
            if !(a < base + count && j < tris.len()) {
                break;
            }
            continue;
        } else {
            // 前の三角形の b, c は out の末尾 2 つから復元する。
            let prev_b = out[out.len() - 2] as u32 + base;
            let prev_c = out[out.len() - 1] as u32 + base;
            if prev_b == e[0] && prev_c == e[1] {
                out.push((prev_b - base) as u16);
                out.push((prev_c - base) as u16);
                out.push((e[2] - base) as u16);
                flag += 1;
                j += 1;
                a = prev_b;
                if !(a < base + count && j < tris.len()) {
                    break;
                }
                continue;
            }
            break;
        }
    }
    (out, j - j_start)
}

/// VA 009118d0 の頂点変換要素: v の各成分へ 6.999040126800537
/// (倍精度) を掛けて float へ戻す。
pub fn va_009118d0_scale_vertex(v: [f64; 3]) -> [f32; 3] {
    [
        (v[0] * 6.999_040_126_800_537) as f32,
        (v[1] * 6.999_040_126_800_537) as f32,
        (v[2] * 6.999_040_126_800_537) as f32,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn front_tail_split() {
        assert_eq!(va_009132f0_front_tail(3), (3, 0, 3));
        assert_eq!(va_009132f0_front_tail(5), (5, 0, 5));
        assert_eq!(va_009132f0_front_tail(7), (5, 2, 7));
        assert_eq!(va_009132f0_front_tail(20), (5, 3, 20));
    }

    #[test]
    fn describe_order() {
        let log = RefCell::new(Vec::new());
        va_009132f0_describe(
            7,
            || log.borrow_mut().push(-1),
            || log.borrow_mut().push(-2),
            |_| log.borrow_mut().push(-3),
            |i| log.borrow_mut().push(i as i32),
        );
        // 前方 0..5、後方 total-1=6, total-2=5。
        assert_eq!(*log.borrow(), vec![-1, -2, -3, 0, 1, 2, 3, 4, 6, 5]);
    }

    #[test]
    fn rotation_00914120() {
        let mut out = [0.0; 4];
        va_00914120_rotation(Some([1.0, 2.0, 3.0, 4.0]), [9.0; 4], || {}, &mut out);
        assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
        va_00914120_rotation(None, [9.0; 4], || {}, &mut out);
        assert_eq!(out, [9.0; 4]);
    }

    #[test]
    fn init_keys_00914950() {
        let mut keys = [Key14950 { time: 0.0, value: 1.0, extra: 2.0 }; 3];
        let (count, used) = va_00914950_init_keys(&mut keys, 7.5, 2.0);
        assert_eq!((count, used), (0, 0));
        assert!(keys.iter().all(|k| *k == Key14950 { time: 7.5, value: 0.0, extra: 0.0 }));
        // 除数が 0 なら 0.0/0.0 = NaN。
        let mut keys2 = [Key14950 { time: 0.0, value: 0.0, extra: 0.0 }; 1];
        va_00914950_init_keys(&mut keys2, 1.0, 0.0);
        assert!(keys2[0].value.is_nan());
    }

    #[test]
    fn filter_layer_009156c0() {
        let (f, layer) = va_009156c0_filter_layer(0x1234);
        assert_eq!(f, (0x1234 & !0x77) | 8);
        assert_eq!(layer, (f >> 8) & 31);
        assert!(va_009156c0_fallback_needed(0x0008 | 0x1400));
        assert!(!va_009156c0_fallback_needed(8));
        assert!(va_009156c0_fallback_needed(7));
        assert!(!va_009156c0_fallback_needed(29));
    }

    #[test]
    fn controller_setup() {
        let mut s = ControllerState {
            point_count: 0,
            points: [[9.0; 3]; 2],
            flags: 0xffff,
            time: 0.0,
            scale: 0.0,
            phase: 9.0,
            weight: 9.0,
        };
        va_009156c0_setup_controller(&mut s, 10.0, 20.0, 3.0, 1.5);
        assert_eq!(s.point_count, 2);
        assert_eq!(s.points, [[0.0, 0.0, 0.0], [3.0, 10.0, 20.0]]);
        assert_eq!(s.flags, (0xffff & 0xfef5) | 0xc5);
        assert_eq!(s.time, 1.5);
        assert_eq!(s.scale, 3.0);
        assert_eq!(s.phase, 0.0);
        assert_eq!(s.weight, 1.0);
    }

    #[test]
    fn strip_walk() {
        // ストリップ: (0,1,2) の次に (1,2,3) が続く形。
        let tris = [[0, 1, 2], [1, 2, 3], [9, 9, 9]];
        let (out, used) = va_009118d0_walk_strip(&tris, 0, 0, 10);
        assert_eq!(out, vec![0, 1, 2, 1, 2, 3]);
        assert_eq!(used, 2);
        // base を引く形。
        let tris2 = [[10, 11, 12]];
        let (out2, _) = va_009118d0_walk_strip(&tris2, 0, 10, 5);
        assert_eq!(out2, vec![0, 1, 2]);
        // a >= base + count で即 break。
        let tris3 = [[99, 0, 0]];
        let (out3, used3) = va_009118d0_walk_strip(&tris3, 0, 0, 10);
        assert!(out3.is_empty());
        assert_eq!(used3, 0);
    }

    #[test]
    fn scale_vertex() {
        let v = va_009118d0_scale_vertex([1.0, 0.0, -1.0]);
        assert_eq!(v[0], 6.999_040_126_800_537f32);
        assert_eq!(v[1], 0.0);
        assert_eq!(v[2], -6.999_040_126_800_537f32);
    }

    #[test]
    fn misc_batch7() {
        // 00914a50
        assert!(va_00914a50_maybe_remove(0x80, || Some(3), |_| {}));
        assert!(!va_00914a50_maybe_remove(0x7f, || Some(3), |_| {}));
        assert!(!va_00914a50_maybe_remove(0x80, || None, |_| {}));
        // 00915470
        let mut entries = Vec::new();
        let mut flag = 5;
        va_00915470_append(&mut entries, 42, &mut flag, || {});
        assert_eq!(entries, vec![42]);
        assert_eq!(flag, 0);
        // release_counted
        let mut refs = 2;
        release_counted(0, &mut refs, || panic!());
        assert_eq!(refs, 2);
        let destroyed = RefCell::new(false);
        release_counted(1, &mut refs, || *destroyed.borrow_mut() = true);
        assert_eq!(refs, 1);
        release_counted(1, &mut refs, || *destroyed.borrow_mut() = true);
        assert_eq!(refs, 0);
        assert!(*destroyed.borrow());
    }
}
