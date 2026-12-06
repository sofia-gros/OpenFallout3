//! 0x006b4dc0: 付随ノードのワールド変換追従。行列演算は原典の式そのまま。

/// 行優先 3x3 行列。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub e: [f32; 9],
}

impl Mat3 {
    /// 原典の逆行列: 随伴行列をそのまま返す（行列式で割らない）。
    pub fn inverse(&self) -> Mat3 {
        let [m11, m12, m13, m21, m22, m23, m31, m32, m33] = self.e;
        Mat3 {
            e: [
                m22 * m33 - m23 * m32,
                m13 * m32 - m12 * m33,
                m12 * m23 - m13 * m22,
                m23 * m31 - m21 * m33,
                m11 * m33 - m13 * m31,
                m13 * m21 - m11 * m23,
                m21 * m32 - m22 * m31,
                m12 * m31 - m11 * m32,
                m11 * m22 - m12 * m21,
            ],
        }
    }
    pub fn mul_mat(&self, r: &Mat3) -> Mat3 {
        let a = self.e;
        let b = r.e;
        let mut out = [0.0f32; 9];
        for i in 0..3 {
            for j in 0..3 {
                out[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j];
            }
        }
        Mat3 { e: out }
    }
    pub fn mul_point(&self, v: [f32; 3]) -> [f32; 3] {
        let m = self.e;
        [
            m[0] * v[0] + m[1] * v[1] + m[2] * v[2],
            m[3] * v[0] + m[4] * v[1] + m[5] * v[2],
            m[6] * v[0] + m[7] * v[1] + m[8] * v[2],
        ]
    }
}

/// 対象オブジェクトのワールド変換スナップショット。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjSnap {
    pub rotate: Mat3,
    pub translate: [f32; 3],
}

/// 付随ノード（変換を書き込む側）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttachNode {
    pub parent_id: Option<i32>,
    pub parent_rotate: Mat3,
    pub parent_translate: [f32; 3],
    pub local_rotate: Mat3,
    pub local_translate: [f32; 3],
}

/// 0x006b4dc0: 大域オブジェクトとの一致・所有・子フラグから分岐を決め、
/// 対象のワールド変換を付随ノードへ（通常は定数行列と位置のコピー、
/// 子フラグ経路では親逆行列でローカル化して更新通知）、
/// 最後に一致系フラグがあれば null、無ければ付随ノードで確定処理を行う。
#[allow(clippy::too_many_arguments)]
pub fn attach_update(
    field_is_global: bool,
    global_present: bool,
    global_owner_match: bool,
    global_child0: Option<ObjSnap>,
    global_child0_flags30: Option<u8>,
    global_child1: Option<i32>,
    flag28: bool,
    attached: Option<&mut AttachNode>,
    const_matrix: Mat3,
    mut root_of: impl FnMut() -> Option<ObjSnap>,
    mut pick: impl FnMut() -> Option<ObjSnap>,
    mut lookup: impl FnMut(i32) -> Option<i32>,
    mut ev: impl FnMut(String),
) {
    let b_same = field_is_global;
    let b_a = b_same && global_present && global_owner_match;
    let b_b = b_same
        && global_present
        && global_child0.is_some()
        && global_child0_flags30.map(|f| f & 1 != 0).unwrap_or(false);
    let p_obj = if !flag28 {
        if b_same {
            global_child0
        } else {
            root_of()
        }
    } else {
        pick()
    };
    let has_attached = attached.is_some();
    if let (Some(node), Some(p)) = (attached, p_obj) {
        let k_rotate = if flag28 { p.rotate } else { const_matrix };
        if !b_a {
            if b_b && global_child1.is_some() {
                let found = lookup(global_child1.unwrap());
                if let Some(f) = found {
                    if Some(f) != node.parent_id {
                        ev(format!("slot55:{}", f));
                    }
                }
                let inv = node.parent_rotate.inverse();
                node.local_rotate = inv.mul_mat(&k_rotate);
                let diff = [
                    p.translate[0] - node.parent_translate[0],
                    p.translate[1] - node.parent_translate[1],
                    p.translate[2] - node.parent_translate[2],
                ];
                node.local_translate = inv.mul_point(diff);
                ev("update:0".to_string());
            } else {
                node.local_translate = p.translate;
                node.local_rotate = k_rotate;
            }
        }
    }
    if b_b || b_a || !has_attached {
        ev("settle:null".to_string());
    } else {
        ev("settle:node".to_string());
    }
}
