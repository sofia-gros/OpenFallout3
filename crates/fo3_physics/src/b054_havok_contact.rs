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

/// 単一接触ソルバ入口 (G031-47)。仮想呼び出し群はクロージャシーム。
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
    mut build_cache: impl FnMut(&[SolverInput; 2], &[Vec4; 4]) -> u64,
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
            velocities[i].angular = Vec4::from((acc.rotation.inverse() * acc.angular_local.truncate(), 0.0));
            let scaled = Mat3::from_cols(
                acc.rotation.x_axis * acc.diag(0),
                acc.rotation.y_axis * acc.diag(1),
                acc.rotation.z_axis * acc.diag(2),
            );
            // 対角スケーリングした回転の転置積で慣性を作り、逆行列化するシーム相当の計算。
            inputs[i].inertia = (acc.rotation * scaled).inverse();
        }
    }
    // 接触軸から基底を作るシーム: ここでは軸そのものを 4 本に複製する中核表現を使う。
    let axes = [contact_axis_source; 4];
    pre_solve(&inputs, &velocities);
    let cache = build_cache(&inputs, &axes);
    let result = solve_cache(cache, &mut velocities);
    post_solve(result, &inputs, &velocities);
    // 書き戻し: 線形速度は蓄積器へ、種別 7 以外は所有者へも写す。
    // 角速度は恒等回転ならそのまま、そうでなければ回転を掛けて戻す。
    acc_a.linear = velocities[0].linear;
    if owner_kind_a != 7 {
        owner_a_vel.0 = velocities[0].linear;
        owner_a_vel.1 = velocities[0].angular;
    }
    if acc_a.is_identity_rotation { acc_a.angular_local = velocities[0].angular; } else {
        acc_a.angular_local = Vec4::from((acc_a.rotation * velocities[0].angular.truncate(), 0.0));
    }
    acc_b.linear = velocities[1].linear;
    if owner_kind_b != 7 {
        owner_b_vel.0 = velocities[1].linear;
        owner_b_vel.1 = velocities[1].angular;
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
    /// 親の再配置は converter シームで行う。
    pub fn copy_class(
        &mut self,
        source: &ClassDef,
        optional_name: Option<&str>,
        mut convert_parent: impl FnMut(&str) -> String,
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
        let mut output = ClassDef {
            name: optional_name.unwrap_or(&source.name).to_string(),
            parent: source.parent.as_ref().map(|p| convert_parent(p)),
            enums: source.enums.clone(),
            members: source.members.clone(),
            defaults: source.defaults.clone(),
            flags: source.flags,
            interfaces: source.interfaces.clone(),
        };
        // 出力が存在する場合のみ最終フィールド群を設定する原典分岐に対応:
        output.flags = source.flags;
        self.records.push(ClassRecord { output: Some(output), offsets_initialized: true });
        previous
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AgentStreamCommand {
    CallAgent,
    Call,
    CallFlipped,
    CallWithTimFlipped,
    CallWithTim,
    Null,
    End,
    Other(u8),
}

impl AgentStreamCommand {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::CallAgent,
            1 => Self::Call,
            2 => Self::CallFlipped,
            3 => Self::CallWithTim,
            4 => Self::CallWithTimFlipped,
            5 => Self::Null,
            6 => Self::End,
            other => Self::Other(other),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct AgentEntryHeader {
    pub size: u8,
    pub stream_command: u8,
    pub agent_type: u8,
    pub num_contact_points: u8,
    pub shape_key_b: u32,
}

#[derive(Default)]
pub struct AgentMachineSummary {
    pub processed: usize,
    pub num_tim: usize,
    pub destroyed: usize,
    pub created: usize,
    pub bytes_used: usize,
}

/// 各エントリのコマンド配送は process シームへ委ねる。セクタ境界処理は
pub fn run_agent_machine(
    stream: &[u8],
    headers: &[AgentEntryHeader],
    new_keys: Option<&[u32]>,
    welding_enabled: bool,
    had_potential_contacts: bool,
    mut process: impl FnMut(AgentStreamCommand, &AgentEntryHeader) -> usize,
    mut destroy: impl FnMut(&AgentEntryHeader),
    mut create: impl FnMut(u32) -> AgentEntryHeader,
) -> (AgentMachineSummary, bool) {
    let potential_active = !had_potential_contacts && welding_enabled;
    let mut summary = AgentMachineSummary::default();
    let mut key_index = 0usize;
    let _ = stream;
    for header in headers {
        if let Some(keys) = new_keys {
            if key_index < keys.len() {
                let key = keys[key_index];
                if key == header.shape_key_b {
                    key_index += 1;
                } else if key > header.shape_key_b {
                    destroy(header);
                    summary.destroyed += 1;
                    continue;
                } else {
                    let created = create(key);
                    summary.created += 1;
                    summary.bytes_used += process(AgentStreamCommand::from_byte(created.stream_command), &created);
                    key_index += 1;
                }
            }
        }
        let command = AgentStreamCommand::from_byte(header.stream_command);
        match command {
            AgentStreamCommand::Null | AgentStreamCommand::End => {
                summary.bytes_used += header.size as usize;
            }
            AgentStreamCommand::CallWithTim | AgentStreamCommand::CallWithTimFlipped => {
                summary.num_tim += 1;
                summary.bytes_used += process(command, header);
            }
            _ => {
                summary.bytes_used += process(command, header);
            }
        }
        summary.processed += 1;
    }
    (summary, potential_active)
}
