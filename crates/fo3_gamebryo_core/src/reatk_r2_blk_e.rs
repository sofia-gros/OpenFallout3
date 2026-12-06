//! f3blk_005e0000_o2.cpp 対象10関数のうち、memmove 系を除く5関数の下書き。

/// 005eacb0: kind==6 の連続区間を探す。info 取得は ported callee seam。
/// 戻り値 (成功, out_start, out_end)。失敗時は out は未変更 (呼び出し側の初期値) を模し 0 を返す形ではなく、
/// 本体が *outStart/*outEnd を書かないため、タプルの後段は意味を持たない。
pub fn find_kind6_run(
    count: i32,
    flags: &[i32],
    kind_of: impl Fn(i32) -> Option<u8>,
    index: i32,
) -> (bool, i32, i32) {
    let info = kind_of(index);
    match info {
        Some(6) => {}
        _ => return (false, 0, 0),
    }
    let mut out_start = index;
    let mut out_end = index + 1;
    while out_end < count {
        let next = kind_of(out_end);
        match next {
            Some(6) => {}
            _ => break,
        }
        if flags[out_end as usize] & 4 != 0 {
            out_end += 1;
            break;
        }
        out_end += 1;
    }
    out_end -= 1;
    out_start = index;
    (true, out_start, out_end)
}

/// 005eb740 / 005eba80 / 005eb8d0 共通のコンストラクタ本体。
/// alloc が無い場合は heap 既定 allocator seam を取得する。
/// n = max(reserve, count)。n>0 のときだけ確保 seam を呼び capacity=n とし、
/// count>0 のときだけ size=count とする (順序も本体どおり)。
pub struct ScrapCtorResult {
    pub allocator_token: u32,
    pub data_token: u32,
    pub size: u32,
    pub capacity: u32,
}
pub fn scrap_array_ctor(
    reserve: u32,
    count: u32,
    alloc: Option<u32>,
    heap_default: impl Fn() -> u32,
    allocate: impl Fn(u32) -> u32,
) -> ScrapCtorResult {
    let allocator_token = match alloc {
        Some(a) => a,
        None => heap_default(),
    };
    let mut data_token = 0;
    let mut size = 0;
    let mut capacity = 0;
    let mut n = reserve;
    if count > reserve {
        n = count;
    }
    if n > 0 {
        data_token = allocate(n);
        capacity = n;
    }
    if count > 0 {
        size = count;
    }
    ScrapCtorResult { allocator_token, data_token, size, capacity }
}

/// 005fc120 の点。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Point3 {
    pub fn sub(self, rhs: Point3) -> Point3 {
        Point3 { x: self.x - rhs.x, y: self.y - rhs.y, z: self.z - rhs.z }
    }
    pub fn squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn dot(self, rhs: Point3) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}

/// 005fc120 が呼ぶ 005fbea0 の本体 (同一ファイル内に併記された形)。
/// far_distance は値が原典に無い大域定数の named seam。
#[derive(Clone, Copy)]
pub struct FalloffRecord {
    pub start: Point3,
    pub end: Point3,
    pub radius: f32,
    pub strength: f32,
    pub kind: i32,
}
impl FalloffRecord {
    pub fn contribution(&self, point: &Point3, far_distance: f32) -> f32 {
        let radius_squared = self.radius * self.radius;
        let mut distance = far_distance;
        let mut result = 0.0f32;
        match self.kind {
            0 | 2 => {
                let offset = self.start.sub(*point);
                distance = offset.squared();
            }
            1 => {
                let direction = self.end.sub(self.start);
                let offset = point.sub(self.start);
                let length = direction.squared();
                let projection = direction.dot(offset);
                if projection < 0.0 || length < projection {
                    distance = far_distance;
                } else {
                    distance = offset.squared() - projection * projection / length;
                }
            }
            _ => {}
        }
        if radius_squared > distance {
            result = (1.0 - distance / radius_squared) * self.strength;
        }
        result
    }
}

/// 005fc120: 全記録の寄与を順に合計する (do-while 形: count>0 のときだけ反復)。
pub fn sum_falloff(records: &[FalloffRecord], point: &Point3, far_distance: f32) -> f32 {
    let mut total = 0.0f32;
    let mut remaining = records.len();
    if remaining > 0 {
        let mut current = 0usize;
        loop {
            total += records[current].contribution(point, far_distance);
            current += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    total
}
