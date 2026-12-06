//! B043: ソルバ内部の小さな計算群（台帳 G277 行群）。
//!
//! 一致基準は計算トレース（代入順序・定数・カーソル前進量）。

/// 4成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SolverVec4 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

impl SolverVec4 {
    /// 代入: 全成分を相手からコピーする。
    pub fn assign(&mut self, other: &SolverVec4) {
        self.x = other.x;
        self.y = other.y;
        self.z = other.z;
        self.w = other.w;
    }

    /// 減算: x/y/z のみ書き換え、w は変更しない。
    pub fn subtract_from(&mut self, a: &SolverVec4, b: &SolverVec4) {
        self.x = a.x - b.x;
        self.y = a.y - b.y;
        self.z = a.z - b.z;
    }
}

/// 内部値 v から出力ペアを作る: out[0] = v * 8、out[1] = v。
pub fn solver_output_pair(v: i32) -> [i32; 2] {
    let mut out = [0i32; 2];
    out[1] = v;
    out[0] = v * 8;
    out
}

/// 行列（4成分×3行）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SolverMatrix3x4 {
    /// 行0。
    pub r0: SolverVec4,
    /// 行1。
    pub r1: SolverVec4,
    /// 行2。
    pub r2: SolverVec4,
}

/// 基底行列の生成: 行0・行1 を元からコピーし、行2 を単位基底
/// (1,0,0,0) → (0,1,0,0) → (0,0,1,0) と差し替えて3回シームを呼ぶ。
/// 最後に元のカウントを 3 増やす。
pub fn generate_basis_matrices(
    source_r0: SolverVec4,
    source_r1: SolverVec4,
    source_count: &mut i32,
    emit: &mut dyn FnMut(&SolverMatrix3x4),
) {
    let mut m = SolverMatrix3x4 {
        r0: source_r0,
        r1: source_r1,
        r2: SolverVec4::default(),
    };
    m.r2.w = 0.0;
    m.r2.z = 0.0;
    m.r2.y = 0.0;
    m.r2.x = 1.0;
    emit(&m);
    m.r2.x = 0.0;
    m.r2.y = 1.0;
    emit(&m);
    m.r2.y = 0.0;
    m.r2.z = 1.0;
    emit(&m);
    *source_count += 3;
}

/// ソルバ情報の読み出し: 先頭4要素は対象フィールド列、[4] は自アドレス+0xc、[5] は 0xc。
pub fn solver_info_array(base_address: usize, fields: [i32; 4]) -> [i32; 6] {
    let mut out = [0i32; 6];
    out[4] = (base_address + 0xc) as i32;
    out[0] = 0;
    out[1] = 0;
    out[2] = 0;
    out[3] = 0;
    out[5] = 0xc;
    out[0] = fields[0];
    out[1] = fields[1];
    out[2] = fields[2];
    out[3] = fields[3];
    out
}

/// アイテム列のバイトオフセット: index * 4。
pub fn solver_item_offset(index: usize) -> usize {
    index * 4
}

/// スキーマ情報（バイトサイズを持つ）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SchemaInfo {
    /// スキーマのバイトサイズ。
    pub schema_byte_size: i32,
}

impl SchemaInfo {
    /// 生成: バイトサイズへ 16 を加える（アトム初期化シームは呼び出し側）。
    pub fn new_with_atom_init(&mut self) {
        self.schema_byte_size = self.schema_byte_size.wrapping_add(16);
    }
}

/// 制約データ保持体: 先頭 0x18 バイトのパディングの後ろに制約データを持つ。
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintDataOwner {
    /// パディング。
    pub pad: [u8; 0x18],
    /// 制約データ。
    pub constraint_data: u32,
}

impl ConstraintDataOwner {
    /// 制約データへの参照を返す。
    pub fn constraint_data(&self) -> u32 {
        self.constraint_data
    }
}

/// ヤコビアン構築の情報。
#[derive(Clone, Copy, Debug, Default)]
pub struct JacobianInfo {
    /// スケール（0.5 固定）。
    pub scale: f32,
    /// データ列の第1値。
    pub f0: f32,
    /// データ列の第2値。
    pub f1: f32,
}

/// ソルバ状態（ヤコビアン数を持つ）。
#[derive(Clone, Debug, Default)]
pub struct SolverState {
    /// ヤコビアンの数。
    pub num_jacobians: i32,
    /// 4成分ベクトル列（インデックス計算の対象）。
    pub vectors: Vec<SolverVec4>,
}

/// ヤコビアン構築ステップ。
///
/// スキーマカーソルを 4 バイトずつ2回進めて index_a / index_b を読み、
/// scale = 0.5 とし、ベクトル列の (a+5, a+8, b+5, b+8) を計算シームへ渡す。
/// データカーソルからは f0 = 先頭、カーソルを 4 要素進め、f1 = 元の第2要素を読む。
/// 登録シームの後にヤコビアン数を 1 増やす。
pub fn build_jacobian_step(
    schema_cursor: &mut &[i32],
    data_cursor: &mut &[f32],
    state: &mut SolverState,
    compute: &mut dyn FnMut(&SolverVec4, &SolverVec4, &SolverVec4, &SolverVec4, &mut JacobianInfo),
    register: &mut dyn FnMut(&JacobianInfo),
) {
    let index_a = schema_cursor[0];
    *schema_cursor = &schema_cursor[1..];
    let index_b = schema_cursor[0];
    *schema_cursor = &schema_cursor[1..];
    let mut info = JacobianInfo { scale: 0.5, f0: 0.0, f1: 0.0 };
    let vecs = &state.vectors;
    compute(
        &vecs[(index_a + 5) as usize],
        &vecs[(index_a + 8) as usize],
        &vecs[(index_b + 5) as usize],
        &vecs[(index_b + 8) as usize],
        &mut info,
    );
    let data = *data_cursor;
    info.f0 = data[0];
    *data_cursor = &data[4..];
    info.f1 = data[1];
    register(&info);
    state.num_jacobians += 1;
}

/// ストリーム項目。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamItem {
    /// レコード番号（ストリーム値 + 5）。
    pub record_index: i32,
    /// 値。
    pub value: f32,
    /// フラグ（1 固定）。
    pub flag: i32,
    /// 宛先（基準 + カウンタ * 8）。
    pub dest: i32,
}

/// ストリーム項目の構築ステップ。
///
/// 宛先基準を先に読み、ストリームを 1 進め、値カーソル先頭の値を取り
/// カーソルを 4 要素進める。項目を送信シームへ渡した後、カウンタを 1 増やす。
pub fn build_stream_item(
    stream: &mut &[i32],
    cursor: &mut &[f32],
    dest_base: i32,
    pool_count: &mut i32,
    submit: &mut dyn FnMut(&StreamItem),
) {
    let base = dest_base;
    *stream = &stream[1..];
    let record_index = stream[0] + 5;
    let cur = *cursor;
    let v = cur[0];
    *cursor = &cur[4..];
    let item = StreamItem {
        record_index,
        value: v,
        flag: 1,
        dest: base + *pool_count * 8,
    };
    submit(&item);
    *pool_count += 1;
}

/// モーター結果（2つの浮動値）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorResults {
    /// 結果A。
    pub a: f32,
    /// 結果B。
    pub b: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_pair_scales() {
        assert_eq!(solver_output_pair(3), [24, 3]);
        assert_eq!(solver_output_pair(-2), [-16, -2]);
    }

    #[test]
    fn subtract_keeps_w() {
        let mut out = SolverVec4 { x: 0.0, y: 0.0, z: 0.0, w: 9.0 };
        let a = SolverVec4 { x: 5.0, y: 3.0, z: 1.0, w: 7.0 };
        let b = SolverVec4 { x: 2.0, y: 1.0, z: 4.0, w: 8.0 };
        out.subtract_from(&a, &b);
        assert_eq!(out, SolverVec4 { x: 3.0, y: 2.0, z: -3.0, w: 9.0 });
    }

    #[test]
    fn basis_matrices_cycle() {
        let mut count = 10;
        let mut seen = Vec::new();
        let mut emit = |m: &SolverMatrix3x4| seen.push(m.r2);
        generate_basis_matrices(
            SolverVec4 { x: 1.0, ..Default::default() },
            SolverVec4::default(),
            &mut count,
            &mut emit,
        );
        assert_eq!(count, 13);
        assert_eq!(seen[0], SolverVec4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 });
        assert_eq!(seen[1], SolverVec4 { x: 0.0, y: 1.0, z: 0.0, w: 0.0 });
        assert_eq!(seen[2], SolverVec4 { x: 0.0, y: 0.0, z: 1.0, w: 0.0 });
    }

    #[test]
    fn info_array_layout() {
        let out = solver_info_array(0x1000, [1, 2, 3, 4]);
        assert_eq!(out, [1, 2, 3, 4, 0x100c, 0xc]);
    }

    #[test]
    fn schema_size_grows_by_16() {
        let mut s = SchemaInfo { schema_byte_size: 32 };
        s.new_with_atom_init();
        assert_eq!(s.schema_byte_size, 48);
    }

    #[test]
    fn jacobian_step_advances() {
        let schema: &[i32] = &[2, 3, 99];
        let data: &[f32] = &[10.0, 20.0, 30.0, 40.0, 50.0];
        let mut schema_c: &[i32] = schema;
        let mut data_c: &[f32] = data;
        let mut state = SolverState {
            num_jacobians: 0,
            vectors: vec![SolverVec4::default(); 16],
        };
        let mut got = None;
        let mut compute = |_a: &SolverVec4, _b: &SolverVec4, _c: &SolverVec4, _d: &SolverVec4, _i: &mut JacobianInfo| {};
        let mut register = |info: &JacobianInfo| got = Some(*info);
        build_jacobian_step(&mut schema_c, &mut data_c, &mut state, &mut compute, &mut register);
        assert_eq!(schema_c, &[99]);
        assert_eq!(data_c, &[50.0]);
        let info = got.unwrap();
        assert_eq!(info.scale, 0.5);
        assert_eq!(info.f0, 10.0);
        assert_eq!(info.f1, 20.0);
        assert_eq!(state.num_jacobians, 1);
    }

    #[test]
    fn stream_item_step() {
        let stream: &[i32] = &[0, 7, 1];
        let data: &[f32] = &[3.5, 0.0, 0.0, 0.0, 9.0];
        let mut s: &[i32] = stream;
        let mut c: &[f32] = data;
        let mut count = 2;
        let mut got = None;
        let mut submit = |it: &StreamItem| got = Some(*it);
        build_stream_item(&mut s, &mut c, 100, &mut count, &mut submit);
        let it = got.unwrap();
        assert_eq!(it.record_index, 12);
        assert_eq!(it.value, 3.5);
        assert_eq!(it.flag, 1);
        assert_eq!(it.dest, 116);
        assert_eq!(count, 3);
        assert_eq!(c, &[9.0]);
    }
}
