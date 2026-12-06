//! 車輪キャスト実行とファントム管理・初期化・複製の下書き。

use std::cell::RefCell;
use std::rc::Rc;

use super::b058_linear_cast::{create_capsule_shape, new_phantom, Aabb, LinearCastWheelCollide, Phantom, WheelState};
use fo3_gamebryo_core::b058_point3_interp::new_shared_ref;

/// キャスト入力一式。
#[derive(Debug, Default, PartialEq)]
pub struct CastInput {
    /// めり込み量（第 1）。
    pub pen_a: f32,
    /// めり込み量（第 2）。
    pub pen_b: f32,
    /// 終点。
    pub to: [f32; 4],
    /// 補助値 0x4c。
    pub value_4c: f32,
    /// 補助値 0x24。
    pub value_24: f32,
    /// フィルタ参照トークン。
    pub filter_token: usize,
    /// ヒット有無（キャスト後に埋まる）。
    pub hit_flag: i32,
    /// ヒットデータ。
    pub hit_data: u32,
}

/// キャスト用定数（グローバル値の受け渡し）。
#[derive(Debug, Clone, Copy)]
pub struct CastConstants {
    /// 定数 A。
    pub eps_a: f32,
    /// 定数 B。
    pub eps_b: f32,
    /// フィルタ参照トークン。
    pub filter_token: usize,
}

/// 車輪キャスト: 入力を組み立て（定数を入れた後、めり込み量で上書きする
/// 順序を含む）、形状キャストシームを実行し、ヒット有無を出力へ書く。
/// ヒット時はコンテキストシームへヒットデータを渡す。
pub fn cast_wheel(
    collide: &LinearCastWheelCollide,
    wheel_index: usize,
    constants: CastConstants,
    shape_cast: &mut dyn FnMut(&WheelState, &mut CastInput),
    context_notify: &mut dyn FnMut(u32),
) -> u8 {
    let ws = &collide.wheel_states[wheel_index];
    let mut input = CastInput {
        pen_a: constants.eps_a,
        pen_b: constants.eps_a,
        ..Default::default()
    };
    let tmp = ws.contact_position;
    input.pen_a = collide.max_extra_penetration;
    input.pen_b = collide.max_extra_penetration_against_fixed;
    input.value_4c = constants.eps_b;
    input.to = tmp;
    input.value_24 = constants.eps_b;
    input.filter_token = constants.filter_token;
    input.hit_flag = 0;
    shape_cast(ws, &mut input);
    if input.hit_flag != 0 {
        context_notify(input.hit_data);
        1
    } else {
        0
    }
}

/// ファントム収集: 各車輪のファントムを出力列へ追加する。容量が満杯なら
/// 拡張シームを呼んでから追加する。
pub fn collect_wheel_phantoms(
    collide: &LinearCastWheelCollide,
    output: &mut Vec<Rc<RefCell<Phantom>>>,
    capacity_state: &mut u32,
    grow: &mut dyn FnMut(&mut u32),
) {
    for ws in &collide.wheel_states {
        if let Some(p) = &ws.phantom {
            if output.len() as u32 == (*capacity_state & 0x3fff_ffff) {
                grow(capacity_state);
            }
            output.push(p.clone());
        }
    }
}

/// 破棄: 各車輪について形状の参照を減らし、自身とファントムの両方に
/// メモリフラグがあればリスナを外し、ファントムの参照を減らす。
pub fn destroy_linear_cast(collide: &mut LinearCastWheelCollide) {
    let listener_id = collide.reject_listener.id;
    for ws in &collide.wheel_states {
        if let Some(s) = &ws.collision_shape {
            s.borrow_mut().dec_ref();
        }
        if let Some(p) = &ws.phantom {
            let mut p = p.borrow_mut();
            if collide.mem_size_and_flags != 0 && p.mem_size_and_flags != 0 {
                p.listeners_removed.push(listener_id);
            }
            p.ref_obj.borrow_mut().dec_ref();
        }
    }
}

/// 車輪ファントムの設定: 車両の車輪数に合わせて状態列を確保し、
/// 各ファントムを割り当てて参照を増やす。
pub fn set_wheel_phantoms(
    collide: &mut LinearCastWheelCollide,
    num_wheels: usize,
    phantoms: &[Rc<RefCell<Phantom>>],
) {
    collide.wheel_states.resize_with(num_wheels, Default::default);
    for i in 0..num_wheels {
        collide.wheel_states[i].phantom = Some(phantoms[i].clone());
        phantoms[i].borrow().ref_obj.borrow_mut().inc_ref();
    }
}

/// 車輪パラメータ 1 件。
#[derive(Debug, Clone, Copy, Default)]
pub struct WheelParams {
    /// 最大摩擦（形状生成では高さ引数として渡される）。
    pub max_friction: f32,
    /// 球半径。
    pub sphere_radius: f32,
}

/// 車輪衝突の初期化: 状態列が空なら車輪数分を確保し、各車輪の形状を
/// カプセル生成で作る。リスナへシャーシを設定し、各車輪について
/// 設定シーム→AABB 計算シーム→ファントム生成（AABB と車輪数フィルタ）
/// →リスナ追加、を行う。
pub fn initialize_wheel_collisions(
    collide: &mut LinearCastWheelCollide,
    wheel_params: &[WheelParams],
    chassis_collidable: u32,
    setup: &mut dyn FnMut(usize),
    compute_aabb: &mut dyn FnMut(usize) -> Aabb,
) {
    let num_wheels = wheel_params.len();
    if collide.wheel_states.is_empty() {
        collide.wheel_states.resize_with(num_wheels, Default::default);
        for i in 0..num_wheels {
            let shape = create_capsule_shape(wheel_params[i].max_friction, wheel_params[i].sphere_radius);
            collide.wheel_states[i].collision_shape = Some(new_shared_ref(1));
            collide.wheel_states[i].capsule = Some(shape);
        }
    }
    collide.reject_listener.chassis_collidable = Some(chassis_collidable);
    let listener_id = collide.reject_listener.id;
    for i in 0..num_wheels {
        setup(i);
        let aabb = compute_aabb(i);
        let phantom = new_phantom();
        phantom.borrow_mut().aabb_sets.push(aabb);
        phantom.borrow_mut().listeners_added.push(listener_id);
        collide.wheel_states[i].phantom = Some(phantom);
    }
}

/// シャーシを差し替えた複製: 新規本体を作り、車輪状態を同数確保して、
/// 各車輪について形状を共有（参照を増やす）、新しいファントムを割り当て
/// （参照を増やす）、旧リスナを外し、新リスナへ付け替え、ループ内で
/// 新リスナへシャーシを設定する。最後に車輪数とめり込み量をコピーする。
pub fn clone_with_chassis(
    source: &LinearCastWheelCollide,
    new_chassis_collidable: u32,
    new_phantoms: &[Rc<RefCell<Phantom>>],
) -> LinearCastWheelCollide {
    let mut new = LinearCastWheelCollide::default();
    let num = source.wheel_states.len();
    new.wheel_states.resize_with(num, Default::default);
    for i in 0..num {
        if let Some(s) = &source.wheel_states[i].collision_shape {
            s.borrow_mut().inc_ref();
            new.wheel_states[i].collision_shape = Some(s.clone());
        }
        let phantom = new_phantoms[i].clone();
        phantom.borrow_mut().ref_obj.borrow_mut().inc_ref();
        {
            let mut p = phantom.borrow_mut();
            p.listeners_removed.push(source.reject_listener.id);
            p.listeners_added.push(new.reject_listener.id);
        }
        new.wheel_states[i].phantom = Some(phantom);
        new.reject_listener.chassis_collidable = Some(new_chassis_collidable);
    }
    new.wheel_count = source.wheel_count;
    new.max_extra_penetration = source.max_extra_penetration;
    new.max_extra_penetration_against_fixed = source.max_extra_penetration_against_fixed;
    new
}

