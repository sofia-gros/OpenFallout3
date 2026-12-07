//! B054: Havok 接触アトム処理・単一接触ソルバ・クラス複製・1n マシン (台帳 G031 前半)。
//! 一致基準は計算トレース。外部テーブル値や未移植のディスパッチャ呼び出しは
//! 名前付きシーム (引数の定数構造体／クロージャ) として明示する。

use glam::{Mat3, Vec3, Vec4};

fn sub4(a: Vec4, b: Vec4) -> Vec4 { a - b }

#[derive(Clone, Copy, Default)]
pub struct ContactPointData {
    pub location: Vec4,
    pub direction: Vec4,
}

#[derive(Clone, Copy, Default)]
pub struct ContactPropertyData {
    pub flags: u32,
    pub friction: u8,
    pub restitution: u8,
    pub max_impulse: u8,
    pub impulse: f32,
    pub projected_velocity: f32,
    pub internal04: f32,
}

#[derive(Clone, Copy, Default)]
pub struct ContactBody {
    pub linear: Vec3,
    pub angular: Vec3,
    pub inverse_mass: f32,
    pub callback_flags: u32,
}

pub struct ContactAtomConstants {
    pub restitution_gate: f32,
    pub default_max_impulse: f32,
    pub impulse_scale: f32,
    pub projected_scale: f32,
    pub decode_table: [f32; 256],
    pub velocity_threshold: f32,
}

pub type DecodeRestitution = fn(u8) -> f32;

#[derive(Clone, Copy, Default)]
pub struct SolverParameters {
    pub normal: Vec4,
    pub friction: f32,
    pub restitution: f32,
    pub unk20: f32,
    pub unk24: f32,
    pub relative_velocity: f32,
    pub max_impulse: f32,
    pub rejected: bool,
}

pub struct ContactContext<'a> {
    /// 1つ目の剛体への参照番号 (シーム識別子)。
    pub body_a: usize,
    pub body_b: usize,
    pub projected_velocity: f32,
    pub relative_velocity: f32,
    pub point_index: usize,
    pub property_index: usize,
    /// 呼び出し側データへの不変参照シーム。
    pub data_tag: &'a (),
}

#[allow(clippy::too_many_arguments)]
pub fn process_contact_atom(
    points: &mut [ContactPointData],
    properties: &mut [ContactPropertyData],
    body_a: &ContactBody,
    body_b: &ContactBody,
    transform_a_pos: Vec3,
    transform_b_pos: Vec3,
    step: f32,
    constants: &ContactAtomConstants,
    decode: DecodeRestitution,
    mut on_event: impl FnMut(&mut ContactContext),
    mut on_body_callback: impl FnMut(usize, &ContactContext),
    mut solve_bound: impl FnMut(&ContactPointData, &mut SolverParameters) -> f32,
    mut on_rejected: impl FnMut(usize, usize),
    entity_flags: &mut u32,
) -> (usize, bool) {
    let mut processed = 0usize;
    for i in 0..points.len() {
        let property = properties[i];
        if property.flags & 1 == 0 { continue; }
        let point = points[i];
        let offset_a = point.location.truncate() - transform_a_pos;
        let velocity_a = body_a.angular.cross(offset_a) + body_a.linear;
        let offset_b = point.location.truncate() - transform_b_pos;
        let velocity_b = body_b.angular.cross(offset_b) + body_b.linear;
        let relative = velocity_a - velocity_b;
        let normal = point.direction;
        let projected_velocity = relative.dot(normal.truncate());
        let mut context = ContactContext { body_a: 0, body_b: 1, projected_velocity, relative_velocity: projected_velocity, point_index: i, property_index: i, data_tag: &() };
        on_event(&mut context);
        if body_a.callback_flags != 0 { on_body_callback(0, &context); }
        if body_b.callback_flags != 0 { on_body_callback(1, &context); }
        let restitution = decode(property.restitution);
        let relative_velocity = context.relative_velocity;
        let prop = &mut properties[i];
        if relative_velocity < -constants.velocity_threshold && constants.restitution_gate < restitution {
            let mut parameters = SolverParameters {
                normal,
                friction: constants.decode_table[property.friction as usize],
                restitution,
                unk20: 0.0,
                unk24: 0.0,
                relative_velocity,
                max_impulse: constants.default_max_impulse,
                rejected: false,
            };
            if property.max_impulse != 0 {
                parameters.max_impulse = constants.decode_table[property.max_impulse as usize];
            }
            let _bound = solve_bound(&point, &mut parameters);
            if parameters.rejected { on_rejected(i, i); }
            prop.impulse = 0.0;
            prop.projected_velocity = normal.w;
        } else {
            let mass = body_a.inverse_mass + body_b.inverse_mass;
            let inverse = (1.0f64 / (mass as f64 + 1.000000013351432e-10)) as f32;
            prop.impulse = (inverse * constants.impulse_scale * relative_velocity) * (1.0 + decode(property.restitution));
            let mut projected = relative_velocity * decode(property.restitution) * step;
            projected *= constants.projected_scale;
            prop.internal04 = projected;
            prop.projected_velocity = projected + normal.w;
        }
        prop.flags &= !1;
        processed += 1;
    }
    // 正典の末尾副作用: 所有者エンティティのフラグ bit0 を落とす (ループ有無によらず無条件)。
    *entity_flags &= !1;
    (processed, true)
}

#[derive(Clone, Copy)]
pub struct SolverAccumulator {
    pub is_identity_rotation: bool,
    pub center: Vec4,
    pub linear: Vec4,
    pub angular_local: Vec4,
    pub diagonal: [f32; 4],
    pub rotation: Mat3,
}

impl SolverAccumulator {
    fn diag(&self, i: usize) -> f32 { self.diagonal[i] }
}

#[derive(Clone, Copy, Default)]
pub struct SolverInput {
    pub offset: Vec4,
    pub inertia: Mat3,
    pub center_offset: f32,
}

#[derive(Clone, Copy, Default)]
pub struct SolverVelocity {
    pub linear: Vec4,
    pub angular: Vec4,
}

/// 法線に直交するベクトルを作る (正典のローカル補助関数 perpendicular の逐語移植)。
/// 最も小さい成分の軸を選び、残り 2 成分を入れ替えて片方を反転する。
pub fn perpendicular(v: Vec3) -> Vec3 {
    let mut least = 0usize;
    let mut first = 1usize;
    let mut second = 2usize;
    let mut a = v.x.abs();
    let b = v.y.abs();
    let c = v.z.abs();
    if b < a { first = 0; least = 1; a = b; }
    if c < a { second = least; least = 2; }
    let _ = least;
    let mut r = Vec3::ZERO;
    let comps = [v.x, v.y, v.z];
    let mut out = [0.0f32; 3];
    out[first] = comps[second];
    out[second] = -comps[first];
    r.x = out[0]; r.y = out[1]; r.z = out[2];
    r
}

/// 法線から正規直交基底を作る (正典のローカル補助関数 basis の逐語移植)。
/// 列0 = 法線、列1 = perpendicular を正規化したもの、列2 = 法線 × 列1。
pub fn contact_basis(normal: Vec3) -> Mat3 {
    let col1_raw = perpendicular(normal);
    let len_sq = col1_raw.length_squared();
    let col1 = if len_sq != 0.0 { col1_raw * (1.0 / len_sq.sqrt()) } else { col1_raw };
    let col2 = normal.cross(col1);
    Mat3::from_cols(normal, col1, col2)
}

/// 単一接触ソルバ入口 (G031-47)。仮想呼び出し群と行列合成 (別 VA の行列メソッド) はクロージャシーム。
#[allow(clippy::too_many_arguments)]
pub fn solve_single_contact(
    contact_offset: Vec4,
    contact_axis_source: Vec4,
    acc_a: &mut SolverAccumulator,
    acc_b: &mut SolverAccumulator,
    owner_kind_a: u32,
    owner_kind_b: u32,
    owner_a_vel: &mut (Vec4, Vec4),
    owner_b_vel: &mut (Vec4, Vec4),
    mut pre_solve: impl FnMut(&[SolverInput; 2], &[SolverVelocity; 2]),
    mut combine_scaled_rotation: impl FnMut(Mat3, Mat3) -> Mat3,
    mut build_cache: impl FnMut(&[SolverInput; 2], &Mat3) -> u64,
    mut solve_cache: impl FnMut(u64, &mut [SolverVelocity; 2]) -> f32,
    mut post_solve: impl FnMut(f32, &[SolverInput; 2], &[SolverVelocity; 2]),
) -> f32 {
    let accs = [&*acc_a, &*acc_b];
    let mut inputs = [SolverInput::default(); 2];
    let mut velocities = [SolverVelocity::default(); 2];
    for i in 0..2 {
        let acc = accs[i];
        inputs[i].center_offset = acc.diag(3);
        inputs[i].offset = sub4(contact_offset, Vec4::splat(acc.diag(3)));
        velocities[i].linear = acc.linear;
        if acc.is_identity_rotation {
            velocities[i].angular = acc.angular_local;
            let mut m = Mat3::ZERO;
            m.x_axis.x = acc.diag(0);
            m.y_axis.y = acc.diag(1);
            m.z_axis.z = acc.diag(2);
            inputs[i].inertia = m;
        } else {
            velocities[i].angular = Vec4::from((acc.rotation.transpose() * acc.angular_local.truncate(), 0.0));
            // 対角スケーリング: 回転の列 j に対角成分 j を掛ける (setDiagonalMul)。
            let scaled = Mat3::from_cols(
                acc.rotation.x_axis * acc.diag(0),
                acc.rotation.y_axis * acc.diag(1),
                acc.rotation.z_axis * acc.diag(2),
            );
            // 正典: 行列合成メソッド (別 VA) で scaled と回転を合成し、次に逆行列化メソッドを呼ぶ。
            inputs[i].inertia = combine_scaled_rotation(scaled, acc.rotation).inverse();
        }
    }
    // 接触軸 (法線) から正規直交基底を構築する (正典ローカル関数の移植)。
    let axes = contact_basis(contact_axis_source.truncate());
    pre_solve(&inputs, &velocities);
    let cache = build_cache(&inputs, &axes);
    let result = solve_cache(cache, &mut velocities);
    post_solve(result, &inputs, &velocities);
    // 書き戻しは正典の順序: A線形 → A所有者 → B線形 → B所有者 → A角 → B角。
    acc_a.linear = velocities[0].linear;
    if owner_kind_a != 7 {
        owner_a_vel.0 = velocities[0].linear;
        owner_a_vel.1 = velocities[0].angular;
    }
    acc_b.linear = velocities[1].linear;
    if owner_kind_b != 7 {
        owner_b_vel.0 = velocities[1].linear;
        owner_b_vel.1 = velocities[1].angular;
    }
    if acc_a.is_identity_rotation { acc_a.angular_local = velocities[0].angular; } else {
        acc_a.angular_local = Vec4::from((acc_a.rotation * velocities[0].angular.truncate(), 0.0));
    }
    if acc_b.is_identity_rotation { acc_b.angular_local = velocities[1].angular; } else {
        acc_b.angular_local = Vec4::from((acc_b.rotation * velocities[1].angular.truncate(), 0.0));
    }
    result
}

pub struct ClassCopyOwner {
    pub capacity_and_flags: u32,
    pub records: Vec<ClassRecord>,
}

#[derive(Clone, Default)]
pub struct ClassRecord {
    pub output: Option<ClassDef>,
    pub offsets_initialized: bool,
}

#[derive(Clone, Default)]
pub struct ClassDef {
    pub name: String,
    pub parent: Option<String>,
    pub enums: Vec<String>,
    pub members: Vec<String>,
    pub defaults: Vec<u8>,
    pub flags: u32,
    pub interfaces: Vec<String>,
}

impl ClassCopyOwner {
    /// クラス複製 (G031-00a29960)。親の再配置・列挙/メンバ/既定値の深い複写は
    /// 正典では別 VA の関数であり、引数と呼び出し順を正典通りに保ったクロージャシームとする。
    /// メンバ複写シームには (メンバ列, 元の列挙列, 複写済み列挙列) を正典の引数順で渡す。
    pub fn copy_class(
        &mut self,
        source: &ClassDef,
        optional_name: Option<&str>,
        mut convert_parent: impl FnMut(&str) -> String,
        mut copy_enums: impl FnMut(&[String]) -> Vec<String>,
        mut copy_members: impl FnMut(&[String], &[String], &[String]) -> Vec<String>,
        mut copy_defaults: impl FnMut(&[u8]) -> Vec<u8>,
    ) -> usize {
        let previous = self.records.len();
        let required = previous + 1;
        let capacity = (self.capacity_and_flags & 0x3fff_ffff) as usize;
        if capacity < required {
            let mut grown = capacity * 2;
            if required >= grown { grown = required; }
            self.capacity_and_flags = (self.capacity_and_flags & !0x3fff_ffff) | (grown as u32 & 0x3fff_ffff);
            self.records.reserve(grown.saturating_sub(capacity));
        }
        // 正典の順序: 親の変換 (親がある場合のみ) → 名前選択 → 列挙複写 → メンバ複写 → 既定値複写 → 最終設定。
        let parent = source.parent.as_ref().map(|p| convert_parent(p));
        let name = optional_name.unwrap_or(&source.name).to_string();
        let copied_enums = copy_enums(&source.enums);
        let copied_members = copy_members(&source.members, &source.enums, &copied_enums);
        let copied_defaults = copy_defaults(&source.defaults);
        let output = ClassDef {
            name,
            parent,
            enums: copied_enums,
            members: copied_members,
            defaults: copied_defaults,
            flags: source.flags,
            interfaces: source.interfaces.clone(),
        };
        self.records.push(ClassRecord { output: Some(output), offsets_initialized: true });
        previous
    }
}

