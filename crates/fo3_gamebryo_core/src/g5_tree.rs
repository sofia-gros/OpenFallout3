//! ツリー形状構築 (原典アドレスは証拠コメント)。

// 0x006123e0: ツリー形状の頂点・UV・法線・インデックスを構築する。
// 法線の癖 (原典どおり): 各サブステップは normals[iy] だけを書き直し、正規化も normals[iy] に対して行う。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V2 { pub x: f32, pub y: f32 }
pub struct BuiltTree {
    pub points: Vec<V3>, pub uvs: Vec<V2>, pub normals: Vec<V3>,
    pub indices: Vec<u16>, pub floats: Vec<f32>, pub events: Vec<String>,
}
fn normalize(v: V3) -> V3 {
    let len = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    if len == 0.0 { return v; }
    V3 { x: v.x / len, y: v.y / len, z: v.z / len }
}
pub fn build_tree_006123e0(
    count_seam: &mut dyn FnMut() -> u32,
    params: [f32; 6], global_float: f32, events: &mut Vec<String>,
) -> BuiltTree {
    events.push("ctx37".into());
    let cnt_a = count_seam() << 2;
    let cnt_b = count_seam() << 3;
    let mut points = vec![V3 { x: 0.0, y: 0.0, z: 0.0 }; cnt_b as usize];
    let mut uvs = vec![V2 { x: 0.0, y: 0.0 }; cnt_b as usize];
    let mut normals = vec![V3 { x: 0.0, y: 0.0, z: 0.0 }; cnt_b as usize];
    let mut indices = vec![0u16; (cnt_a * 3) as usize];
    let (f4, f8, fc, f10, f14, f18) = (params[0], params[1], params[2], params[3], params[4], params[5]);
    let half_w = (f4 as f64 * 0.5) as f32;
    let px: [f32; 8] = [-half_w, half_w, -half_w, half_w, 0.0, 0.0, 0.0, 0.0];
    let py: [f32; 8] = [0.0, 0.0, 0.0, 0.0, -half_w, half_w, -half_w, half_w];
    let pz: [f32; 8] = [f8, f8, 0.0, 0.0, f8, f8, 0.0, 0.0];
    let uu: [f32; 8] = [fc, f14, fc, f14, fc, f14, fc, f14];
    let vv: [f32; 8] = [f10, f10, f18, f18, f10, f10, f18, f18];
    let mut iy = 0usize;
    while (iy as u32) < cnt_b {
        for k in 0..8 {
            points[iy + k] = V3 { x: px[k], y: py[k], z: pz[k] };
            uvs[iy + k] = V2 { x: uu[k], y: vv[k] };
            normals[iy] = V3 { x: global_float, y: 1.0, z: 1.0 };
            normals[iy] = normalize(normals[iy]);
        }
        iy += 8;
    }
    let mut w: u16 = 0;
    let mut ju = 0usize;
    while (ju as u32) < cnt_a * 3 {
        indices[ju] = w;
        indices[ju + 1] = w + 1;
        indices[ju + 2] = w + 2;
        indices[ju + 3] = w + 1;
        indices[ju + 4] = w + 3;
        indices[ju + 5] = w + 2;
        w = w.wrapping_add(4);
        ju += 6;
    }
    let floats: Vec<f32> = (0..cnt_b).map(|t| (t >> 3) as f32).collect();
    events.push("geom_set_a1".into());
    events.push("geom_set_b1".into());
    events.push("geom_set_data".into());
    events.push("geom_set_layout".into());
    events.push("shape_attach_geom".into());
    events.push("store_shape".into());
    events.push("ctx_restore".into());
    BuiltTree { points, uvs, normals, indices, floats, events: Vec::new() }
}
