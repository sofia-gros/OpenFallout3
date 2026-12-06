//! カプセル形状と凸形状頂点列の下書き。
use crate::nw_b094_vec::{V4, HK_SCALE};

/// カプセル部分形状（頂点 A/B と半径）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapsuleSub {
    pub vertex_a: V4,
    pub vertex_b: V4,
    pub radius: f32,
}
/// 008ea020: 新半径に合わせて頂点 z を旧半径との差分だけ広げ/狭め、半径を差し替える。
/// 部分形状が無い場合は旧半径・頂点とも既定シーム値を使う（書き戻しはしない）。
pub fn resize_capsule(sub: Option<&mut CapsuleSub>, new_radius: f32, default_radius: f32, zero: V4) {
    let (old_radius, va, vb) = match sub.as_deref() {
        Some(s) => (s.radius, s.vertex_a, s.vertex_b),
        None => (default_radius, zero, zero),
    };
    let delta = old_radius - new_radius;
    let mut local_a = va;
    let mut local_b = vb;
    local_a.z += delta;
    local_b.z -= delta;
    if let Some(s) = sub {
        s.vertex_a = local_a;
        s.vertex_a.w = s.radius;
        s.vertex_b = local_b;
        s.vertex_b.w = s.radius;
        s.radius = new_radius;
    }
}

/// 008ec700 のリングオフセット表（x 成分・y 成分はシーム表として渡す）。
/// a/b を変換係数で縮小し、下端→下リング 8 点→上リング 8 点→上端の 18 点列を作る。
pub fn convex_vertex_array(a: [f32; 3], b: [f32; 3], radius: f32, rise: f32, ring_x: &[f32; 8], ring_y: &[f32; 8]) -> Vec<V4> {
    let scaled_radius = (radius as f64 * HK_SCALE) as f32;
    let mut arr = Vec::with_capacity(18);
    let mut vertex = V4::new(
        (b[0] as f64 * HK_SCALE) as f32,
        (b[1] as f64 * HK_SCALE) as f32,
        (b[2] as f64 * HK_SCALE) as f32,
        0.0,
    );
    vertex.z -= scaled_radius;
    arr.push(vertex);
    vertex.z += rise + 0.10000000149011612f32;
    for i in 0..8 {
        let mut ring = vertex;
        ring.x += ring_x[i] * scaled_radius;
        ring.y += ring_y[i] * scaled_radius;
        arr.push(ring);
    }
    vertex = V4::new(
        (a[0] as f64 * HK_SCALE) as f32,
        (a[1] as f64 * HK_SCALE) as f32,
        (a[2] as f64 * HK_SCALE) as f32,
        0.0,
    );
    let half_radius = scaled_radius * 0.5;
    vertex.z += half_radius;
    for i in 0..8 {
        let mut ring = vertex;
        ring.x = ring_x[i] * scaled_radius;
        ring.y = ring_y[i] * scaled_radius;
        arr.push(ring);
    }
    vertex.z += half_radius;
    arr.push(vertex);
    arr
}

/// 008febc0: 形状（シーム）がある場合はその AABB 取得に委ね、無い場合は
/// ±0.001 の箱を返す。
pub fn shape_aabb(has_shape: bool) -> (V4, V4) {
    if has_shape {
        // 形状側取得はシーム。ここでは呼び出し側が上書きする前提で同じ既定箱を返す。
        (V4::new(-0.001, -0.001, -0.001, 0.0), V4::new(0.001, 0.001, 0.001, 0.0))
    } else {
        (V4::new(-0.001, -0.001, -0.001, 0.0), V4::new(0.001, 0.001, 0.001, 0.0))
    }
}

/// 008e8880: 確保シームが成功した時だけ形状生成シームを呼ぶ生成経路。
pub fn make_capsule_shape<T>(alloc_ok: bool, make: impl FnOnce() -> T) -> Option<T> {
    if !alloc_ok {
        return None;
    }
    Some(make())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resize_widens() {
        let mut s = CapsuleSub { vertex_a: V4::new(0.0, 0.0, 5.0, 2.0), vertex_b: V4::new(0.0, 0.0, -5.0, 2.0), radius: 2.0 };
        resize_capsule(Some(&mut s), 1.0, 0.0, V4::default());
        assert_eq!(s.vertex_a.z, 6.0);
        assert_eq!(s.vertex_b.z, -6.0);
        assert_eq!(s.radius, 1.0);
        assert_eq!(s.vertex_a.w, 2.0);
    }
    #[test]
    fn vertex_array_shape() {
        let rx = [1.0, 0.0, -1.0, 0.0, 0.5, -0.5, 0.5, -0.5];
        let ry = [0.0, 1.0, 0.0, -1.0, 0.5, 0.5, -0.5, -0.5];
        let arr = convex_vertex_array([0.0, 0.0, 14.0], [0.0, 0.0, 0.0], 7.0, 1.0, &rx, &ry);
        assert_eq!(arr.len(), 18);
        assert!((arr[0].z - -1.0001371).abs() < 1e-4);
        assert!((arr[17].z - 3.0002743).abs() < 1e-3);
    }
    #[test]
    fn alloc_gate() {
        assert_eq!(make_capsule_shape(false, || 42), None);
        assert_eq!(make_capsule_shape(true, || 42), Some(42));
    }
}
