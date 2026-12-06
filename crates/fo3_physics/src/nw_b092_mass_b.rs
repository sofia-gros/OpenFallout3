//! B092 ドラフト (形状ディスパッチによる質量特性系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_mass_a::MassProperties;
use crate::nw_b092_types::*;

/// VA 00973640: 点群 (ストライド読み) から凸包質量特性を求める。
/// mass <= 0 なら 1。点群を集め、記述シーム・形状化シーム・特性化
/// シームを順に呼び、最後に出力の mass を設定して 0 を返す。
pub fn mass_properties_from_points(
    input: &[f32],
    stride_bytes: usize,
    count: usize,
    mass: f32,
    points_out: &mut Vec<V4>,
    mut build_geometry: impl FnMut(&[V4]),
    mut compute: impl FnMut(f32, &mut MassProperties),
    output: &mut MassProperties,
) -> i32 {
    if mass <= 0.0 {
        return 1;
    }
    points_out.clear();
    let stride_floats = stride_bytes / 4;
    for i in 0..count {
        let base = i * stride_floats;
        points_out.push(V4::new(input[base], input[base + 1], input[base + 2], 0.0));
    }
    build_geometry(points_out);
    compute(mass, output);
    output.mass = mass;
    0
}

/// VA 00975790 のメッシュ入力。
pub struct MeshInput<'a> {
    pub vertices: &'a [V4],
    pub triangles: &'a [(u32, u32, u32)],
}

/// VA 00975790 の三角形部品シームの戻り値。
#[derive(Clone, Copy, Debug, Default)]
pub struct TrianglePart {
    pub center: V4,
    pub tensor: Mat3Like,
}

/// 3x3 行列の素朴表現 (mass_a::Mat3 への変換用)。
pub type Mat3Like = [[f32; 3]; 3];

/// VA 00975790: メッシュの質量特性。mass <= 0 または density <= 0 で 1。
/// 重み列を用意し (byArea なら面積の半分、微小なら大域定数シーム値、
/// そうでなければ 1)、合計で割った部品質量で三角形部品シームを呼び、
/// 重心を加重加算し、最後に重心を 1/mass 倍して慣性補正シームを呼ぶ。
/// 微小判定の閾値と微小重みはシーム引数。
#[allow(clippy::too_many_arguments)]
pub fn mass_properties_from_mesh(
    mesh: &MeshInput,
    density: f32,
    by_area: bool,
    mass: f32,
    tiny_threshold: f32,
    tiny_weight: f32,
    triangle_part: impl Fn(V4, V4, V4, f32, f32) -> TrianglePart,
    mut shift_tensor: impl FnMut(&V4, f32, &mut Mat3Like),
    mut accumulate_tensor: impl FnMut(&Mat3Like),
    mut finalize_center: impl FnMut(&V4, f32),
    out: &mut MassProperties,
) -> i32 {
    if mass <= 0.0 {
        return 1;
    }
    if density <= 0.0 {
        return 1;
    }
    let count = mesh.triangles.len();
    let mut weights = vec![0.0f32; count];
    let mut sum = 0.0f32;
    for i in 0..count {
        let tri = mesh.triangles[i];
        let a = mesh.vertices[tri.0 as usize];
        let b = mesh.vertices[tri.1 as usize];
        let c = mesh.vertices[tri.2 as usize];
        let d = V4::sub4(c, b);
        let e = V4::sub4(a, b);
        let cross = V4::cross(d, e);
        let length = cross.length3();
        if by_area {
            if length < tiny_threshold {
                weights[i] = tiny_weight;
            } else {
                weights[i] = length * 0.5;
            }
        } else {
            weights[i] = 1.0;
        }
        sum += weights[i];
    }
    let mut center_out = V4::new(0.0, 0.0, 0.0, 0.0);
    for j in 0..count {
        let tri = mesh.triangles[j];
        let a = mesh.vertices[tri.0 as usize];
        let b = mesh.vertices[tri.1 as usize];
        let c = mesh.vertices[tri.2 as usize];
        let part_mass = weights[j] * mass / sum;
        let part = triangle_part(a, b, c, part_mass, density);
        let mut shifted = part.tensor;
        center_out.x += part.center.x * part_mass;
        center_out.y += part.center.y * part_mass;
        center_out.z += part.center.z * part_mass;
        center_out.w += part.center.w * part_mass;
        let center = part.center;
        shift_tensor(&center, part_mass, &mut shifted);
        accumulate_tensor(&shifted);
    }
    out.mass = mass;
    let inverse = 1.0 / mass;
    center_out = center_out.mul4(inverse);
    out.center_of_mass = center_out;
    finalize_center(&center_out, mass);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_mass_paths() {
        let input = [1.0, 2.0, 3.0, 99.0, 4.0, 5.0, 6.0, 99.0];
        let mut pts = Vec::new();
        let mut out = MassProperties::default();
        // stride 16 バイト = 4 float。
        let rc = mass_properties_from_points(
            &input,
            16,
            2,
            2.0,
            &mut pts,
            |_p| {},
            |_m, _o| {},
            &mut out,
        );
        assert_eq!(rc, 0);
        assert_eq!(
            pts,
            vec![V4::new(1.0, 2.0, 3.0, 0.0), V4::new(4.0, 5.0, 6.0, 0.0)]
        );
        assert_eq!(out.mass, 2.0);
        let mut out2 = MassProperties::default();
        assert_eq!(
            mass_properties_from_points(&input, 16, 2, 0.0, &mut pts, |_| {}, |_, _| {}, &mut out2),
            1
        );
    }

    #[test]
    fn mesh_mass_center() {
        // 1 三角形、byArea=false で重み 1、部品重心 (1,0,0) を返すシーム。
        let verts = [
            V4::new(0.0, 0.0, 0.0, 0.0),
            V4::new(1.0, 0.0, 0.0, 0.0),
            V4::new(0.0, 1.0, 0.0, 0.0),
        ];
        let tris = [(0u32, 1u32, 2u32)];
        let mesh = MeshInput {
            vertices: &verts,
            triangles: &tris,
        };
        let mut out = MassProperties::default();
        let rc = mass_properties_from_mesh(
            &mesh,
            1.0,
            false,
            4.0,
            1e-30,
            0.0,
            |_a, _b, _c, _m, _d| TrianglePart {
                center: V4::new(1.0, 0.0, 0.0, 0.0),
                tensor: [[0.0; 3]; 3],
            },
            |_c, _m, _t| {},
            |_t| {},
            |_c, _m| {},
            &mut out,
        );
        assert_eq!(rc, 0);
        assert_eq!(out.mass, 4.0);
        // 重心 = (1 * 4) / 4 = 1。
        assert_eq!(out.center_of_mass, V4::new(1.0, 0.0, 0.0, 0.0));
        let mut out2 = MassProperties::default();
        assert_eq!(
            mass_properties_from_mesh(
                &mesh,
                0.0,
                false,
                4.0,
                1e-30,
                0.0,
                |_a, _b, _c, _m, _d| TrianglePart::default(),
                |_c, _m, _t| {},
                |_t| {},
                |_c, _m| {},
                &mut out2
            ),
            1
        );
    }

}
