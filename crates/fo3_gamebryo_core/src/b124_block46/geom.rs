//! 幾何・比較・単純アクセサの下書き群。
//! 各関数は対応する正典トレースの計算順序・条件評価順序をそのまま写す。

/// 3 成分ベクトル／点。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Default for Point3 {
    fn default() -> Self {
        Point3 { x: 0.0, y: 0.0, z: 0.0 }
    }
}

/// 平面（法線と定数項）。
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub nx: f32,
    pub ny: f32,
    pub nz: f32,
    pub constant: f32,
}

/// 平面に対する点の分類。d = n·p - c を計算し、d<0 で 2、d>0 で 1、それ以外 0。
pub fn plane_classify(plane: &Plane, p: &Point3) -> i32 {
    let d = plane.nx * p.x + plane.ny * p.y + plane.nz * p.z - plane.constant;
    if d < 0.0 {
        return 2;
    }
    if d > 0.0 {
        return 1;
    }
    0
}

/// 2 点の成分ごとの絶対差が許容以下か。x→y→z の順に短絡評価する。
pub fn points_close(a: &Point3, b: &Point3, tolerance: f32) -> i32 {
    let x = (a.x - b.x).abs();
    if x <= tolerance {
        let y = (a.y - b.y).abs();
        if y <= tolerance {
            let z = (a.z - b.z).abs();
            if z <= tolerance {
                return 1;
            }
        }
    }
    0
}

/// float 比較。*left > *right で 1、逆で -1、それ以外 0。
pub fn compare_floats(left: &f32, right: &f32) -> i32 {
    if *left > *right {
        return 1;
    }
    if *right > *left {
        return -1;
    }
    0
}

/// value フィールドを持つエントリ。
#[derive(Clone, Copy, Debug)]
pub struct EntryVal {
    pub value: i32,
}

/// エントリの value 比較（float 比較と同じ形）。
pub fn compare_entry_values(a: &EntryVal, b: &EntryVal) -> i32 {
    if a.value > b.value {
        return 1;
    }
    if b.value > a.value {
        return -1;
    }
    0
}

/// 述語に一致する要素の検索。start から size まで走査し、見つかればその添字、
/// なければ 0xffffffff。data が空（None 相当）の場合は各要素で条件が偽になる。
pub fn find_first_from<T, K>(
    data: &[T],
    start: u32,
    pred: impl Fn(&T, &K) -> bool,
    key: &K,
) -> u32 {
    let mut i = start;
    while (i as usize) < data.len() {
        if pred(&data[i as usize], key) {
            return i;
        }
        i += 1;
    }
    0xffff_ffff
}

/// ベクトル同士が成分完全一致なら 1、そうでなければ 0。
pub fn vec3_equal(a: &Point3, b: &Point3) -> i32 {
    if a.x == b.x && a.y == b.y && a.z == b.z {
        return 1;
    }
    0
}

/// 点列のいずれかが領域内（contains シーム）に入れば true。
pub fn any_point_in_area(points: &[Point3], contains: impl Fn(f32, f32) -> bool) -> bool {
    for pt in points {
        if contains(pt.x, pt.y) {
            return true;
        }
    }
    false
}

/// output = source * scale（成分ごと、x→y→z の順）。
pub fn scale_vec(output: &mut Point3, scale: f32, source: &Point3) {
    output.x = source.x * scale;
    output.y = source.y * scale;
    output.z = source.z * scale;
}

/// 物理換算定数（トレース記載の倍精度リテラル）。
pub const HAVOK_SCALE: f64 = 0.1428767293691635;

/// output = source * HAVOK_SCALE。
pub fn scale_vec_havok(output: &mut Point3, source: &Point3) {
    output.x = (source.x as f64 * HAVOK_SCALE) as f32;
    output.y = (source.y as f64 * HAVOK_SCALE) as f32;
    output.z = (source.z as f64 * HAVOK_SCALE) as f32;
}

/// 正規化。二乗和→平方根→長さが 1e-6 より大なら逆数を掛け、そうでなければ全成分 0。
pub fn normalize_vec(v: &mut Point3) {
    let sum_sq = v.x * v.x + v.y * v.y + v.z * v.z;
    let len = (sum_sq as f64).sqrt() as f32;
    let eps: f32 = 0.000001;
    if len > eps {
        let inv = 1.0 / len;
        v.x *= inv;
        v.y *= inv;
        v.z *= inv;
    } else {
        v.x = 0.0;
        v.y = 0.0;
        v.z = 0.0;
    }
}

/// ビット集合の照会。words[index>>5] の (index&0x1f) ビットが立っていれば true。
pub fn flag_test(words: &[u32], index: u32) -> bool {
    (words[(index >> 5) as usize] & (1u32 << (index & 0x1f))) > 0
}

/// 型番号が 1..=11 なら 1、対象なし（None）または範囲外なら 0。
pub fn type_in_small_range(obj_type: Option<i32>) -> i32 {
    match obj_type {
        None => 0,
        Some(t) => match t {
            1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 => 1,
            _ => 0,
        },
    }
}

/// 除外型集合 {0x23, 0x2a, 0x2b, 0x33} に含まれれば false、それ以外 true を返す述語。
/// （トレースは該当ケースで false を返し、default で true を返す）
pub fn typeid_excluded(type_id: u32) -> bool {
    match type_id {
        0x23 | 0x2a | 0x2b | 0x33 => false,
        _ => true,
    }
}

/// 参照先ポインタの単純格納。
pub fn store_ref_slot<T>(slot: &mut Option<T>, object: T) {
    *slot = Some(object);
}

/// 二乗長 x²+y²+z²（トレースの加算順は y,x,z ではなく unk04,unk00,unk08 順＝y,x,z 相当だが
/// ここではフィールド名順の記録として x,y,z の二乗和と等価であることをテストで担保する）。
pub fn squared_length(v: &Point3) -> f32 {
    v.y * v.y + v.x * v.x + v.z * v.z
}

/// 他ベクトルの二乗長（other の成分のみを使う）。
pub fn squared_length_of_other(other: &Point3) -> f32 {
    other.y * other.y + other.x * other.x + other.z * other.z
}

/// 長さ sqrt(y²+x²+z²)。
pub fn vec_length(v: &Point3) -> f32 {
    (v.y * v.y + v.x * v.x + v.z * v.z).sqrt()
}

/// 軸ごとの半幅で囲む境界判定。各成分について「-h 未満でも h 超でもない」ことの論理積。
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub hx: f32,
    pub hy: f32,
    pub hz: f32,
}

/// 境界内なら 1、外なら 0（符号なしバイト相当）。
pub fn point_in_bounds(b: &Bounds, v: &[f32; 3]) -> u8 {
    let inside = !(v[0] < -b.hx)
        && !(v[1] < -b.hy)
        && !(v[2] < -b.hz)
        && !(v[0] > b.hx)
        && !(v[1] > b.hy)
        && !(v[2] > b.hz);
    inside as u8
}

/// 半径の二乗との比較で使う述語。self_radius² > point の二乗長（seam）なら true。
pub fn radius_sq_greater(self_radius: f32, point_sqr_length: f32) -> bool {
    self_radius * self_radius > point_sqr_length
}

/// 4 成分ゼロ初期化。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quad {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
}

/// d = c = b = a = 0 の連鎖代入。
pub fn quad_zero(q: &mut Quad) {
    q.d = 0.0;
    q.c = q.d;
    q.b = q.c;
    q.a = q.b;
}

/// 位置の丸ごとコピー。
pub fn copy_position(dst: &mut Point3, supplied: &Point3) {
    *dst = *supplied;
}

/// 対象が居ればそのスロット値（seam）を、居なければ 0。
pub fn target_slot_or_zero(target: Option<i32>) -> i32 {
    match target {
        Some(v) => v,
        None => 0,
    }
}

/// 二重にネストした参照から値を取り出す。途中で欠けたら 0。
pub fn nested_item_value(data: Option<&Option<i32>>) -> i32 {
    if let Some(block) = data {
        if let Some(value) = block {
            return *value;
        }
    }
    0
}

/// キー付きスロット。
#[derive(Clone, Copy, Debug)]
pub struct SlotEntry<T> {
    pub key: usize,
    pub val: T,
}

/// キーが 0 なら即 None。列を先頭から走査し、最初にキーが一致したスロットを返す。
pub fn find_slot<'a, T>(slots: &'a [SlotEntry<T>], key: usize) -> Option<&'a SlotEntry<T>> {
    if key == 0 {
        return None;
    }
    for s in slots {
        if s.key == key {
            return Some(s);
        }
    }
    None
}

/// (first, second) ペア列の検索。一致しても走査を止めず、最後の一致位置を残す。
/// 見つからなければ -1。
pub fn find_pair_last(pairs: &[(u32, u32, i32)], first: u32, second: u32) -> i32 {
    let mut result: i32 = -1;
    for (i, p) in pairs.iter().enumerate() {
        if p.0 == first && p.1 == second {
            result = i as i32;
        }
    }
    result
}

/// 2 つの u16 フィールドの組。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShortPair {
    pub first: u16,
    pub second: u16,
}

/// 両フィールドを 0 にして自身を返す初期化。
pub fn init_pair_zero(p: &mut ShortPair) {
    p.first = 0;
    p.second = 0;
}

/// 他方からの 2 フィールドコピー。
pub fn copy_short_pair(dst: &mut ShortPair, other: &ShortPair) {
    dst.first = other.first;
    dst.second = other.second;
}

/// 通日計算。month>12 なら m=11 に丸め、day がその月の日数以上なら d=日数-1 に丸め、
/// d に先行月の日数を加えたものを返す。月日数表は名前つきシーム（引数）。
pub fn day_of_year(day: u16, month: u16, days_in_month: &[u16; 12]) -> u16 {
    let mut d = day;
    let mut m = month;
    if month > 12 {
        m = 11;
    }
    if day >= days_in_month[m as usize] {
        d = days_in_month[m as usize] - 1;
    }
    let mut day = d;
    let mut i = 0u16;
    while i < m {
        day += days_in_month[i as usize];
        i += 1;
    }
    day
}

/// データ有無と非ゼロ判定。data があり、その値が 0.0 でなければ 1。
pub fn data_value_nonzero(data: Option<f32>) -> i32 {
    if let Some(v) = data {
        if v != 0.0 {
            return 1;
        }
    }
    0
}

/// 状態バイトの範囲判定シーム合成。広い範囲に入り狭い範囲に入らなければ 1。
pub fn state_in_wide_not_narrow(
    state: u8,
    in_wide: impl Fn(u8) -> bool,
    in_narrow: impl Fn(u8) -> bool,
) -> i32 {
    if in_wide(state) && !in_narrow(state) {
        return 1;
    }
    0
}

/// 対象が居ればその値（seam 結果）を、居なければ 0。
pub fn target_value_or_zero(target: Option<i32>) -> i32 {
    target.unwrap_or(0)
}

/// 100 分率。(float)(value / 100.0)。
pub fn percent_of(value: i32) -> f32 {
    (value as f64 / 100.0) as f32
}

/// 任意項目のフラグ参照。entries[index+3] の先が存在し、そのフラグ bit0 が立っていれば 1。
pub fn entry_flag_at(entries: &[Option<(i32, u32)>], index: usize) -> i32 {
    if let Some(Some((_, flags))) = entries.get(index + 3) {
        if flags & 1 != 0 {
            return 1;
        }
    }
    0
}

/// 4 成分ソースのコピー。4 番目を先に読み取り保持してから、0,1,2 の順に写し、最後に保持分を写す。
pub fn copy_four_components(dst: &mut [f32; 4], source: &[f32; 4]) {
    let value = source[3];
    dst[0] = source[0];
    dst[1] = source[1];
    dst[2] = source[2];
    dst[3] = value;
}

/// 通日ペアの構築。第 1 項目を通日計算（day_of_year シーム）で作り、第 2 項目へ extra を入れる。
pub fn make_day_pair(first: u16, second: u16, extra: u16, days_in_month: &[u16; 12]) -> ShortPair {
    ShortPair {
        first: day_of_year(first, second, days_in_month),
        second: extra,
    }
}

/// フォームのフラグ参照。entries[slot] のフォームが存在し flags の bit0 が立っていれば true。
pub fn form_flag_at(entries: &[Option<u32>], slot: usize) -> bool {
    match entries.get(slot) {
        Some(Some(flags)) => flags & 1 != 0,
        _ => false,
    }
}
