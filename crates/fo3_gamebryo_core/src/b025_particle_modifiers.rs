//! B025 ドラフト: パーティクル系モディファイア (抗力・位置・重力) と
//! ボリュームエミッタの関数群。
//!
//! 純粋計算 (位置積分・複製時のフィールドコピー・等値判定・読み込みの
//! バージョンゲート) はトレース通りに写し、ストリームやクローン基底など
//! 外部依存は名前付きシーム (クロージャ引数) として明示する。

/// 3 成分ベクトル (パーティクル計算用)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

impl Vec3 {
    /// 成分ごとの加算。
    pub fn add(self, other: Vec3) -> Vec3 {
        Vec3 { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }
    /// スカラー倍。
    pub fn scale(self, s: f32) -> Vec3 {
        Vec3 { x: self.x * s, y: self.y * s, z: self.z * s }
    }
}

// ---------------------------------------------------------------- 抗力

/// 抗力モディファイアのデータ。原典トレース: 親は 0、抗力方向は単位 X、
/// 抗力強度は 0.05、2 つの光パラメータは無限大で構築される。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragModifierData {
    /// 親オブジェクトへの参照スロット (構築時は空 = 0 相当)。
    pub has_parent: bool,
    /// 抗力方向。
    pub drag_direction: Vec3,
    /// 抗力強度 (割合)。
    pub drag_percentage: f32,
    /// 範囲パラメータ。
    pub range: f32,
    /// 減衰パラメータ。
    pub falloff: f32,
}

impl DragModifierData {
    /// 既定構築。原典トレースの初期化列そのまま。
    pub fn new_default() -> Self {
        DragModifierData {
            has_parent: false,
            drag_direction: Vec3 { x: 1.0, y: 0.0, z: 0.0 },
            drag_percentage: 0.05,
            range: f32::INFINITY,
            falloff: f32::INFINITY,
        }
    }

    /// 複製。原典トレース: 基底のメンバコピー (シーム) の後に 6 フィールド
    /// (親・方向・強度・範囲・減衰ほか) を順にコピーする。本構造では
    /// 全フィールドを値コピーする。
    pub fn clone_fields(&self) -> Self {
        *self
    }

    /// 等値判定。原典トレース: 基底等値 (シーム) が真で、対象ポインタの
    /// 有無が一致し、両方ある場合はその等値も真で、方向ベクトル等値が
    /// 偽のときは 3 つのスカラーが全て等しい場合のみ真。
    pub fn equals(
        &self,
        other: &DragModifierData,
        base_equal: bool,
        linked_equal: impl Fn() -> bool,
    ) -> bool {
        if !base_equal {
            return false;
        }
        if self.has_parent && !other.has_parent {
            return false;
        }
        if !self.has_parent && other.has_parent {
            return false;
        }
        if self.has_parent && other.has_parent && !linked_equal() {
            return false;
        }
        if self.drag_direction != other.drag_direction
            && other.drag_percentage == self.drag_percentage
            && other.range == self.range
            && other.falloff == self.falloff
        {
            return true;
        }
        false
    }
}

/// 抗力モディファイアの読み込み順序を表すステップ (トレース由来)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragLoadStep {
    /// 基底モディファイアの読み込み。
    BaseModifier,
    /// 親オブジェクトのリンク読み込み (仮想スロット経由)。
    ParentLink,
    /// 抗力方向 (3 成分) の読み込み。
    DragDirection,
    /// 抗力強度の読み込み。
    DragStrength,
    /// 範囲パラメータの読み込み。
    FirstParameter,
    /// 減衰パラメータの読み込み。
    SecondParameter,
}

/// 抗力読み込みのステップ列。原典トレースの呼び出し順そのまま。
pub fn drag_load_steps() -> [DragLoadStep; 6] {
    [
        DragLoadStep::BaseModifier,
        DragLoadStep::ParentLink,
        DragLoadStep::DragDirection,
        DragLoadStep::DragStrength,
        DragLoadStep::FirstParameter,
        DragLoadStep::SecondParameter,
    ]
}

/// 抗力モディファイアのビューア文字列のラベル列。原典トレース:
/// 基底の保存 (シーム) の後、名前・対象名・軸・割合・範囲・減衰の順に
/// 追加される。対象が無い場合の表示名は "None" 相当の既定文字列で、
/// ここでは対象名スロットをそのまま返す。
pub fn drag_viewer_labels() -> [&'static str; 5] {
    ["Drag Object", "Drag Axis", "Percentage", "Range", "Falloff"]
}

// ---------------------------------------------------------------- 位置

/// 位置モディファイアの基底フィールド。原典トレース: 名前は空文字列、
/// 更新順序 0、対象なし、有効フラグ真で構築される。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionModifierBase {
    /// 名前 (構築時は空)。
    pub name: String,
    /// 更新順序。
    pub update_order: u32,
    /// 対象への参照スロット (構築時は空)。
    pub has_target: bool,
    /// 有効フラグ。
    pub active: bool,
}

impl PositionModifierBase {
    /// 既定構築。原典トレースの代入列そのまま。
    pub fn new_default() -> Self {
        PositionModifierBase { name: String::new(), update_order: 0, has_target: false, active: true }
    }
}

/// パーティクル 1 個分の速度と最終時刻。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParticleVelocity {
    /// x 速度。
    pub x: f32,
    /// y 速度。
    pub y: f32,
    /// z 速度。
    pub z: f32,
    /// 最終更新時刻。
    pub last_time: f32,
}

/// 位置の積分。原典トレース: まず基底フック (シーム) を呼び、次に各
/// パーティクルについて dt = 時刻 - 最終時刻 を 2 段階で作り、速度 * dt を
/// 位置へ加え、最終時刻を現在時刻へ更新する。
pub fn integrate_particle_positions(
    time: f32,
    particles: &mut [ParticleVelocity],
    positions: &mut [Vec3],
    base_hook: impl FnOnce(),
) {
    base_hook();
    for index in 0..particles.len() {
        let mut dt = time;
        dt -= particles[index].last_time;
        let v = Vec3 {
            x: particles[index].x * dt,
            y: particles[index].y * dt,
            z: particles[index].z * dt,
        };
        positions[index].x += v.x;
        positions[index].y += v.y;
        positions[index].z += v.z;
        particles[index].last_time = time;
    }
}

// ---------------------------------------------------------------- 重力

/// 重力モディファイアのデータ。複製トレースでコピーされる 7 フィールド。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GravityModifierData {
    /// 重力方向。
    pub gravity_direction: Vec3,
    /// 距離減衰。
    pub distance_decay: f32,
    /// 強さ。
    pub strength: f32,
    /// 要求種別。
    pub request_type: i32,
    /// 乱流の量。
    pub turbulence_amount: f32,
    /// スケール。
    pub scale: f32,
    /// フィールドフラグ。
    pub field_flag: bool,
}

impl GravityModifierData {
    /// 複製時のフィールドコピー。原典トレース: 基底コピー (呼び出し側の
    /// シーム) の後、方向・距離減衰・値・要求種別・乱流量・スケール・
    /// フィールドフラグの順にコピーされる。
    pub fn copy_fields_from(&mut self, source: &GravityModifierData) {
        self.gravity_direction = source.gravity_direction;
        self.distance_decay = source.distance_decay;
        self.strength = source.strength;
        self.request_type = source.request_type;
        self.turbulence_amount = source.turbulence_amount;
        self.scale = source.scale;
        self.field_flag = source.field_flag;
    }
}

/// 重力モディファイア読み込みのバージョンゲート。原典トレース:
/// 基底読み込み・バージョン読み取り・方向読み込みの後、2 フィールドを
/// 読み、種別を読み、形式バージョンが 0x0a00010e 以上なら 2 フィールド
/// 追加、ユーザーバージョンが 20 より大なら 1 フィールド追加で読む。
/// 戻り値は追加で読むフィールド数の列 (段階ごと)。
pub fn gravity_load_extra_field_counts(nif_version: u32, user_version: u32) -> (u32, u32) {
    let versioned = if nif_version >= 0x0a00_010e { 2 } else { 0 };
    let user = if versioned > 0 && user_version > 20 { 1 } else { 0 };
    (versioned, user)
}

/// 重力モディファイア保存時のフィールド書き込みサイズ列。原典トレース:
/// 基底保存・ヘッダ書き込み・方向書き込みの後、4 バイトフィールドを
/// 5 個、最後に 1 バイトフィールドを 1 個書く。
pub fn gravity_save_field_sizes() -> [u32; 6] {
    [4, 4, 4, 4, 4, 1]
}

/// 力の種別名。原典トレース: 0 は平面、1 は球面、それ以外は不明。
pub fn gravity_force_type_name(force_type: i32) -> &'static str {
    match force_type {
        0 => "FORCE_PLANAR",
        1 => "FORCE_SPHERICAL",
        _ => "Unknown",
    }
}

/// 重力対象の表示名。原典トレース: 対象がある場合はその名前、無い場合は
/// "None"。
pub fn gravity_object_display_name(object_name: Option<&str>) -> &str {
    object_name.unwrap_or("None")
}

/// 重力ビューア文字列のラベル列 (対象・軸の後に続く分)。原典トレースの
/// 追加順そのまま。
pub fn gravity_viewer_labels() -> [&'static str; 6] {
    ["Decay", "Strength", "Turbulence", "TurbulenceScale", "Force Type", "WorldAligned"]
}

/// 重力更新の中核 (平面・減衰なし・乱流なしの分岐)。原典トレース:
/// 有効数が 0 なら即時復帰し、発生源強度 = 属性強度 * 係数 (シーム)、
/// 各パーティクルについて s = (経過 - 有効時刻) * 発生源強度 とし、
/// 力方向 * s を位置へ加える。その他の分岐 (減衰・乱流・放射) は
/// 名前付きシームとして呼び出し側が処理する。
#[allow(clippy::too_many_arguments)]
pub fn gravity_apply_planar(
    active_count: u16,
    elapsed: f32,
    attribute_strength: f64,
    strength_coefficient: f64,
    force_direction: Vec3,
    particles: &mut [ParticleVelocity],
    positions: &mut [Vec3],
) {
    if active_count == 0 {
        return;
    }
    let source_strength = (attribute_strength * strength_coefficient) as f32;
    let count = (active_count as usize).min(particles.len());
    for i in 0..count {
        let s = (elapsed - particles[i].last_time) * source_strength;
        let displacement = force_direction.scale(s);
        positions[i] = positions[i].add(displacement);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_defaults_match_trace_literals() {
        let d = DragModifierData::new_default();
        assert!(!d.has_parent);
        assert_eq!(d.drag_direction, Vec3 { x: 1.0, y: 0.0, z: 0.0 });
        assert_eq!(d.drag_percentage, 0.05);
        assert_eq!(d.range, f32::INFINITY);
        assert_eq!(d.falloff, f32::INFINITY);
    }

    #[test]
    fn position_modifier_defaults_match_trace() {
        let m = PositionModifierBase::new_default();
        assert_eq!(m.name, "");
        assert_eq!(m.update_order, 0);
        assert!(!m.has_target);
        assert!(m.active);
    }

    #[test]
    fn integrate_positions_uses_per_particle_dt() {
        let mut parts = vec![
            ParticleVelocity { x: 2.0, y: 0.0, z: -1.0, last_time: 1.0 },
            ParticleVelocity { x: 0.0, y: 3.0, z: 0.0, last_time: 2.5 },
        ];
        let mut pos = vec![Vec3::default(), Vec3::default()];
        integrate_particle_positions(3.0, &mut parts, &mut pos, || {});
        // dt は 3.0-1.0=2.0 と 3.0-2.5=0.5 (トレース由来のリテラル計算)
        assert_eq!(pos[0], Vec3 { x: 4.0, y: 0.0, z: -2.0 });
        assert_eq!(pos[1], Vec3 { x: 0.0, y: 1.5, z: 0.0 });
        assert_eq!(parts[0].last_time, 3.0);
        assert_eq!(parts[1].last_time, 3.0);
    }

    #[test]
    fn gravity_load_gates_match_trace_thresholds() {
        assert_eq!(gravity_load_extra_field_counts(0x0a00_010d, 21), (0, 0));
        assert_eq!(gravity_load_extra_field_counts(0x0a00_010e, 20), (2, 0));
        assert_eq!(gravity_load_extra_field_counts(0x0a00_010e, 21), (2, 1));
    }

    #[test]
    fn gravity_save_sizes_and_force_names() {
        assert_eq!(gravity_save_field_sizes(), [4, 4, 4, 4, 4, 1]);
        assert_eq!(gravity_force_type_name(0), "FORCE_PLANAR");
        assert_eq!(gravity_force_type_name(1), "FORCE_SPHERICAL");
        assert_eq!(gravity_force_type_name(7), "Unknown");
        assert_eq!(gravity_object_display_name(None), "None");
    }

    #[test]
    fn drag_equality_branches() {
        let a = DragModifierData::new_default();
        let mut b = a;
        b.drag_direction = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
        // 方向が違い他が等しい場合は真 (トレースの否定条件の形)
        assert!(a.equals(&b, true, || true));
        b.range = 1.0;
        assert!(!a.equals(&b, true, || true));
        assert!(!a.equals(&a, false, || true));
    }


    #[test]
    fn gravity_planar_application() {
        let mut parts = vec![ParticleVelocity { last_time: 0.5, ..Default::default() }];
        let mut pos = vec![Vec3::default()];
        gravity_apply_planar(1, 1.5, 2.0, 0.25, Vec3 { x: 0.0, y: 0.0, z: 4.0 }, &mut parts, &mut pos);
        // 強度 = 2.0*0.25 = 0.5、s = (1.5-0.5)*0.5 = 0.5、変位 z = 4*0.5 = 2
        assert_eq!(pos[0].z, 2.0);
        gravity_apply_planar(0, 1.5, 2.0, 0.25, Vec3::default(), &mut parts, &mut pos);
        assert_eq!(pos[0].z, 2.0);
    }
}
