//! 物理ステージング領域の下書き（拘束・形状・共分散）。
//!
//! バイトコード書き出し、円柱頂点の復号、共分散と平均の蓄積、
//! ねじれ制限の初期化を台帳トレースどおりに写す。
//! ソルバ本体や監視トレース等は名前つきシームにする。

pub type V4 = [f32; 4];

fn dot3(a: V4, b: V4) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross3(a: V4, b: V4) -> V4 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0], 0.0]
}
fn len3(a: V4) -> f32 { dot3(a, a).sqrt() }
fn add4(a: V4, b: V4) -> V4 { [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]] }
fn sub4(a: V4, b: V4) -> V4 { [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]] }
fn mul4(a: V4, s: f32) -> V4 { [a[0] * s, a[1] * s, a[2] * s, a[3] * s] }

/// バイトコード書き出し器。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeWriter {
    /// 命令列。
    pub ops: Vec<u8>,
    /// 定数列。
    pub consts: Vec<V4>,
    /// バイト数カウンタ。
    pub bytes: u32,
    /// 命令数カウンタ。
    pub ops_count: u32,
    /// ワード数カウンタ。
    pub words: u32,
}

impl CodeWriter {
    /// 定数読み込み命令の書き出し：命令 0x15、レジスタ、定数を順に積み、
    /// カウンタを bytes+=0x40 / ops_count+=1 / words+=2 し、定数添字を返す。
    pub fn emit_const_load(&mut self, reg: u8, value: f32) -> usize {
        self.ops.push(0x15);
        self.ops.push(reg);
        let index = self.consts.len();
        self.consts.push([value, 0.0, 0.0, 0.0]);
        self.bytes += 0x40;
        self.ops_count += 1;
        self.words += 2;
        index
    }
}

/// 鎖拘束の走査計画（拘束数、蓄積器オフセット列、ヤコビアンの進み量）。
#[derive(Clone, Debug, PartialEq)]
pub struct ChainPlan {
    pub num_constraints: i32,
    pub accumulator_offsets: Vec<i32>,
    pub jacobian_advance: i32,
}

/// 鎖拘束クエリの骨格：実体列を辿り、蓄積器を積み、ヤコビアンを 0x90 ずつ進める。
/// ピボット変換とヤコビアン構築はシーム（反復ごとに呼ばれる）。
pub fn ball_socket_chain_plan(
    solver_data: &[i32],
    mut on_pair: impl FnMut(i32),
) -> ChainPlan {
    let num_constraints = solver_data.len() as i32 - 1;
    let mut offsets = Vec::new();
    if !solver_data.is_empty() {
        offsets.push(solver_data[0]);
    }
    let mut advance = 0;
    for i in 0..num_constraints.max(0) {
        offsets.push(solver_data[(i + 1) as usize]);
        on_pair(i);
        advance += 0x90;
    }
    ChainPlan { num_constraints, accumulator_offsets: offsets, jacobian_advance: advance }
}

/// 監視トレース付き呼び出しの骨格記録。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonitorTrace {
    pub depth: i32,
    pub cleared_slots: u32,
    pub wrote_entry: bool,
    pub wrote_exit: bool,
}

/// 監視付き呼び出し：容量があれば入場マーカー、深さを増やして本体シーム、
/// 深さを戻し、フラグが立っていればスロットを消去、退場マーカー。
pub fn monitored_call(
    entry_capacity_ok: bool,
    exit_capacity_ok: bool,
    flag: &mut u8,
    body: impl FnOnce(),
) -> MonitorTrace {
    let mut t = MonitorTrace { wrote_entry: entry_capacity_ok, ..Default::default() };
    t.depth += 1;
    body();
    t.depth -= 1;
    if *flag != 0 {
        t.cleared_slots += 1;
    }
    t.wrote_exit = exit_capacity_ok;
    t
}

/// 拡張メッシュのキー復号：上位ビットが形状フラグ、続くビットが部分添字、
/// 残りが端末添字。
pub fn decode_mesh_key(key: u32, num_bits: u32) -> (bool, u32, u32) {
    let is_shape = (key & 0x8000_0000) != 0;
    let subpart = (key & 0x7fff_ffff) >> (32 - num_bits);
    let terminal = key & (!0u32 >> num_bits);
    (is_shape, subpart, terminal)
}

/// 円柱頂点の復号結果（位置と元の識別子）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CylinderVertex {
    pub position: V4,
    pub id: u16,
}

/// 円柱頂点列の変換：識別子列を後ろから処理するが書き先も同順で進むため、
/// 結果は入力順と一致する。各識別子から基底添字・符号・角度係数を復号する。
/// 角度刻み定数は台帳外の定数のため引数シームとする。
pub fn cylinder_vertices(
    ids: &[u16],
    perp1: V4,
    perp2: V4,
    radius: f32,
    cap_a: V4,
    cap_b: V4,
    angle_step: f32,
) -> Vec<CylinderVertex> {
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let base_index = ((id >> 7) & 1) as usize;
        let sign0 = (id >> 6) & 1;
        let sign1 = (id >> 5) & 1;
        let f = ((id & 0xf) as f32 + 0.5) * angle_step;
        let c = (1.0f32 - f * f).sqrt();
        let (mut a, mut b) = if (id & 0x10) != 0 { (f, c) } else { (c, f) };
        if sign0 == 0 { a = -a; }
        if sign1 == 0 { b = -b; }
        let vec = mul4(add4(mul4(perp2, a), mul4(perp1, b)), radius);
        // 頂点選択は (1 - baseIndex): 0 のとき頂点1、1 のとき頂点0
        let origin = if base_index == 0 { cap_a } else { cap_b };
        out.push(CylinderVertex { position: add4(origin, vec), id });
    }
    out
}

/// 共分散と平均の計算結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CovarianceResult {
    /// 共分散行列（3x3、行優先）。
    pub cov: [[f32; 3]; 3],
    /// 平均。
    pub mu: V4,
}

/// 三角形列からの共分散・平均：面積重み付きで蓄積し、
/// 総面積が 0 以下なら平均ゼロ・共分散単位行列を返す。
/// 摂動時の乱数はシームから取る。
pub fn covariance_and_mean(
    vertices: &[f32],
    striding_bytes: usize,
    perturb: bool,
    mut rand01: impl FnMut() -> f32,
) -> CovarianceResult {
    let stride_floats = (striding_bytes / 4).max(3);
    let num_tris = vertices.len() / (stride_floats * 3);
    let mut cov = [[0.0f32; 3]; 3];
    let mut mh: V4 = [0.0, 0.0, 0.0, 0.0];
    let mut ah = 0.0f32;
    let mut centroids: Vec<V4> = Vec::with_capacity(num_tris);
    let get = |_k: usize, tri: usize, nth: usize| -> V4 {
        let base = (tri * 3 + nth) * stride_floats;
        [vertices[base], vertices[base + 1], vertices[base + 2], 0.0]
    };
    for k in 0..num_tris {
        let p = get(0, k, 0);
        let q = get(0, k, 1);
        let r = get(0, k, 2);
        let (vec_a, vec_b) = if perturb {
            let rand = [rand01(), rand01(), rand01(), 0.0];
            let va = sub4(add4(mul4(rand, 0.01), p), q);
            (va, sub4(p, r))
        } else {
            (sub4(p, q), sub4(p, r))
        };
        let ak = len3(cross3(vec_a, vec_b)) * 0.5;
        if ak > 0.0 {
            ah += ak;
            let centroid = mul4(add4(add4(p, q), r), 1.0 / 3.0);
            centroids.push(centroid);
            mh = add4(mh, mul4(centroid, ak));
            for i in 0..3 {
                for j in 0..3 {
                    cov[i][j] += (centroid[i] * 9.0 * centroid[j] + p[i] * p[j] + q[i] * q[j] + r[i] * r[j]) * ak;
                }
            }
        } else {
            let centroid = mul4(add4(add4(p, q), r), 1.0 / 3.0);
            centroids.push(centroid);
            for i in 0..3 {
                for j in 0..3 {
                    cov[i][j] += p[i] * p[j] + q[i] * q[j] + r[i] * r[j];
                }
            }
        }
    }
    if ah <= 0.0 {
        return CovarianceResult {
            cov: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            mu: [0.0, 0.0, 0.0, 0.0],
        };
    }
    mh = mul4(mh, 1.0 / ah);
    for i in 0..3 {
        for j in 0..3 {
            cov[i][j] = cov[i][j] / 12.0 - mh[i] * mh[j] * ah;
        }
    }
    CovarianceResult { cov, mu: mh }
}

/// 変換形状の頂点変換：子形状シームで頂点化→変換シームで写す、の順。
pub fn transform_shape_vertices(
    ids: &[u16],
    child: impl FnOnce(&[u16]) -> Vec<V4>,
    transform: impl FnOnce(Vec<V4>) -> Vec<V4>,
) -> Vec<V4> {
    let verts = child(ids);
    transform(verts)
}

/// 平面対の二重評価：正負表（シーム）から面を組み立て評価シームを2回呼ぶ。
pub fn evaluate_plane_pair(
    ty: usize,
    neg_table: &[u32],
    pos_table: &[u32],
    mut eval: impl FnMut(u32, u32),
) {
    let neg = neg_table[ty];
    let pos = pos_table[ty];
    eval(pos, neg);
    eval(neg, pos);
}

/// 拘束ブロックの組み立て記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstraintBlock {
    /// 第1基底。
    pub first: i64,
    /// 第2基底。
    pub second: i64,
    /// 情報フィールドa。
    pub a: i32,
    /// 情報フィールドb。
    pub b: i32,
    /// 自側エントリ。
    pub third: i64,
}

/// ブロック組み立て：他側基底→自側基底→a→b→自側エントリの順で詰める。
pub fn build_constraint_block(
    self_base: i64, other_base: i64, a: i32, b: i32, self_entry: i64,
) -> ConstraintBlock {
    ConstraintBlock { first: other_base, second: self_base, a, b, third: self_entry }
}

/// ねじれ制限の情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwistLimitInfo {
    /// 拘束方向（ねじれ軸列）。
    pub constrained_dof_w: V4,
    /// 最小角。
    pub min: f32,
    /// 最大角。
    pub max: f32,
    /// 計算された角度。
    pub computed_angle: f32,
    /// tau（入力tau×係数×tau上限の二乗）。
    pub tau: f32,
}

/// ねじれ制限の初期化：相対角シームから (角度, tau上限) を得て tau を合成する。
pub fn twist_limit_init(
    twist_axis_col: V4,
    min_angle: f32,
    max_angle: f32,
    in_tau: f32,
    tau_factor: f32,
    relative_angle: impl FnOnce() -> (f32, f32),
) -> TwistLimitInfo {
    let (angle, tau_max) = relative_angle();
    TwistLimitInfo {
        constrained_dof_w: twist_axis_col,
        min: min_angle,
        max: max_angle,
        computed_angle: angle,
        tau: in_tau * tau_factor * tau_max * tau_max,
    }
}

/// モータ走査の記録。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MotorScan {
    /// 処理したモータ数。
    pub processed: u32,
    /// 読み飛ばした結果数。
    pub skipped: u32,
    /// 初期化された軸数。
    pub initialized_axes: u32,
}

/// ラグドールモータ走査の骨格：無効なら結果3つを読み飛ばす。
/// 有効時は軸ごとに、モータなしなら結果1つを読み飛ばし、
/// ありなら未初期化軸の初期化を数えて処理する（計算本体はシーム）。
pub fn ragdoll_motor_scan(
    enabled: bool,
    motors_present: [bool; 3],
    initialized: &mut [bool; 3],
) -> MotorScan {
    let mut scan = MotorScan::default();
    if !enabled {
        scan.skipped += 3;
        return scan;
    }
    for i in 0..3 {
        if motors_present[i] {
            if !initialized[i] {
                initialized[i] = true;
                scan.initialized_axes += 1;
            }
            scan.processed += 1;
        } else {
            scan.skipped += 1;
        }
    }
    scan
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn emit_const() {
        let mut w = CodeWriter::default();
        let idx = w.emit_const_load(3, 2.5);
        assert_eq!(idx, 0);
        assert_eq!(w.ops, vec![0x15, 3]);
        assert_eq!(w.consts, vec![[2.5, 0.0, 0.0, 0.0]]);
        assert_eq!((w.bytes, w.ops_count, w.words), (0x40, 1, 2));
    }
    #[test]
    fn decode_key() {
        // num_bits=8: subpart は上位8bit(符号除く), terminal は下位24bit
        let (shape, sub, term) = decode_mesh_key(0x8123_4567, 8);
        assert!(shape);
        assert_eq!(sub, 0x01);
        assert_eq!(term, 0x0023_4567);
    }
    #[test]
    fn covariance_single_triangle() {
        // 面積 0.5 の直角三角形: 重心 (1/3,1/3,0)
        let verts = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let r = covariance_and_mean(&verts, 12, false, || 0.0);
        assert!((r.mu[0] - 1.0 / 3.0).abs() < 1e-6);
        assert!((r.mu[1] - 1.0 / 3.0).abs() < 1e-6);
    }
    #[test]
    fn covariance_degenerate() {
        let verts = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
        let r = covariance_and_mean(&verts, 12, false, || 0.0);
        assert_eq!(r.mu, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(r.cov[0][0], 1.0);
    }
    #[test]
    fn twist_tau() {
        let info = twist_limit_init([1.0, 0.0, 0.0, 0.0], -0.5, 0.5, 2.0, 3.0, || (0.25, 2.0));
        assert_eq!(info.tau, 24.0);
        assert_eq!(info.computed_angle, 0.25);
    }
    #[test]
    fn motor_scan() {
        let mut init = [false; 3];
        let s = ragdoll_motor_scan(false, [true; 3], &mut init);
        assert_eq!(s.skipped, 3);
        let s = ragdoll_motor_scan(true, [true, false, true], &mut init);
        assert_eq!((s.processed, s.skipped, s.initialized_axes), (2, 1, 2));
    }
    #[test]
    fn cylinder_decode() {
        // id=0: base0, signなし→a,b負, f=0.5*step
        let out = cylinder_vertices(&[0], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], 2.0, [0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], 0.5);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].id, 0);
        // f=0.25, c=sqrt(1-0.0625)=0.9682458, a=-c, b=-f
        assert!((out[0].position[0] - (-0.5)).abs() < 1e-6);
        assert!((out[0].position[1] - (-1.9364917)).abs() < 1e-5);
    }
}