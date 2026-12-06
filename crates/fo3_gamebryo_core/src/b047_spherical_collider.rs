//! 球コライダと平面コライダ: 粒子との衝突判定・反射・変換追従。
//!
//! 根拠: 台帳要素トレース（球コライダ本体ファイルの各行）。
//! 基底コライダの初期化・読み込み・衝突解決は名前つきシームとして明示する。

use crate::b047_range_lod::{read_f32, read_u32};
use crate::b047_screen_lod::invert_transform;
use crate::{Mat3, NiTransform, Vec3};

/// 球衝突の許容差。
pub const SPHERE_TOLERANCE: f32 = 0.001f32;

/// 平面（法線と定数）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColliderPlane {
    /// 法線。
    pub normal: Vec3,
    /// 定数（-法線・点）。
    pub constant: f32,
}

impl ColliderPlane {
    /// 法線と通過点から作る。
    pub fn from_point(normal: Vec3, point: Vec3) -> Self {
        ColliderPlane { normal, constant: -normal.dot(point) }
    }
}

/// キャッシュ無効化用のセンチネル変換（平行移動とスケールが -最大値、回転は単位）。
pub fn sentinel_transform() -> NiTransform {
    NiTransform { rotation: Mat3::IDENTITY, translation: Vec3::splat(-f32::MAX), scale: -f32::MAX }
}

/// ベクトルの単位化: 長さが正なら逆数を掛ける。
pub fn unitize(v: &mut Vec3) {
    let length = v.length();
    if length > 0.0 {
        *v *= 1.0 / length;
    }
}

/// 球コライダ。
#[derive(Clone, Debug, PartialEq)]
pub struct SphericalCollider {
    /// 反発係数。
    pub bounce_factor: f32,
    /// 衝突時に生成するか。
    pub spawn_on_collision: bool,
    /// 衝突時に消滅するか。
    pub die_on_collision: bool,
    /// 生成修飾子へのリンク識別子。
    pub spawn_modifier_link: u32,
    /// コライダ対象ノードへのリンク識別子。
    pub collider_object_link: u32,
    /// 境界半径（ストリームから読む値）。
    pub bound_radius: f32,
    /// 中心（対象ノードの相対位置）。
    pub center: Vec3,
    /// 半径。
    pub radius: f32,
    /// 拡縮済み半径。
    pub scaled_radius: f32,
    /// 半径の二乗。
    pub squared_radius: f32,
    /// 衝突時刻。
    pub hit_time: f32,
    /// 衝突点。
    pub hit_point: Vec3,
    /// ノードのワールド変換（任意）。
    pub node_world: Option<NiTransform>,
    /// 所有者のワールド変換。
    pub owner_world: NiTransform,
    /// キャッシュ済みノード変換。
    pub cached_node: NiTransform,
    /// キャッシュ済み所有者変換。
    pub cached_owner: NiTransform,
    /// 次のコライダ。
    pub next: Option<Box<SphericalCollider>>,
}

impl Default for SphericalCollider {
    fn default() -> Self {
        SphericalCollider {
            bounce_factor: 0.0,
            spawn_on_collision: false,
            die_on_collision: false,
            spawn_modifier_link: 0,
            collider_object_link: 0,
            bound_radius: 0.0,
            center: Vec3::ZERO,
            radius: 0.0,
            scaled_radius: 0.0,
            squared_radius: 0.0,
            hit_time: 0.0,
            hit_point: Vec3::ZERO,
            node_world: None,
            owner_world: NiTransform::default(),
            cached_node: sentinel_transform(),
            cached_owner: sentinel_transform(),
            next: None,
        }
    }
}

impl SphericalCollider {
    /// クラス名文字列を返す（型識別子アクセサ）。
    pub fn class_name() -> &'static str {
        "NiPSysSphericalCollider"
    }

    /// 構築: 基底初期化（名前つきシーム）の後、半径は負でなければ設定するが
    /// 半径二乗は 1 のまま据え置く。キャッシュ変換はセンチネル値。
    pub fn new(
        bounce: f32,
        spawn_on_collide: bool,
        die_on_collide: bool,
        spawn_modifier: u32,
        collider_object: u32,
        radius: f32,
    ) -> Self {
        let mut collider = SphericalCollider {
            bounce_factor: bounce,
            spawn_on_collision: spawn_on_collide,
            die_on_collision: die_on_collide,
            spawn_modifier_link: spawn_modifier,
            collider_object_link: collider_object,
            radius: 1.0,
            squared_radius: 1.0,
            center: Vec3::ZERO,
            cached_node: sentinel_transform(),
            cached_owner: sentinel_transform(),
            ..Default::default()
        };
        if radius >= 0.0 {
            collider.radius = radius;
        }
        collider
    }

    /// 既定値で生成する（反発 1、生成・消滅なし、リンクなし、半径 1）。
    pub fn create() -> Self {
        SphericalCollider::new(1.0, false, false, 0, 0, 1.0)
    }

    /// 球との衝突判定: 粒子の軌道と球の最接近を見て、衝突すれば
    /// 最早衝突時刻と衝突点を更新する。次に次のコライダへ委譲し、
    /// そちらが衝突すればその結果を、なければ自らの衝突を返す。
    pub fn test_sphere_collision(
        &mut self,
        time: f32,
        earliest: &mut f32,
        positions: &[Vec3],
        velocities: &[Vec3],
        index: usize,
    ) -> bool {
        let mut hit = false;
        let position = positions[index];
        let velocity = velocities[index];
        let mut difference = position - self.center;
        let c = difference.length_squared() - self.squared_radius;
        let inside = -c > SPHERE_TOLERANCE;
        if inside || c > SPHERE_TOLERANCE {
            let mut t = -(difference.dot(velocity));
            if inside || t > 0.0 {
                let speed_squared = velocity.length_squared();
                t /= speed_squared;
                difference = (position + velocity * t) - self.center;
                let distance_squared = difference.length_squared();
                if inside || distance_squared < self.squared_radius {
                    let delta = self.squared_radius - distance_squared;
                    if inside {
                        t += (delta / speed_squared).sqrt();
                    } else {
                        t -= (delta / speed_squared).sqrt();
                    }
                    if t < *earliest - time {
                        hit = true;
                        let collision_time = time + t;
                        self.hit_time = collision_time;
                        *earliest = collision_time;
                        self.hit_point = position + velocity * t;
                    }
                }
            }
        }
        let next_hit = match &mut self.next {
            Some(next) => next.test_sphere_collision(time, earliest, positions, velocities, index),
            None => false,
        };
        next_hit || hit
    }

    /// （名前つきシーム）基底の衝突解決: 生成・消滅フラグの処理は基底側で行う。
    pub fn base_resolve(&mut self, _time: f32, _particle_index: usize) {}

    /// 球面衝突の解決: 速度を球面法線で反射し、反発係数を掛けてから
    /// 基底の解決へ委譲する。
    pub fn resolve_spherical_collision(
        &mut self,
        time: f32,
        particle_velocity: &mut Vec3,
        collision_position: Vec3,
        path_offset: Vec3,
        particle_index: usize,
    ) {
        let normal = (collision_position - path_offset) / self.radius;
        let projection = particle_velocity.dot(normal);
        let temp = projection * normal;
        *particle_velocity -= temp + temp;
        *particle_velocity *= self.bounce_factor;
        self.base_resolve(time, particle_index);
    }

    /// コライダ変換の更新: キャッシュと異なる場合だけ相対変換から
    /// 中心と半径を再計算し、次へ伝える。
    pub fn update_collider_transform(&mut self) {
        let node_transform = self.node_world.unwrap_or_default();
        if self.cached_node != node_transform || self.cached_owner != self.owner_world {
            let owner_transform = self.owner_world;
            let inverse = invert_transform(&owner_transform);
            let relative = inverse.compose(&node_transform);
            let new_radius = self.radius * relative.scale;
            self.center = relative.translation;
            self.scaled_radius = new_radius;
            self.squared_radius = self.scaled_radius * self.scaled_radius;
            self.cached_owner = owner_transform;
            self.cached_node = node_transform;
        }
        if let Some(next) = &mut self.next {
            next.update_collider_transform();
        }
    }

    /// 読み込み: 基底読み込み（反発係数・生成・消滅、名前つきシーム）の後、
    /// 版数が 0x0A000113 以上なら境界半径を読む。
    pub fn load_binary(&mut self, cursor: &mut &[u8], nif_version: u32) -> bool {
        let Some(bounce) = read_f32(cursor) else { return false };
        self.bounce_factor = bounce;
        if cursor.len() < 2 {
            return false;
        }
        self.spawn_on_collision = cursor[0] != 0;
        self.die_on_collision = cursor[1] != 0;
        *cursor = &cursor[2..];
        if nif_version >= 0x0A000113 {
            let Some(radius) = read_f32(cursor) else { return false };
            self.bound_radius = radius;
        }
        true
    }

    /// 読み込み（別経路）: 基底読み込み（名前つきシーム）の後、対象リンクと
    /// 半径を読む。
    pub fn read_collider(&mut self, cursor: &mut &[u8]) -> bool {
        let Some(link) = read_u32(cursor) else { return false };
        self.collider_object_link = link;
        let Some(radius) = read_f32(cursor) else { return false };
        self.radius = radius;
        true
    }

    /// 複製: 既定値で生成し、メンバ複写（名前つきシーム）で写してから
    /// 境界半径を写す。
    pub fn clone_collider(&self) -> SphericalCollider {
        let mut clone = SphericalCollider::new(1.0, false, false, 0, 0, 1.0);
        clone.bounce_factor = self.bounce_factor;
        clone.spawn_on_collision = self.spawn_on_collision;
        clone.die_on_collision = self.die_on_collision;
        clone.spawn_modifier_link = self.spawn_modifier_link;
        clone.collider_object_link = self.collider_object_link;
        clone.radius = self.radius;
        clone.squared_radius = self.squared_radius;
        clone.center = self.center;
        clone.bound_radius = self.bound_radius;
        clone
    }

    /// 表示用文字列の列: 基底分（名前つきシーム）の後にクラス名・対象名・
    /// 境界半径を加える。
    pub fn viewer_strings(&self, collider_object_name: &str) -> Vec<String> {
        vec![
            SphericalCollider::class_name().to_string(),
            collider_object_name.to_string(),
            format!("Bound Radius = {}", crate::b047_quaternion::g_format(self.bound_radius)),
        ]
    }
}

/// 平面コライダの複写処理: 複製表引きで対象リンクを複製先へ写す。
/// 対象が表にあればその複製を、なければ元のリンクをそのまま写す。
pub fn process_clone_planar(
    source_link: u32,
    dest_link: &mut u32,
    clone_map: &std::collections::HashMap<u32, u32>,
) {
    if source_link != 0 {
        if let Some(mapped) = clone_map.get(&source_link) {
            *dest_link = *mapped;
        } else {
            *dest_link = source_link;
        }
    }
}

/// 平面コライダ。
#[derive(Clone, Debug, PartialEq)]
pub struct PlanarCollider {
    /// 幅。
    pub width: f32,
    /// 高さ。
    pub height: f32,
    /// 第 1 軸。
    pub axis1: Vec3,
    /// 第 2 軸。
    pub axis2: Vec3,
    /// 幅半分の二乗。
    pub square_width: f32,
    /// 高さ半分の二乗。
    pub square_height: f32,
    /// 平面。
    pub plane: ColliderPlane,
    /// 中心。
    pub center: Vec3,
    /// 回転。
    pub rotation: Mat3,
    /// ノードのワールド変換（任意）。
    pub node_world: Option<NiTransform>,
    /// 所有者のワールド変換。
    pub owner_world: NiTransform,
    /// キャッシュ済みノード変換。
    pub cached_node: NiTransform,
    /// キャッシュ済み所有者変換。
    pub cached_owner: NiTransform,
    /// 次のコライダがあるか（更新の伝播先は名前つきシーム）。
    pub has_next: bool,
}

impl Default for PlanarCollider {
    fn default() -> Self {
        PlanarCollider {
            width: 0.0,
            height: 0.0,
            axis1: Vec3::ZERO,
            axis2: Vec3::ZERO,
            square_width: 0.0,
            square_height: 0.0,
            plane: ColliderPlane::default(),
            center: Vec3::ZERO,
            rotation: Mat3::IDENTITY,
            node_world: None,
            owner_world: NiTransform::default(),
            cached_node: sentinel_transform(),
            cached_owner: sentinel_transform(),
            has_next: false,
        }
    }
}

impl PlanarCollider {
    /// 平面の更新: 平面が零か変換が変わった場合だけ再計算し、次へ伝える
    /// （伝播先は名前つきシーム）。
    pub fn update(&mut self) {
        let zero_plane = ColliderPlane { normal: Vec3::ZERO, constant: 0.0 };
        let transforms_changed = self.node_world.is_some()
            && (self.cached_node != self.node_world.unwrap() || self.cached_owner != self.owner_world);
        if self.plane == zero_plane || transforms_changed {
            self.center = Vec3::ZERO;
            self.rotation = Mat3::IDENTITY;
            let mut normal = self.axis1.cross(self.axis2);
            unitize(&mut normal);
            let mut w = self.width;
            let mut h = self.height;
            if let Some(node_world) = self.node_world {
                let owner_world = self.owner_world;
                let inverse = invert_transform(&owner_world);
                let relative = inverse.compose(&node_world);
                self.center = relative.translation;
                self.rotation = relative.rotation;
                normal = self.rotation * normal;
                unitize(&mut normal);
                w *= relative.scale;
                h *= relative.scale;
                self.cached_node = node_world;
                self.cached_owner = owner_world;
            }
            w *= 0.5;
            h *= 0.5;
            self.square_width = w * w;
            self.square_height = h * h;
            self.plane = ColliderPlane::from_point(normal, self.center);
        }
    }
}
