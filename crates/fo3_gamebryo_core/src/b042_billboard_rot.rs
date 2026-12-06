//! # 掲示板のカメラ向き回転
//!
//! カメラへ向ける基底計算と方式ごとの回転計算を実装する。

use crate::b042_billboard::billboard_mode_description;
use crate::b042_obb_leaf::Point3;

/// 3x3 回転（列を取り出す形で保持）。
#[derive(Clone, Copy, Debug, Default)]
pub struct RotationColumns {
    /// 列 0
    pub col0: Point3,
    /// 列 1
    pub col1: Point3,
    /// 列 2
    pub col2: Point3,
}

/// カメラ情報。
#[derive(Clone, Copy, Debug, Default)]
pub struct CameraInfo {
    /// ワールド平行移動
    pub world_translate: Point3,
    /// ワールド回転
    pub world_rotate: RotationColumns,
}

/// カメラへ向ける基底を求める。カメラと位置が近すぎれば偽。
/// 視線方向とカメラ前方がほぼ一致しなければ、軸角度回転で上下・右方向を補正する。
pub fn face_camera(
    camera: &CameraInfo,
    pos: Point3,
    world_position: &mut Point3,
    up: &mut Point3,
    right: &mut Point3,
) -> bool {
    let mut delta = camera.world_translate.sub(pos);
    let len_sq = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
    if len_sq < 0.001 {
        return false;
    }
    delta.unitize();
    *world_position = camera.world_rotate.col0.scale(-1.0);
    *up = camera.world_rotate.col1;
    *right = camera.world_rotate.col2;
    let dot = world_position.dot(delta);
    if dot < 0.999999 {
        let axis = delta.cross(*world_position);
        let angle = dot.clamp(-1.0, 1.0).acos();
        // 軸角度回転（ロドリゲスの公式）で up / right を回す。
        let rotate = |v: Point3| {
            let term1 = v.scale(angle.cos());
            let term2 = axis.cross(v).scale(angle.sin());
            let term3 = axis.scale(axis.dot(v) * (1.0 - angle.cos()));
            term1.add(term2).add(term3)
        };
        *world_position = delta;
        *up = rotate(*up);
        *right = rotate(*right);
    }
    true
}

/// ワールド変換。
#[derive(Clone, Copy, Debug, Default)]
pub struct WorldTransform {
    /// 平行移動
    pub translate: Point3,
    /// 回転
    pub rotate: RotationColumns,
    /// 拡大率
    pub scale: f32,
}

/// 列ベクトルへ回転を適用する。
fn apply_rotation(rot: &RotationColumns, v: Point3) -> Point3 {
    rot.col0
        .scale(v.x)
        .add(rot.col1.scale(v.y))
        .add(rot.col2.scale(v.z))
}

/// 掲示板のワールド回転更新の結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct BillboardUpdateResult {
    /// 合成後の回転
    pub rotate: RotationColumns,
    /// 子へ渡す更新の時刻
    pub time: f32,
    /// コントローラ更新フラグ
    pub update_controllers: bool,
}

/// 掲示板の回転を方式ごとに計算する中核。
/// 方式 0/3 はカメラ基底、1 は上軸まわりのヨー、2/4 はカメラ基底の並べ替え、
/// 5 はワールド回転を単位化してから平面内のヨーを求める。
pub fn billboard_rotation(
    mode: u32,
    camera: &CameraInfo,
    world: &WorldTransform,
    time: f32,
    flags: u32,
    face_center: &dyn Fn(&CameraInfo, Point3, &mut Point3, &mut Point3, &mut Point3) -> bool,
) -> BillboardUpdateResult {
    let mut rot = RotationColumns::default();
    match mode & 7 {
        0 | 3 => {
            let (mut wp, mut up, mut right) = (Point3::default(), Point3::default(), Point3::default());
            if (mode & 7) == 3 {
                if face_center(camera, world.translate, &mut wp, &mut up, &mut right) {
                    wp = apply_rotation(&world.rotate, wp);
                    up = apply_rotation(&world.rotate, up);
                    right = apply_rotation(&world.rotate, right);
                    let len = (up.y * up.y + right.y * right.y).sqrt();
                    if len > 1.0e-6 {
                        let inv = 1.0 / len;
                        let cos = inv * up.y;
                        let sin = inv * -right.y;
                        rot.col0 = Point3::new(
                            sin * up.x + cos * -right.x,
                            sin * up.y + cos * -right.y,
                            sin * up.z + cos * -right.z,
                        );
                        rot.col1 = Point3::new(
                            cos * up.x - sin * -right.x,
                            cos * up.y - sin * -right.y,
                            cos * up.z - sin * -right.z,
                        );
                    } else {
                        rot.col0 = right.scale(-1.0);
                        rot.col1 = up.scale(-1.0);
                    }
                    rot.col2 = wp;
                }
            } else {
                wp = camera.world_rotate.col0.scale(-1.0);
                up = camera.world_rotate.col1;
                right = camera.world_rotate.col2;
                wp = apply_rotation(&world.rotate, wp);
                up = apply_rotation(&world.rotate, up);
                right = apply_rotation(&world.rotate, right);
                let len = (up.y * up.y + right.y * right.y).sqrt();
                if len > 1.0e-6 {
                    let inv = 1.0 / len;
                    let cos = inv * up.y;
                    let sin = inv * -right.y;
                    rot.col0 = Point3::new(sin, cos, 0.0);
                    rot.col1 = Point3::new(-cos, sin, 0.0);
                    let _ = (up, right);
                } else {
                    rot.col0 = right.scale(-1.0);
                    rot.col1 = up.scale(-1.0);
                }
                rot.col2 = wp;
            }
        }
        1 => {
            let tmp = camera.world_translate.sub(world.translate);
            let tmp = apply_rotation(&world.rotate, tmp).scale(world.scale);
            let len = (tmp.x * tmp.x + tmp.z * tmp.z).sqrt();
            if !(len < 1.0e-12) {
                let inv = 1.0 / len;
                let x = tmp.x * inv;
                let z = tmp.z * inv;
                rot = RotationColumns {
                    col0: Point3::new(z, 0.0, x),
                    col1: Point3::new(0.0, 1.0, 0.0),
                    col2: Point3::new(-x, 0.0, z),
                };
            }
        }
        2 | 4 => {
            let (mut wp, mut up, mut right) = (Point3::default(), Point3::default(), Point3::default());
            let ok = if (mode & 7) == 4 {
                face_center(camera, world.translate, &mut wp, &mut up, &mut right)
            } else {
                wp = camera.world_rotate.col0.scale(-1.0);
                up = camera.world_rotate.col1;
                right = camera.world_rotate.col2;
                true
            };
            if ok {
                let wp = apply_rotation(&world.rotate, wp);
                let up = apply_rotation(&world.rotate, up);
                let right = apply_rotation(&world.rotate, right);
                rot = RotationColumns {
                    col0: wp,
                    col1: up,
                    col2: right,
                };
            }
        }
        5 => {
            let tmp = camera.world_translate.sub(world.translate);
            let tmp = apply_rotation(
                &RotationColumns {
                    col0: Point3::new(1.0, 0.0, 0.0),
                    col1: Point3::new(0.0, 1.0, 0.0),
                    col2: Point3::new(0.0, 0.0, 1.0),
                },
                tmp,
            )
            .scale(world.scale);
            let len = (tmp.x * tmp.x + tmp.y * tmp.y).sqrt();
            if len >= 1.0e-12 {
                let inv = 1.0 / len;
                let x = tmp.x * inv;
                let y = tmp.y * inv;
                rot = RotationColumns {
                    col0: Point3::new(-y, x, 0.0),
                    col1: Point3::new(x, y, 0.0),
                    col2: Point3::new(0.0, 0.0, 1.0),
                };
            }
        }
        _ => {}
    }
    BillboardUpdateResult {
        rotate: rot,
        time,
        update_controllers: (flags & 8) != 0,
    }
}

/// ワールド境界を持つノードの境界拡張。
#[derive(Clone, Debug, Default)]
pub struct BoundNode {
    /// ワールド平行移動
    pub world_translate: Point3,
    /// 境界中心（なしの場合がある）
    pub bound_center: Option<Point3>,
    /// 境界半径
    pub bound_radius: f32,
    /// 子の数
    pub child_count: u16,
}

impl BoundNode {
    /// 子がいれば境界をワールド平行移動中心へ広げる。
    /// 境界がなければ中心ゼロ・半径ゼロで作ってから広げる。
    pub fn grow_world_bound(&mut self) {
        if self.child_count == 0 {
            return;
        }
        if self.bound_center.is_none() {
            self.bound_center = Some(Point3::new(0.0, 0.0, 0.0));
            self.bound_radius = 0.0;
        }
        let center = self.bound_center.unwrap();
        let diff = center.sub(self.world_translate);
        let sq = diff.x * diff.x + diff.y * diff.y + diff.z * diff.z;
        let radius = self.bound_radius;
        self.bound_center = Some(self.world_translate);
        self.bound_radius = sq.sqrt() + radius;
    }
}

/// 複製元の追加フィールド。
#[derive(Clone, Debug, Default)]
pub struct BillboardCloneSource {
    /// 追加フィールド
    pub field: u32,
}

/// 複製された掲示板。
#[derive(Clone, Debug, Default)]
pub struct BillboardClone {
    /// フィルタ値
    pub filter_value: f32,
    /// 追加フィールド（初期値 9）
    pub field: u32,
}

impl BillboardCloneSource {
    /// 複製を作る。初期化の後、基底複製シームを呼び、追加フィールドを写す。
    pub fn create_clone(&self, base_clone: &dyn Fn(&mut BillboardClone)) -> BillboardClone {
        let mut clone = BillboardClone {
            filter_value: 0.0,
            field: 9,
        };
        base_clone(&mut clone);
        clone.field = self.field;
        clone
    }
}

/// ストリーム読み込み時のフラグ変換。
/// 旧版では旧フラグを取り、版に応じてビット並べ替えと 6 ビット右シフトを行い、
/// 最後に必ずフラグの 8 を立てる。
pub fn load_billboard_flags(
    file_version: u32,
    old_flags: u16,
    read_binary: &dyn Fn() -> u16,
) -> u16 {
    let mut flags;
    if file_version < 0x0A000102 {
        flags = old_flags;
        if file_version < 0x04020003 {
            let us = flags;
            flags = (flags & 0xE000) << 1;
            flags |= us & 0x1FFF;
        }
        flags >>= 6;
    } else {
        flags = read_binary();
    }
    flags |= 8;
    flags
}

/// 追加フィールド（2 バイト）を書き出す保存処理のシーム呼び出し。
pub fn save_billboard_field(
    field: u16,
    base_save: &mut dyn FnMut(),
    write: &mut dyn FnMut(&[u8]) -> usize,
) -> usize {
    base_save();
    let bytes = field.to_le_bytes();
    write(&bytes)
}

/// 表示文字列の一覧へ、基底分と方式の説明を加える。
pub fn billboard_viewer_strings(
    strings: &mut Vec<String>,
    base: &dyn Fn(&mut Vec<String>),
    mode_flags: u16,
    type_name: &str,
) {
    base(strings);
    strings.push(type_name.to_string());
    let mode = (mode_flags & 7) as i32;
    strings.push(billboard_mode_description("m_eMode", mode));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_camera_too_close() {
        let camera = CameraInfo::default();
        let (mut wp, mut up, mut right) = (Point3::default(), Point3::default(), Point3::default());
        assert!(!face_camera(&camera, Point3::default(), &mut wp, &mut up, &mut right));
    }
}
