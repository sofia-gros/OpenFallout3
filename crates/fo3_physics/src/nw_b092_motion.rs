//! B092 ドラフト (スウェプト変換 / モーション状態系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。
//! 補間カーネル (_lerp2 / calcTransAtT1) はシーム。

use crate::nw_b092_types::*;

/// VA 00976ae0 の対象レコード: 先頭 2 float と 16 float の値列を持つ
/// 質量特性レコード (unk08/unk0c はコピー対象外の原典形)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MassPropsRecord {
    pub first: f32,
    pub second: f32,
    pub unk08: u32,
    pub unk0c: u32,
    pub values: [f32; 16],
}

/// VA 00976ae0: コピー構築。first / second と values[0..16] をコピーする
/// (unk08 / unk0c はトレースに現れないため触らない)。
pub fn mass_props_record_copy(dst: &mut MassPropsRecord, src: &MassPropsRecord) {
    dst.first = src.first;
    dst.second = src.second;
    for i in 0..16 {
        dst.values[i] = src.values[i];
    }
}

/// VA 00976b60 の対象レコード: 0x80 バイト分の float 列と末尾 4 float。
/// 構築では全て 0 にし、対角 3 成分 (values の 20, 25, 30 番目 =
/// オフセット 0x50/0x64/0x78) を 1 にする。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassElementRecord {
    pub values: [f32; 36],
}

impl Default for MassElementRecord {
    fn default() -> Self {
        Self { values: [0.0; 36] }
    }
}

/// VA 00976b60: デフォルト構築。
pub fn mass_element_record_new() -> MassElementRecord {
    let mut r = MassElementRecord::default();
    for v in r.values.iter_mut() {
        *v = 0.0;
    }
    r.values[20] = 1.0;
    r.values[25] = 1.0;
    r.values[30] = 1.0;
    r
}

/// VA 00976c10 の対象: 位置と AABB を持つオブジェクト。
#[derive(Clone, Copy, Debug, Default)]
pub struct TrackedObject {
    pub pos: V4,
    pub aabb_min: V4,
    pub aabb_max: V4,
}

/// VA 00976c10: 差分 d = p - pos を作り pos を p で置き換え、差分を
/// 回転シームで回して AABB の最小・最大へ加える (Add3: 先頭 3 成分)。
pub fn tracked_object_move(obj: &mut TrackedObject, p: V4, rotate: impl Fn(&TrackedObject, V4) -> V4) {
    let d = V4::sub4(p, obj.pos);
    obj.pos = p;
    let r = rotate(obj, d);
    obj.aabb_min = V4::new(obj.aabb_min.x + r.x, obj.aabb_min.y + r.y, obj.aabb_min.z + r.z, obj.aabb_min.w);
    obj.aabb_max = V4::new(obj.aabb_max.x + r.x, obj.aabb_max.y + r.y, obj.aabb_max.z + r.z, obj.aabb_max.w);
}

/// スウェプト変換: 重心 2 点 (w に時刻/逆Δt) と回転 2 点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SweptTransform {
    pub com0: V4,
    pub com1: V4,
    pub rot0: V4,
    pub rot1: V4,
}

/// 補間値のシーム型: (スウェプト変換, 時刻) → 補間係数。
pub type InterpFn<'a> = &'a dyn Fn(&SweptTransform, f32) -> f32;
/// 補間カーネルのシーム型: (スウェプト変換, 係数, 出力変換)。
pub type LerpFn<'a> = &'a dyn Fn(&SweptTransform, f32, &mut Transform);
/// T1 変換確定のシーム型。
pub type CalcTransFn<'a> = &'a dyn Fn(&SweptTransform, &mut Transform);

/// モーション状態 (抜粋)。
#[derive(Clone, Copy, Debug, Default)]
pub struct MotionState {
    pub swept: SweptTransform,
    pub transform: Transform,
    pub delta_angle: V4,
}

/// VA 00976cd0: 補間値をシームで求め、補間カーネルシームを呼ぶ。
pub fn swept_transform_at(swept: &SweptTransform, t: f32, interp: InterpFn, lerp: LerpFn, out: &mut Transform) {
    let r = interp(swept, t);
    lerp(swept, r, out);
}

/// VA 009773a0: 係数 r をそのまま補間カーネルシームへ渡す。
pub fn swept_transform_at_factor(swept: &SweptTransform, r: f32, lerp: LerpFn, out: &mut Transform) {
    lerp(swept, r, out);
}

/// VA 009776f0: 時刻を前進させる。補間係数は EPSILON で下限を付け、
/// 新しい逆Δt = 旧逆Δt / t、重心 1 を補間し w へ逆Δt を書き、
/// deltaAngle を t 倍し、T1 変換を確定シームで更新する。
/// 逆Δt の取得はシーム引数 (inv_delta_time)。
pub fn motion_state_advance(
    time: f32,
    ms: &mut MotionState,
    interp: InterpFn,
    inv_delta_time: impl Fn(&SweptTransform) -> f32,
    lerp: LerpFn,
    calc_trans: CalcTransFn,
) {
    let st = &mut ms.swept;
    let t = interp(st, time).max(f32::EPSILON);
    let new_inv_delta_time = inv_delta_time(st) / t;
    // 補間カーネルは rot1 へ書き込む原典形のため、rot1 を回転行列へ
    // 往復させて lerp シームへ委ねる。
    swept_lerp_rotation(st, t, lerp);
    st.com1 = V4::interpolate4(st.com0, st.com1, t);
    st.com1.w = new_inv_delta_time;
    ms.delta_angle = ms.delta_angle.mul4(t);
    let mut tr = ms.transform;
    calc_trans(st, &mut tr);
    ms.transform = tr;
}

/// rot1 への補間書き込みを担う補助: lerp シームは Transform を介する
/// 原典形のため、回転列へ rot1 クォータニオンを往復させる。
fn swept_lerp_rotation(st: &mut SweptTransform, t: f32, lerp: LerpFn) {
    let mut holder = Transform {
        rotation: rot_from_quat(st.rot1),
        translation: V4::default(),
    };
    lerp(st, t, &mut holder);
    st.rot1 = quat_from_rot(holder.rotation);
}

/// VA 00977ab0: 時刻を基準時刻で下限し、補間して rot0 = rot1、
/// 重心 0 = 補間後の重心 1 とし、com0.w = 時刻、com1.w = 0 にして
/// T1 変換を確定する。基準時刻はシーム引数 (base_time)。
pub fn motion_state_rebase(
    mut time: f32,
    ms: &mut MotionState,
    base_time: impl Fn(&SweptTransform) -> f32,
    interp: InterpFn,
    lerp: LerpFn,
    calc_trans: CalcTransFn,
) {
    let st = &mut ms.swept;
    time = time.max(base_time(st));
    let t = interp(st, time);
    swept_lerp_rotation(st, t, lerp);
    st.rot0 = st.rot1;
    st.com1 = V4::interpolate4(st.com0, st.com1, t);
    st.com0 = st.com1;
    st.com0.w = time;
    st.com1.w = 0.0;
    let mut tr = ms.transform;
    calc_trans(st, &mut tr);
    ms.transform = tr;
}

/// VA 00977fc0: 変換からモーション状態を初期化する。deltaAngle を 0 に
/// し、変換を設定、回転クォータニオンを回転行列化シーム経由で rot0 /
/// rot1 へコピーし、局所重心を回転行列で回した shift を平行移動へ
/// 加えて com0 / com1 を作る (com0.w は元の基準時刻へ戻し com1.w = 0)。
pub fn motion_state_init_from_transform(
    transform: &QsTransform,
    com_local: V4,
    base_time: f32,
    quat_to_rotation: impl Fn(V4) -> Rot3,
    ms: &mut MotionState,
) {
    ms.delta_angle = V4::new(0.0, 0.0, 0.0, 0.0);
    ms.transform.rotation = rot_from_quat(transform.rotation);
    ms.transform.translation = transform.translation;
    let rotation = quat_to_rotation(transform.rotation);
    ms.swept.rot0 = quat_from_rot(rotation);
    ms.swept.rot1 = quat_from_rot(rotation);
    let r = rot_from_quat(transform.rotation);
    let shift = V4::new(
        r.col0.x * com_local.x + r.col1.x * com_local.y + r.col2.x * com_local.z,
        r.col0.y * com_local.x + r.col1.y * com_local.y + r.col2.y * com_local.z,
        r.col0.z * com_local.x + r.col1.z * com_local.y + r.col2.z * com_local.z,
        0.0,
    );
    ms.swept.com0 = V4::add4(transform.translation, shift);
    ms.swept.com1 = ms.swept.com0;
    ms.swept.com0.w = base_time;
    ms.swept.com1.w = 0.0;
}

/// VA 00978250: ステップ情報付きでスウェプト変換を次へ進める。
/// com0/rot0 を現在値で置き換え com1/rot1 へ新値を入れ、回転差の
/// 軸・角から deltaAngle を作り、com0.w = 開始時刻、com1.w = 逆Δt を
/// 書き、T1 変換を確定シームで更新する。
pub fn motion_state_step_to(
    start_time: f32,
    inv_delta_time: f32,
    pos1: V4,
    rot1: V4,
    ms: &mut MotionState,
    calc_trans: CalcTransFn,
) {
    let st = &mut ms.swept;
    st.com0 = st.com1;
    st.rot0 = st.rot1;
    st.com1 = pos1;
    st.rot1 = rot1;
    let diff = quat_normalize(quat_mul(rot1, quat_conj(st.rot0)));
    let angle = quat_angle(diff);
    let axis = if quat_has_valid_axis(diff) {
        quat_axis(diff)
    } else {
        V4::new(0.0, 0.0, 0.0, 0.0)
    };
    ms.delta_angle = axis.mul4(angle);
    ms.delta_angle.w = angle;
    st.com0.w = start_time;
    st.com1.w = inv_delta_time;
    let mut tr = ms.transform;
    calc_trans(st, &mut tr);
    ms.transform = tr;
}

/// VA 00978440: スウェプト変換の初期化。from/to 位置は同値 (w=0)、
/// from/to 回転は同値、重心は全て 0。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SweptInit {
    pub from_position: V4,
    pub to_position: V4,
    pub from_rotation: V4,
    pub to_rotation: V4,
    pub center_of_mass: V4,
}

pub fn swept_transform_init(position: V4, rotation: V4) -> SweptInit {
    let pos = V4::new(position.x, position.y, position.z, 0.0);
    SweptInit {
        from_position: pos,
        to_position: pos,
        from_rotation: rotation,
        to_rotation: rotation,
        center_of_mass: V4::new(0.0, 0.0, 0.0, 0.0),
    }
}

/// VA 009786b0: 本体の初期化。部材を VA 00978440 で初期化し、回転設定
/// シームを呼び、位置をコピーし、速度を 0、スケールを 1 にする。
#[derive(Clone, Copy, Debug, Default)]
pub struct BodyInit {
    pub swept: SweptInit,
    pub position: V4,
    pub velocity: V4,
    pub scale: f32,
}

pub fn body_init(position: V4, rotation: V4, mut set_rotation: impl FnMut(V4)) -> BodyInit {
    let swept = swept_transform_init(position, rotation);
    set_rotation(rotation);
    BodyInit {
        swept,
        position,
        velocity: V4::new(0.0, 0.0, 0.0, 0.0),
        scale: 1.0,
    }
}

/// VA 00978770: 8 フィールドのレコードを内部レコードへコピーし、
/// 登録シームを呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OctRecord {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub e: u32,
    pub f: u32,
    pub g: u32,
    pub h: u32,
}

pub fn oct_record_register(dst: &mut OctRecord, src: &OctRecord, mut register: impl FnMut(&OctRecord)) {
    *dst = *src;
    register(dst);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_copy_and_new() {
        let src = MassPropsRecord {
            first: 1.5,
            second: 2.5,
            unk08: 7,
            unk0c: 8,
            values: [3.0; 16],
        };
        let mut dst = MassPropsRecord::default();
        mass_props_record_copy(&mut dst, &src);
        assert_eq!(dst.first, 1.5);
        assert_eq!(dst.values, [3.0; 16]);
        // unk08/unk0c はコピー対象外。
        assert_eq!(dst.unk08, 0);
        let rec = mass_element_record_new();
        assert_eq!(rec.values[20], 1.0);
        assert_eq!(rec.values[25], 1.0);
        assert_eq!(rec.values[30], 1.0);
        assert_eq!(rec.values[0], 0.0);
        assert_eq!(rec.values[35], 0.0);
    }

    #[test]
    fn swept_init_values() {
        let s = swept_transform_init(
            V4::new(1.0, 2.0, 3.0, 9.0),
            V4::new(0.0, 0.0, 0.0, 1.0),
        );
        assert_eq!(s.from_position, V4::new(1.0, 2.0, 3.0, 0.0));
        assert_eq!(s.to_position, s.from_position);
        assert_eq!(s.from_rotation, V4::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(s.center_of_mass, V4::new(0.0, 0.0, 0.0, 0.0));
        let b = body_init(V4::new(5.0, 6.0, 7.0, 8.0), V4::new(0.0, 0.0, 0.0, 1.0), |_| {});
        assert_eq!(b.position, V4::new(5.0, 6.0, 7.0, 8.0));
        assert_eq!(b.velocity, V4::new(0.0, 0.0, 0.0, 0.0));
        assert_eq!(b.scale, 1.0);
    }

    #[test]
    fn step_to_delta_angle() {
        let mut ms = MotionState {
            swept: SweptTransform {
                com0: V4::new(0.0, 0.0, 0.0, 0.0),
                com1: V4::new(1.0, 0.0, 0.0, 0.0),
                rot0: V4::new(0.0, 0.0, 0.0, 1.0),
                rot1: V4::new(0.0, 0.0, 0.0, 1.0),
            },
            ..Default::default()
        };
        motion_state_step_to(
            2.0,
            60.0,
            V4::new(3.0, 0.0, 0.0, 0.0),
            V4::new(0.0, 0.0, 0.0, 1.0),
            &mut ms,
            &|_st, _t| {},
        );
        assert_eq!(ms.swept.com0, V4::new(1.0, 0.0, 0.0, 2.0));
        assert_eq!(ms.swept.com1, V4::new(3.0, 0.0, 0.0, 60.0));
        assert_eq!(ms.delta_angle, V4::new(0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn init_from_transform_shift() {
        let t = QsTransform {
            translation: V4::new(10.0, 0.0, 0.0, 0.0),
            ..Default::default()
        };
        let mut ms = MotionState::default();
        motion_state_init_from_transform(&t, V4::new(1.0, 2.0, 3.0, 0.0), 4.0, rot_from_quat, &mut ms);
        assert_eq!(ms.swept.com0, V4::new(11.0, 2.0, 3.0, 4.0));
        assert_eq!(ms.swept.com1, V4::new(11.0, 2.0, 3.0, 0.0));
        assert_eq!(ms.swept.rot0, V4::new(0.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn tracked_move_adds() {
        let mut obj = TrackedObject {
            pos: V4::new(1.0, 1.0, 1.0, 0.0),
            aabb_min: V4::new(0.0, 0.0, 0.0, 5.0),
            aabb_max: V4::new(2.0, 2.0, 2.0, 5.0),
        };
        tracked_object_move(&mut obj, V4::new(3.0, 1.0, 1.0, 0.0), |_o, d| d);
        assert_eq!(obj.pos, V4::new(3.0, 1.0, 1.0, 0.0));
        assert_eq!(obj.aabb_min, V4::new(2.0, 0.0, 0.0, 5.0));
        assert_eq!(obj.aabb_max, V4::new(4.0, 2.0, 2.0, 5.0));
    }
}
