//! ベクトル・行列系の小関数の下書き群。
//! 各関数は台帳トレースの計算順序・定数をそのまま写す。

/// 4成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl V4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    /// 成分ごとの加算後にスカラー倍した相手を加える (addMul4 相当)。
    pub fn add_mul4(&mut self, s: f32, v: &V4) { self.x += s * v.x; self.y += s * v.y; self.z += s * v.z; self.w += s * v.w; }
    /// 差 (setSub4 相当)。
    pub fn sub(a: &V4, b: &V4) -> V4 { V4::new(a.x - b.x, a.y - b.y, a.z - b.z, a.w - b.w) }
    /// 外積 (setCross 相当、w は 0)。
    pub fn cross(a: &V4, b: &V4) -> V4 { V4::new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x, 0.0) }
    /// スカラー倍。
    pub fn mul_scalar(&self, s: f32) -> V4 { V4::new(self.x * s, self.y * s, self.z * s, self.w * s) }
}

/// 3x3 行列 (列ベクトル3本)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct M3 { pub c0: V4, pub c1: V4, pub c2: V4 }
impl M3 {
    /// 対角成分を設定する (他成分は変更しない)。
    pub fn set_diagonal(&mut self, x: f32, y: f32, z: f32) { self.c0.x = x; self.c1.y = y; self.c2.z = z; }
    /// 全成分 0。
    pub fn zeroed() -> Self { Self::default() }
}

// 00981430: src/pair からの成分組み立て。トレース順に代入する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dst81430 { pub u00: f32, pub u04: f32, pub u08: f32, pub u0c: f32, pub u10: f32, pub u14: f32, pub u18: f32, pub u1c: f32, pub u20: f32, pub u24: f32, pub u40: f32, pub u44: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Src81430 { pub u04: f32, pub u08: f32, pub u54: f32, pub u5c: f32, pub u10c: f32, pub u110: f32, pub u11c: f32, pub u120: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Pair81430 { pub u08: f32, pub u0c: f32 }
pub fn f00981430(dst: &mut Dst81430, src: &Src81430, pair: &Pair81430) {
    dst.u00 = src.u10c;
    dst.u04 = src.u11c * src.u10c;
    dst.u08 = src.u110;
    dst.u14 = src.u120;
    dst.u18 = src.u120 * src.u11c;
    dst.u40 = src.u04;
    dst.u44 = src.u08;
    dst.u1c = src.u54 * src.u110;
    dst.u20 = src.u08;
    dst.u24 = src.u5c * src.u110;
    dst.u0c = pair.u08;
    dst.u10 = pair.u0c;
}

// 00990a90: 符号なし差の最上位ビットの和。
pub fn f00990a90(a: u16, pivot: u16, k_value: u16) -> i32 {
    // C の整数昇格: unsigned short 同士の引き算は int で行われ、(unsigned) 化後の >>31 は負なら 1。
    let s1 = ((a as i32 - pivot as i32) as u32) >> 31;
    let s2 = ((k_value as i32 - pivot as i32) as u32) >> 31;
    (s1 + s2) as i32
}

// 00990de0: 符号反転と逆数*65532 の合成。
pub struct Obj90de0 { pub u40: f32, pub u44: f32, pub u48: f32, pub u4c: f32, pub u60: f32, pub u64: f32, pub u68: f32 }
pub fn f00990de0(o: &Obj90de0, out1: &mut [f32; 4], out2: &mut [f32; 4]) {
    out1[0] = -o.u40; out1[1] = -o.u44; out1[2] = -o.u48; out1[3] = -o.u4c;
    out2[0] = 1.0 / o.u60; out2[1] = 1.0 / o.u64; out2[2] = 1.0 / o.u68;
    out2[0] *= 65532.0; out2[1] *= 65532.0; out2[2] *= 65532.0; out2[3] = 65532.0;
    out2[0] += out1[0]; out2[1] += out1[1]; out2[2] += out1[2]; out2[3] += out1[3];
}

// 0099d4a0 / 0099e210: 1/mC0 を対角に。
pub fn f0099d4a0(mc0: f32, out: &mut M3) { let v = 1.0 / mc0; out.set_diagonal(v, v, v); }
pub fn f0099e210(mc0: f32, out: &mut M3) { f0099d4a0(mc0, out) }
// 0099e370 / 0099e3c0: mC0 をそのまま対角に。
pub fn f0099e370(mc0: f32, out: &mut M3) { out.set_diagonal(mc0, mc0, mc0); }
pub fn f0099e3c0(mc0: f32, out: &mut M3) { f0099e370(mc0, out) }
// 0099e1b0: 1/m_c0 を4成分ベクトル経由で対角に (0099dc20 の対角部分も同形)。
pub fn f0099e1b0(mc0: f32, out: &mut M3) { let s = 1.0 / mc0; let v = V4::new(s, s, s, s); out.set_diagonal(v.x, v.y, v.z); }
pub fn diag_recip3(c0: f32, c4: f32, c8: f32, out: &mut M3) { out.set_diagonal(1.0 / c0, 1.0 / c4, 1.0 / c8); }

// 0099d650: 対角 t.w の行列 (他は 0)。q[0],q[5],q[10] へ t.w。
pub fn f0099d650(unk_c0: f32, out: &mut [f32; 12]) {
    for v in out.iter_mut() { *v = 0.0; }
    out[0] = unk_c0; out[5] = unk_c0; out[10] = unk_c0;
}

// 0099d6a0 / 0099e410: インパルス適用。invMass = inv_inertia.w、相対位置の外積を角速度へ。
pub struct BodyImpulse { pub lin_vel: V4, pub ang_vel: V4, pub com: V4, pub inv_inertia: V4 }
pub fn apply_impulse(b: &mut BodyImpulse, imp: &V4, pos: &V4) {
    let inv_mass = b.inv_inertia.w;
    b.lin_vel.add_mul4(inv_mass, imp);
    let rel = V4::sub(pos, &b.com);
    let c = V4::cross(&rel, imp);
    // 元は m_angVel.addMul4(m_invInertia(行列), c): 行列は seam として成分ごとの inv_inertia を使う近似ではなく、
    // 呼び出し側が行列適用済みベクトルを渡す形に分離するため、ここでは行列適用を引数の inv_inertia 対角で表す。
    let scaled = V4::new(b.inv_inertia.x * c.x, b.inv_inertia.y * c.y, b.inv_inertia.z * c.z, b.inv_inertia.w * c.w);
    b.ang_vel.add_mul4(1.0, &scaled);
}

// 0099d7d0: 蓄積器への加重加算。
pub fn f0099d7d0(c: &[f32; 4], values: &[f32; 4], acc: &mut [f32; 4]) {
    acc[0] = c[0] * values[0] + acc[0];
    acc[1] = c[1] * values[1] + acc[1];
    acc[2] = c[2] * values[2] + acc[2];
    acc[3] = c[3] * values[3] + acc[3];
}
// 0099d830: x(=unkCC) * (s*v) を蓄積。
pub fn f0099d830(x: f32, s: f32, v: &[f32; 4], acc: &mut [f32; 4]) {
    let t = [s * v[0], s * v[1], s * v[2], s * v[3]];
    acc[0] += x * t[0]; acc[1] += x * t[1]; acc[2] += x * t[2]; acc[3] += x * t[3];
}
// 0099dca0 / 0099e5a0: factor * (s*v) を output へ加算。
pub fn f0099dca0(factor: f32, s: f32, v: &V4, output: &mut V4) {
    let t = v.mul_scalar(s);
    output.x += factor * t.x; output.y += factor * t.y; output.z += factor * t.z; output.w += factor * t.w;
}
pub fn f0099e5a0(factor: f32, s: f32, v: &V4, output: &mut V4) { f0099dca0(factor, s, v, output) }

// 0099d9c0: 逆対角行列。inv.y=1/ix, inv.z=1/iy, inv.w=1/iz を c0.x/c1.y/c2.z へ。
pub fn f0099d9c0(ix: f32, iy: f32, iz: f32, out: &mut M3) {
    let inv = V4::new(0.0, 1.0 / ix, 1.0 / iy, 1.0 / iz);
    *out = M3::zeroed();
    out.c0.x = inv.y; out.c1.y = inv.z; out.c2.z = inv.w;
}
// 0099daa0: 対角行列 (12成分、m[0],m[5],m[10])。
pub fn f0099daa0(dx: f32, dy: f32, dz: f32, out: &mut [f32; 12]) {
    for v in out.iter_mut() { *v = 0.0; }
    out[0] = dx; out[5] = dy; out[10] = dz;
}
// 0099da40: Set(1/v0, 1/v5, 1/v10, w) の4値を返す。
pub fn f0099da40(values: &[f32; 11], w: f32) -> [f32; 4] { [1.0 / values[0], 1.0 / values[5], 1.0 / values[10], w] }
// 0099db60: 列ごとのスカラー倍 (行列適用 seam は呼び出し側)。
pub fn scale_columns(v: &[f32; 3], cols: &[V4; 3]) -> [V4; 3] { [cols[0].mul_scalar(v[0]), cols[1].mul_scalar(v[1]), cols[2].mul_scalar(v[2])] }

// 0099d8c0 / 0099dd80 / 0099e680 / 0099d910 / 0099dd30 / 0099e630:
// 「scale したベクトルを Apply seam へ渡す」共通形。seam は引数で受ける。
pub fn scaled_apply(scale: f32, input: &V4, apply: &mut dyn FnMut(&V4)) {
    let out = input.mul_scalar(scale);
    apply(&out);
}
pub fn scaled_apply_arg(scale: f32, input: &V4, arg: i32, apply: &mut dyn FnMut(&V4, i32)) {
    let t = input.mul_scalar(scale);
    apply(&t, arg);
}

// 0099fea0: テーブル参照による変換。テーブル (index/rows/scale) は未モデル化データのため引数 seam。
pub fn f0099fea0(src: &[u16], index: &[usize], rows: &[V4], scale: &[f32], dst: &mut [V4]) {
    // 元は i = count-1 から 0 へ逆順、src/dst は前進する。
    let count = src.len();
    for i in (0..count).rev() {
        let s_idx = src[i] as usize;
        let m = &rows[index[s_idx]];
        let mut d = *m;
        let s = scale[s_idx];
        d.x += rows[3].x * s; d.y += rows[3].y * s; d.z += rows[3].z * s; d.w += rows[3].w * s;
        d.w = f32::from_bits((src[i] as u32) | 0x3f00_0000);
        dst[i] = d;
        let _ = i;
    }
}
