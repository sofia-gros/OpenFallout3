//! 2次元点・範囲・多角形まわりの純粋計算（B136 下書き）。
//! 計算トレース（条件評価の順序・代入順序・定数）を原典に一致させる。
//! 同定できない近接判定などの呼び先は名前付きシーム（引数）として分離する。

/// 2次元点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point2 {
    pub x: f32,
    pub y: f32,
}

impl Point2 {
    /// x=0.0f, y=0.0f で初期化する。
    pub fn zeroed() -> Self {
        Point2 { x: 0.0, y: 0.0 }
    }
    /// x=other.x, y=other.y をコピーする。
    pub fn copied_from(other: &Point2) -> Self {
        Point2 { x: other.x, y: other.y }
    }
    /// x=first, y=second で初期化する。
    pub fn from_xy(first: f32, second: f32) -> Self {
        Point2 { x: first, y: second }
    }
    /// 近接判定シームを (other.x, x) → (other.y, y) の順に eps=0.001f で
    /// 評価し、両方真なら true、それ以外は false を返す（短絡評価）。
    pub fn near_equal(&self, other: &Point2, mut near: impl FnMut(f32, f32, f32) -> bool) -> bool {
        if near(other.x, self.x, 0.001) && near(other.y, self.y, 0.001) {
            return true;
        }
        false
    }
    /// 相手が無ければ -1.0f、あれば sqrt(dx*dx + dy*dy) を返す。
    pub fn distance_to(&self, other: Option<&Point2>) -> f32 {
        let other = match other {
            None => return -1.0,
            Some(o) => o,
        };
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
    /// 相手が無ければシーム定数、あれば dx*dx + dy*dy を返す。
    pub fn distance_squared_to(&self, other: Option<&Point2>, null_value: f32) -> f32 {
        let other = match other {
            None => return null_value,
            Some(o) => o,
        };
        let delta_x = self.x - other.x;
        let delta_y = self.y - other.y;
        delta_x * delta_x + delta_y * delta_y
    }
}

/// 3次元点（2次元点＋z）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    /// z と相手 z の近接が真で、かつ相手の2次元近接判定が真なら true。
    /// 相手が無い場合は近接判定を呼ばず false。
    pub fn near_point2(
        &self,
        other: Option<&Point2>,
        other_z: f32,
        mut near: impl FnMut(f32, f32, f32) -> bool,
        mut other_near: impl FnMut(&Point2, &Point2) -> bool,
    ) -> bool {
        if let Some(o) = other {
            if near(self.z, other_z, 0.001)
                && other_near(o, &Point2 { x: self.x, y: self.y })
            {
                return true;
            }
        }
        false
    }
}

/// y=value における線分 x の補間。両ポインタが非 null のときだけ計算し、
/// それ以外は 0.0f を返す。計算順序はトレースどおり
/// secondX - ((first0 - secondX) / (first1 - secondY)) * (secondY - value)。
pub fn interp_x_at_y(first: Option<&[f32; 2]>, second: Option<&[f32; 2]>, value: f32) -> f32 {
    if let (Some(f), Some(s)) = (first, second) {
        let second_x = s[0];
        let second_y = s[1];
        return second_x - ((f[0] - second_x) / (f[1] - second_y)) * (second_y - value);
    }
    0.0
}

/// 線分同士の交差判定。いずれかが null なら false。
/// x 区間 → y 区間の順に範囲棄却し、最後に分母 den で場合分けする。
pub fn segments_intersect(
    a: Option<&Point2>,
    b: Option<&Point2>,
    c: Option<&Point2>,
    d: Option<&Point2>,
) -> bool {
    let (a, b, c, d) = match (a, b, c, d) {
        (Some(a), Some(b), Some(c), Some(d)) => (a, b, c, d),
        _ => return false,
    };
    let (hi, lo);
    let dx = b.x - a.x;
    let ex = c.x - d.x;
    if dx < 0.0 {
        hi = a.x;
        lo = b.x;
    } else {
        hi = b.x;
        lo = a.x;
    }
    if ex > 0.0 {
        if hi < d.x || c.x < lo {
            return false;
        }
    } else if hi < c.x || d.x < lo {
        return false;
    }
    let (hi, lo);
    let dy = b.y - a.y;
    let ey = c.y - d.y;
    if dy < 0.0 {
        hi = a.y;
        lo = b.y;
    } else {
        hi = b.y;
        lo = a.y;
    }
    if ey > 0.0 {
        if hi < d.y || c.y < lo {
            return false;
        }
    } else if hi < c.y || d.y < lo {
        return false;
    }
    let fx = a.x - c.x;
    let fy = a.y - c.y;
    let den = dy * ex - dx * ey;
    let n1 = dx * fy - dy * fx;
    let n2 = fx * ey - ex * fy;
    if den == 0.0 {
        return true;
    }
    if den > 0.0 {
        if n2 < 0.0 || n2 > den || n1 < 0.0 || den < n1 {
            return false;
        }
    } else if n2 > 0.0 || n2 < den || n1 > 0.0 || den > n1 {
        return false;
    }
    true
}

/// 範囲蓄積の初期化状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundsAccum {
    pub field_00: i32,
    pub field_04: i32,
    pub flag: u8,
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub capacity: i32,
    pub field_24: i32,
    pub field_08: i32,
}

impl BoundsAccum {
    /// 順序どおり: 0, 0, flag, FLT_MAX, FLT_MAX, -FLT_MAX, -FLT_MAX,
    /// 0x400, 0, 0 を代入する。
    pub fn new(flag: u8) -> Self {
        BoundsAccum {
            field_00: 0,
            field_04: 0,
            flag,
            min_x: f32::MAX,
            min_y: f32::MAX,
            max_x: -f32::MAX,
            max_y: -f32::MAX,
            capacity: 0x400,
            field_24: 0,
            field_08: 0,
        }
    }
}

/// キャッシュ値が FLT_MAX 未満（倍精度比較）ならそれを返し、そうでなければ
/// チェーンを走査して最小値を返す。要素が None のノードで打ち切る。
pub fn chain_min(cached: f32, chain: &[Option<f32>]) -> f32 {
    let mut best = 3.402823466e+38f32;
    if (cached as f64) < 3.4028234663852886e+38 {
        return cached;
    }
    for node in chain {
        let e = match node {
            None => break,
            Some(v) => *v,
        };
        if e < best {
            best = e;
        }
    }
    best
}

/// キャッシュ値が -FLT_MAX より大きければそれを返し、そうでなければ
/// ポインタ値チェーンを走査して最大値を返す。None で打ち切る。
pub fn chain_max_ptr(cached: f64, chain: &[Option<f32>]) -> f32 {
    let mut maximum = -f32::MAX;
    if cached > -(f32::MAX as f64) {
        return cached as f32;
    }
    for node in chain {
        let v = match node {
            None => break,
            Some(v) => *v,
        };
        if v > maximum {
            maximum = v;
        }
    }
    maximum
}

/// キャッシュ（f32）が FLT_MAX 未満ならそれを返し、そうでなければ
/// データ値チェーンを走査して最小値を返す。None で打ち切る。
pub fn chain_min_obj(cached: f32, chain: &[Option<f32>]) -> f32 {
    let mut result = 3.402823466e+38f32;
    if (cached as f64) < 3.4028234663852886e+38 {
        return cached;
    }
    for node in chain {
        let v = match node {
            None => break,
            Some(v) => *v,
        };
        if v < result {
            result = v;
        }
    }
    result
}

/// キャッシュが -FLT_MAX より大きければそれを返し、そうでなければ
/// do-while でチェーンを走査して最大値を返す。None で打ち切る。
pub fn chain_max_do(cached: f32, chain: &[Option<f32>]) -> f32 {
    let mut best = -3.4028234663852886e+38f32;
    if (cached as f64) > -3.4028234663852886e+38 {
        return cached;
    }
    for node in chain {
        let v = match node {
            None => break,
            Some(v) => *v,
        };
        if v > best {
            best = v;
        }
    }
    best
}

/// 点が多角形の内側か（偶奇規則）。境界値は呼び出し側で求めた
/// min_x, max_x, min_y, max_y をシームとして受け取る。
/// 補間シームは (a, b, y) から交点 x を返す。
pub fn point_in_polygon(
    pt: Option<&Point2>,
    count: i32,
    ring: &[Point2],
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
    mut interp: impl FnMut(Option<&[f32; 2]>, Option<&[f32; 2]>, f32) -> f32,
) -> bool {
    let mut crossings = 0i32;
    let pt = match pt {
        None => return false,
        Some(p) => p,
    };
    if count < 3 {
        return false;
    }
    let x = pt.x;
    let y = pt.y;
    if x < min_x || x > max_x || y < min_y || y > max_y {
        return false;
    }
    let n = ring.len();
    if n == 0 {
        return (crossings % 2) != 0;
    }
    let mut i = 0usize;
    loop {
        let next = if i + 1 >= n { 0 } else { i + 1 };
        let a = &ring[i];
        let b = &ring[next];
        let ax = a.x;
        let bx = b.x;
        if (ax > x && bx > x)
            || ((ax > x || bx > x)
                && interp(Some(&[a.x, a.y]), Some(&[b.x, b.y]), y) > x)
        {
            let ay = a.y;
            let by = b.y;
            if (ay > y && by <= y) || (ay <= y && by > y) {
                crossings += 1;
            }
        }
        i = next;
        if i == 0 {
            break;
        }
    }
    (crossings % 2) != 0
}
