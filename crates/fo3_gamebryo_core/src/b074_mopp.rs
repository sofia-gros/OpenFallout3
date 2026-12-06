//! MOPP クエリ系の下書き群（クエリマシン委譲・レイセグメント準備・球クエリ準備）。

/// 平面ビュー入力のモデル。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlaneViewModel {
    /// コードビット。
    pub code_bits: u32,
    /// 入力識別子。
    pub input: i32,
    /// 出力識別子。
    pub output: i32,
    /// プロパティ。
    pub properties: i32,
}

/// クエリマシンのシーム。
pub trait QueryMachineSeam {
    /// クエリを実行する。
    fn query(&mut self, view: &PlaneViewModel);
}

/// クエリマシンを構築して 1 回クエリする（部分着地：マシン実体はシーム）。
pub fn run_query_machine<S: QueryMachineSeam>(seam: &mut S, view: &PlaneViewModel) {
    seam.query(view);
}

/// レイセグメント（終端 4 成分とコード識別子）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaySegmentModel {
    /// 終端ベクトル（成分 3 が長さ成分）。
    pub to: [f32; 4],
    /// MOPP コード識別子。
    pub code: u32,
}

/// 原始図形情報（全て 0、要素インデックスだけ 16）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimitiveInfoModel {
    /// オフセット 0x00。
    pub m_00: i32,
    /// オフセット 0x04。
    pub m_04: i32,
    /// オフセット 0x08。
    pub m_08: i32,
    /// オフセット 0x0c。
    pub m_0c: i32,
    /// オフセット 0x10。
    pub m_10: i32,
    /// 要素インデックス。
    pub element_index: i32,
}

impl PrimitiveInfoModel {
    /// トレース通りの初期値で構築する。
    pub fn new() -> Self {
        PrimitiveInfoModel { m_08: 0, m_0c: 0, m_10: 0, m_00: 0, element_index: 16, m_04: 0 }
    }
}

/// レイクエリ実行のシーム。
pub trait RayCastSeam {
    /// 準備済みクエリでレイキャストを実行する。
    fn execute(&mut self, info: &PrimitiveInfoModel, code: u32, offset_is_zero: bool);
}

/// レイクエリの準備結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayQueryPrepared {
    /// 逆長さ（1 / 終端成分 3）。
    pub inv_length: f32,
    /// 全成分スケール（逆長さ × 外部定数）。
    pub scale: [f32; 4],
    /// レイキャストベクトル（xyz は方向の 2 倍、成分 3 は終端成分 3 の 2 倍）。
    pub raycast_vector: [f32; 4],
    /// 入力識別子（揮発性読み取り経由）。
    pub input: u32,
    /// 出力識別子。
    pub output: u32,
}

/// レイクエリを準備して実行シームへ渡す（部分着地：実行はシーム、外部定数は引数）。
pub fn prepare_ray_query<S: RayCastSeam>(
    seam: &mut S,
    seg: &RaySegmentModel,
    to: &[f32; 4],
    input: u32,
    output: u32,
    scale_constant: f32,
) -> RayQueryPrepared {
    let inv_length = 1.0f32 / seg.to[3];
    let input_copy = input;
    let info = PrimitiveInfoModel::new();
    let scale_value = inv_length * scale_constant;
    let scale = [scale_value; 4];
    let mut dir = [to[0] - seg.to[0], to[1] - seg.to[1], to[2] - seg.to[2], to[3] - seg.to[3]];
    for v in dir.iter_mut() { *v += *v; }
    let mut raycast_vector = dir;
    raycast_vector[3] = to[3] + to[3];
    seam.execute(&info, seg.code, true);
    RayQueryPrepared { inv_length, scale, raycast_vector, input: input_copy, output }
}

/// 球クエリのコード情報。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueryCodeModel {
    /// オフセット 4 成分（成分 3 がスケール）。
    pub offset: [f32; 4],
    /// データ識別子。
    pub data: usize,
}

/// 球クエリ実行のシーム。
pub trait SphereQuerySeam {
    /// 準備済み状態で球クエリを実行する（shift は常に 16）。
    fn execute(&mut self, shift: i32, data: usize, bounds_low: [f32; 4], bounds_high: [f32; 4]);
}

/// 球クエリの準備結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphereQueryPrepared {
    /// 逆スケール（1 / オフセット成分 3）。
    pub inverse_scale: f32,
    /// 球（xyz は差分の 2 倍、成分 3 は元の 2 倍）。
    pub sphere: [f32; 4],
    /// 境界下限（全成分 0）。
    pub bounds_low: [f32; 4],
    /// 境界上限（全成分が scaled）。
    pub bounds_high: [f32; 4],
}

/// 球クエリを準備して実行シームへ渡す（部分着地：実行はシーム、外部定数は引数）。
pub fn prepare_sphere_query<S: SphereQuerySeam>(
    seam: &mut S,
    code: &QueryCodeModel,
    sphere: &[f32; 4],
    hits: usize,
    collector: usize,
    scale_constant: f32,
) -> SphereQueryPrepared {
    let inverse_scale = 1.0f32 / code.offset[3];
    let _ = (hits, collector);
    let scaled = inverse_scale * scale_constant;
    let bounds_low = [0.0f32; 4];
    let bounds_high = [scaled; 4];
    let delta = [
        (sphere[0] - code.offset[0]) * 2.0,
        (sphere[1] - code.offset[1]) * 2.0,
        (sphere[2] - code.offset[2]) * 2.0,
        sphere[3] + sphere[3],
    ];
    seam.execute(16, code.data, bounds_low, bounds_high);
    SphereQueryPrepared { inverse_scale, sphere: delta, bounds_low, bounds_high }
}
