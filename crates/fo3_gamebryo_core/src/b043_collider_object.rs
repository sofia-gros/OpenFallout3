//! B043: 平面コライダ・オブジェクトの生成・複製・破棄（台帳 G072 行群）。

use glam::{Mat3, Vec3};
use std::collections::HashMap;
use std::sync::OnceLock;

/// 平面コライダ・オブジェクトの生成フィールド一式。
#[derive(Clone, Copy, Debug)]
pub struct PlanarColliderObject {
    /// 跳ね返り係数。
    pub bounce: f32,
    /// 衝突時スポーン。
    pub spawn_on_collision: bool,
    /// 衝突時消滅。
    pub die_on_collision: bool,
    /// スポーン修飾子。
    pub spawn_modifier: Option<u32>,
    /// コライダ対象オブジェクト。
    pub collider_object: Option<u32>,
    /// グリフ幅（ピクセル）。
    pub glyph_width_px: f32,
    /// グリフ範囲。
    pub glyph_extent: f32,
    /// X 軸。
    pub x_axis: Vec3,
    /// Y 軸。
    pub y_axis: Vec3,
    /// 原点 X（初期値 0.5）。
    pub origin_x: f32,
    /// 原点 Y（初期値 0.5）。
    pub origin_y: f32,
    /// 平面法線（初期値ゼロ）。
    pub plane_normal: Vec3,
    /// 平面定数（初期値 0）。
    pub plane_constant: f32,
    /// 経路オフセット（初期値ゼロ）。
    pub path_offset: Vec3,
    /// 回転1（初期値単位行列）。
    pub rotation_a: Mat3,
    /// 回転2（初期値単位行列）。
    pub rotation_b: Mat3,
    /// 追加フィールドA（コピー対象）。
    pub extra_a: f32,
    /// 追加フィールドB（コピー対象）。
    pub extra_b: f32,
    /// 追加フィールドC（コピー対象）。
    pub extra_c: u32,
    /// 追加フィールドD（コピー対象）。
    pub extra_d: u32,
    /// 追加フィールドE（コピー対象）。
    pub extra_e: u32,
    /// 追加フィールドF（コピー対象）。
    pub extra_f: Vec3,
}

impl PlanarColliderObject {
    /// 生成: ベース初期化の後に各フィールドを順に代入し、原点は 0.5、平面は原点通過に初期化する。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        bounce: f32,
        spawn_on_collision: bool,
        die_on_collision: bool,
        spawn_modifier: Option<u32>,
        collider_object: Option<u32>,
        glyph_width_px: f32,
        glyph_extent: f32,
        x_axis: Vec3,
        y_axis: Vec3,
    ) -> Self {
        Self {
            bounce,
            spawn_on_collision,
            die_on_collision,
            spawn_modifier,
            collider_object,
            glyph_width_px,
            glyph_extent,
            x_axis,
            y_axis,
            origin_x: 0.5,
            origin_y: 0.5,
            plane_normal: Vec3::ZERO,
            plane_constant: 0.0,
            path_offset: Vec3::ZERO,
            rotation_a: Mat3::IDENTITY,
            rotation_b: Mat3::IDENTITY,
            extra_a: 0.0,
            extra_b: 0.0,
            extra_c: 0,
            extra_d: 0,
            extra_e: 0,
            extra_f: Vec3::ZERO,
        }
    }

    /// 既定引数での生成（ファクトリ経路）: 跳ね返り 1.0、グリフ 1.0/1.0。
    pub fn create_default(default_x_axis: Vec3, default_y_axis: Vec3) -> Self {
        Self::new(1.0, false, false, None, None, 1.0, 1.0, default_x_axis, default_y_axis)
    }

    /// 複製生成: 既定で生成した後に元オブジェクトの追加フィールドをコピーする。
    pub fn create_and_copy(source: &Self, default_x_axis: Vec3, default_y_axis: Vec3) -> Self {
        let mut obj = Self::create_default(default_x_axis, default_y_axis);
        obj.extra_a = source.extra_a;
        obj.extra_b = source.extra_b;
        obj.extra_c = source.extra_c;
        obj.extra_d = source.extra_d;
        obj.extra_e = source.extra_e;
        obj.extra_f = source.extra_f;
        obj
    }

    /// ストリーム解決済みオブジェクトをコライダ対象として結び付ける。
    pub fn link_collider_object(&mut self, loaded_object: Option<u32>) {
        self.collider_object = loaded_object;
    }

    /// メンバコピー: 跳ね返り／スポーン／消滅を写し、次コライダは複製シームで差し替える。
    /// 差し替え時は旧次の参照を減らし、新次の参照を増やす。
    pub fn copy_member_data(
        &self,
        dest: &mut PlanarColliderObject,
        source_next: Option<u32>,
        dest_next: &mut Option<u32>,
        refcounts: &mut HashMap<u32, i32>,
        clone_next: &mut dyn FnMut(u32) -> Option<u32>,
    ) {
        dest.bounce = self.bounce;
        dest.spawn_on_collision = self.spawn_on_collision;
        dest.die_on_collision = self.die_on_collision;
        if let Some(src) = source_next {
            let next = clone_next(src);
            if *dest_next != next {
                if let Some(old) = *dest_next {
                    *refcounts.entry(old).or_insert(0) -= 1;
                }
                *dest_next = next;
                if let Some(n) = next {
                    *refcounts.entry(n).or_insert(0) += 1;
                }
            }
        }
    }
}

/// 参照保持ホルダの破棄結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HolderDestruction {
    /// オブジェクト参照を減らした（メモリ解放なし）。
    Released,
    /// 参照を減らしメモリも解放した。
    ReleasedAndDeleted,
    /// オブジェクトが無く何もしなかった（フラグで解放のみ）。
    DeletedOnly,
    /// 何もしなかった。
    Nothing,
}

/// 参照保持ホルダ。
#[derive(Clone, Copy, Debug)]
pub struct RefHolder {
    /// 保持オブジェクトの参照数（無ければ None）。
    pub object_refcount: Option<i32>,
}

impl RefHolder {
    /// 破棄: オブジェクトがあれば参照を減らし、フラグ bit0 があればメモリ解放する。
    pub fn destroy(&mut self, flags: u32) -> HolderDestruction {
        let had = self.object_refcount.is_some();
        if let Some(rc) = &mut self.object_refcount {
            *rc -= 1;
        }
        self.object_refcount = None;
        match (had, flags & 1 != 0) {
            (true, true) => HolderDestruction::ReleasedAndDeleted,
            (true, false) => HolderDestruction::Released,
            (false, true) => HolderDestruction::DeletedOnly,
            (false, false) => HolderDestruction::Nothing,
        }
    }
}

/// 平面コライダ共有インスタンス（シングルトン参照）。
pub struct PlanarColliderShared {
    /// 名前（ビューア表示用）。
    pub name: &'static str,
}

static SHARED: OnceLock<PlanarColliderShared> = OnceLock::new();

/// 共有インスタンスへの参照を返す。
pub fn planar_collider_shared() -> &'static PlanarColliderShared {
    SHARED.get_or_init(|| PlanarColliderShared { name: "" })
}

/// 平面コライダのビューア文字列を構築する。
/// 順序: 自身の名前、コライダ対象（無ければ "None"）、幅、高さ、X 軸、Y 軸。
pub fn planar_collider_viewer_strings(
    self_name: &str,
    collider_object_name: Option<&str>,
    origin_x: f32,
    origin_z: f32,
    first_vector: Vec3,
    second_vector: Vec3,
) -> Vec<String> {
    vec![
        self_name.to_string(),
        format!("Collider Object: {}", collider_object_name.unwrap_or("None")),
        format!("Width: {}", origin_x),
        format!("Height: {}", origin_z),
        format!("X-Axis: ({}, {}, {})", first_vector.x, first_vector.y, first_vector.z),
        format!("Y-Axis: ({}, {}, {})", second_vector.x, second_vector.y, second_vector.z),
    ]
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_defaults_and_copy() {
        let src = PlanarColliderObject {
            extra_a: 3.0,
            extra_c: 7,
            extra_f: Vec3::ONE,
            ..PlanarColliderObject::create_default(Vec3::X, Vec3::Y)
        };
        let obj = PlanarColliderObject::create_and_copy(&src, Vec3::X, Vec3::Y);
        assert_eq!(obj.origin_x, 0.5);
        assert_eq!(obj.bounce, 1.0);
        assert_eq!(obj.extra_a, 3.0);
        assert_eq!(obj.extra_c, 7);
        assert_eq!(obj.extra_f, Vec3::ONE);
    }

    #[test]
    fn holder_destroy_variants() {
        let mut h = RefHolder { object_refcount: Some(2) };
        assert_eq!(h.destroy(1), HolderDestruction::ReleasedAndDeleted);
        let mut h2 = RefHolder { object_refcount: None };
        assert_eq!(h2.destroy(0), HolderDestruction::Nothing);
    }

    #[test]
    fn viewer_strings_order() {
        let s = planar_collider_viewer_strings("PC", None, 0.5, 0.25, Vec3::X, Vec3::Y);
        assert_eq!(s[1], "Collider Object: None");
        assert_eq!(s[2], "Width: 0.5");
        assert_eq!(s[3], "Height: 0.25");
    }
}
