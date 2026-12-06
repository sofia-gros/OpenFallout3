//! m03: 0x00470620, 0x0047b250, 0x0047cb20, 0x0047cc10, 0x0047db40 の下書き。

// ---------- 0x00470620 ----------

/// 訪問者（現在のセルを保持）。
pub struct Visitor {
    /// 現在のセルトークン。
    pub cell: Option<usize>,
}

/// 0x00470620 の世界。
pub struct VisitWorld {
    /// キャッシュ済みセル。
    pub cached: Option<usize>,
    /// グリッド寸法（中心計算用）。
    pub size: u32,
    /// 座標からセルを引く seam。
    pub lookup: Box<dyn FnMut(u32, u32) -> Option<usize>>,
    /// セルからデータを引く seam。
    pub cell_data: Box<dyn FnMut(usize) -> usize>,
    /// 訪問 seam（データ, 引数）。
    pub visit: Box<dyn FnMut(usize, i32)>,
}

impl Visitor {
    /// 0x00470620: キャッシュがあればそのセルのみ、なければ中心±2 の
    /// 5x5 範囲を x 外側・y 内側順に訪問する。
    pub fn visit_cells(&mut self, arg: i32, world: &mut VisitWorld) {
        if let Some(cell) = world.cached {
            let data = (world.cell_data)(cell);
            self.cell = Some(cell);
            (world.visit)(data, arg);
            return;
        }
        let center = world.size >> 1;
        let lo = center.wrapping_sub(2);
        let hi = center.wrapping_add(2);
        let mut x = lo;
        loop {
            let mut y = lo;
            loop {
                if let Some(cell) = (world.lookup)(x, y) {
                    let data = (world.cell_data)(cell);
                    self.cell = Some(cell);
                    (world.visit)(data, arg);
                }
                if y == hi {
                    break;
                }
                y = y.wrapping_add(1);
            }
            if x == hi {
                break;
            }
            x = x.wrapping_add(1);
        }
    }
}

// ---------- 0x0047b250 ----------

/// 0x0047b250 のグリッド。
pub struct SetGrid {
    /// 辺の長さ。
    pub stride: u32,
    /// セル（行優先 stride*row+col）。
    pub data: Vec<Option<usize>>,
    /// 値がない場合の問い合わせ seam（第1引数=列, 第2引数=行）。
    pub query: Box<dyn FnMut(u32, u32)>,
}

impl SetGrid {
    /// 0x0047b250: 値があれば範囲内のセルへ格納し、なければ query seam を呼ぶ。
    /// 範囲外は原典が NULL アドレスへ書き込む（未定義動作のため下書きでは
    /// 書き込まない・記録のみ）。
    pub fn set(&mut self, row: u32, col: u32, value: Option<usize>) {
        match value {
            Some(v) => {
                let stride = self.stride;
                if row < stride && col < stride {
                    self.data[(stride * row + col) as usize] = Some(v);
                }
            }
            None => (self.query)(col, row),
        }
    }
}

// ---------- 0x0047cb20 ----------

/// 0x0047cb20 の所有者。
pub struct FlagOwner {
    /// フラグ群。
    pub flags: u32,
    /// データ側の判定 seam。
    pub check: Box<dyn FnMut() -> bool>,
}

impl FlagOwner {
    /// 0x0047cb20: (flags & 2) が立ち、かつ data 判定が偽なら 1、他は 0。
    pub fn flag_check(&mut self) -> i32 {
        if (self.flags & 2) != 0 && !(self.check)() {
            return 1;
        }
        0
    }
}

// ---------- 0x0047cc10 ----------

/// 参照オブジェクトの情報。
pub struct RefInfo {
    /// 位置。
    pub pos: [f32; 3],
    /// 回転。
    pub rot: [f32; 3],
    /// 付随トークン。
    pub unk3c: usize,
    /// モデルトークン。
    pub model: usize,
}

/// 生成結果。
pub struct SpawnResult {
    /// counter seam に渡された個数。
    pub count_arg: Option<i32>,
    /// 設定されたフラグ。
    pub flags: Option<i32>,
}

/// 0x0047cc10 の seam 群。
pub struct SpawnSeams {
    /// 参照の位置取得。
    pub ref_pos: Box<dyn Fn(&RefInfo) -> [f32; 3]>,
    /// 角度から回転行列を構築する。
    pub build_matrix: Box<dyn Fn(f32, f32, f32) -> [f32; 9]>,
    /// 参照のモデル取得。
    pub ref_model: Box<dyn Fn(&RefInfo) -> usize>,
    /// ゼロ点（グローバル定数の seam）。
    pub zero_point: [f32; 3],
    /// マネージャの生成（a2, 位置, 回転, 付随, モデル, a4, 0, 0）。
    pub create: Box<dyn FnMut(i32, [f32; 3], [f32; 3], usize, usize, i32, i32, i32) -> SpawnResult>,
    /// 個数の設定。
    pub set_count: Box<dyn FnMut(&mut SpawnResult, i32)>,
    /// フラグの設定。
    pub set_flags: Box<dyn FnMut(&mut SpawnResult, i32)>,
}

/// 0x0047cc10: 位置を決定し（引数優先、なければ参照位置＋回転*(0,50,30)）、
/// マネージャで生成し、count>1 なら個数を設定し、常にフラグ 0x400 を設定する。
pub fn spawn_at(
    ref_: Option<&RefInfo>,
    a2: i32,
    count: i32,
    a4: i32,
    pos: Option<[f32; 3]>,
    rot: Option<[f32; 3]>,
    seams: &mut SpawnSeams,
) -> SpawnResult {
    let p = match pos {
        Some(p) => p,
        None => {
            let r = ref_.expect("pos が無い場合は参照が必要");
            let mut base = (seams.ref_pos)(r);
            let m = (seams.build_matrix)(r.rot[0], r.rot[1], r.rot[2]);
            for i in 0..3 {
                base[i] += m[i * 3] * 0.0 + m[i * 3 + 1] * 50.0 + m[i * 3 + 2] * 30.0;
            }
            base
        }
    };
    let rot = match rot {
        Some(r) => r,
        None => match ref_ {
            Some(r) => r.rot,
            None => seams.zero_point,
        },
    };
    // 原典は ref を無条件に解参照する（ref が無い場合は未定義動作のため、
    // ここでは 0 として記録のみ）。
    let unk3c = ref_.map(|r| r.unk3c).unwrap_or(0);
    let model = ref_.map(|r| (seams.ref_model)(r)).unwrap_or(0);
    let mut result = (seams.create)(a2, p, rot, unk3c, model, a4, 0, 0);
    if count > 1 {
        (seams.set_count)(&mut result, count);
    }
    (seams.set_flags)(&mut result, 0x400);
    result
}

// ---------- 0x0047db40 ----------

/// ベースフォームの情報。
pub struct BaseInfo {
    /// 最大値。
    pub max: u32,
    /// 追加リストの値（リストが無い場合は None、値 -1 は未設定を表す）。
    pub extra: Option<f32>,
}

/// 0x0047db40 の対象種別。
pub enum HealthInfo {
    /// 体力フォーム（自身の最大値, ベース情報）。
    Health {
        /// 自身の最大体力。
        max: u32,
        /// ベースフォーム情報。
        base: Option<BaseInfo>,
    },
    /// 使用回数フォーム。
    Uses {
        /// 種別値。
        uses_type: f32,
    },
    /// その他。
    Other,
}

/// 0x0047db40: 体力フォームなら現在値/最大値*100、使用回数フォームなら
/// uses_count 時は参照 seam の値（非0のとき・2回呼ばれる）、でなければ種別値。
/// どちらでもなければ -1。
pub fn health_percent(info: &HealthInfo, uses_count: bool, uses_ref: &mut dyn FnMut() -> f32) -> f32 {
    let mut result: f32 = -1.0;
    match info {
        HealthInfo::Health { max, base } => {
            let current: f32 = match base {
                Some(b) => match b.extra {
                    Some(v) if v != -1.0 => v,
                    _ => b.max as f32,
                },
                None => -1.0,
            };
            result = (current as f64 / *max as f32 as f64 * 100.0) as f32;
        }
        HealthInfo::Uses { uses_type } => {
            if uses_count {
                if uses_ref() != 0.0 {
                    result = uses_ref();
                }
            } else {
                result = *uses_type;
            }
        }
        HealthInfo::Other => {}
    }
    result
}
