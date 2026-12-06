//! 車両インスタンスまわりの計算の下書き。
//!
//! 中核の条件・順序・代入は台帳トレース通りに実装し、エンジン本体や
//! コンポーネントへの作用は名前つきシーム（クロージャ引数）として分離する。

/// シリアル化対象。2つの12バイト塊と、参照先がある場合のみその識別子（無ければ0）を書く。
pub fn serialize_vehicle_ref(block_a: &[u8; 12], block_b: &[u8; 12], target_ref_id: Option<u32>, sink: &mut Vec<u8>, write: &mut dyn FnMut(&mut Vec<u8>, &[u8])) {
    write(sink, block_a);
    write(sink, block_b);
    let ref_id = target_ref_id.unwrap_or(0);
    write(sink, &ref_id.to_le_bytes());
}

/// 形状初期化。基底シームを呼んだ後、ワールド識別子が5でなければ
/// オフセット0x18の対象へ、オフセット0x10の引数で仮想呼出シームを行う。
pub fn init_vehicle_shape(world_id: i32, obj_arg: u32, target: u32, base: &mut dyn FnMut(), call: &mut dyn FnMut(u32, u32)) {
    base();
    if world_id != 5 { call(target, obj_arg); }
}

/// 対象へ引数をそのまま転送する。
pub fn invoke_target(arg0: i32, invoke: &mut dyn FnMut(i32)) { invoke(arg0); }

/// 駆動入力段。フィルタ済み構造のオフセット0x0dへインスタンスの0xb0バイトを写し、
/// オフセット0x9cの装置状態と共に駆動入力シームを呼び、戻りのバイトを0xb0へ写し戻す。
pub fn step_driver_input(instance: &mut [u8; 256], filtered: &mut [u8; 64], dt: f32, update: &mut dyn FnMut(f32, u32, &mut [u8; 64])) {
    filtered[0x0d] = instance[0xb0];
    let device_status = u32::from_le_bytes(instance[0x9c..0xa0].try_into().unwrap());
    update(dt, device_status, filtered);
    instance[0xb0] = filtered[0x0d];
}

/// 変速段の受け渡し構造。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Transmission { pub gear_count: i8, pub gear_capacity: i8, pub gear2: i8, pub gear3: i8, pub extra: f32 }
/// 変速情報の構築。データ塊の0x20から段数、本体の0xcc〜0xceと0xd0を読み、
/// 対象シームを呼んだ後、0xcc〜0xceと0xd0へ写し戻す。
pub fn fill_transmission(instance: &mut [u8; 256], data: &[u8; 64], t: &mut Transmission, target: &mut dyn FnMut(f32, &mut Transmission), dt: f32) {
    t.gear_count = data[0x20] as i8;
    t.gear_capacity = instance[0xcc] as i8;
    t.gear2 = instance[0xcd] as i8;
    t.gear3 = instance[0xce] as i8;
    t.extra = f32::from_le_bytes(instance[0xd0..0xd4].try_into().unwrap());
    target(dt, t);
    instance[0xcc] = t.gear_capacity as u8;
    instance[0xcd] = t.gear2 as u8;
    instance[0xce] = t.gear3 as u8;
    instance[0xd0..0xd4].copy_from_slice(&t.extra.to_le_bytes());
}

/// 2点の受け渡し。本体の2値を点構造へ入れ、対象シーム後に写し戻す。
pub fn step_with_points(point_a_in: f32, point_b_in: f32, dt: f32, target: &mut dyn FnMut(f32, &mut [f32; 2])) -> [f32; 2] {
    // トレース順: 点Bへ第2値、点Aへ第1値を入れてから呼ぶ
    let mut p = [point_a_in, point_b_in];
    target(dt, &mut p);
    [p[0], p[1]]
}

/// 空力のディスパッチ。保持する空力対象へ計算シームを委ねる。
pub fn dispatch_aerodynamics(dt: f32, output: u32, calc: &mut dyn FnMut(f32, u32)) { calc(dt, output); }

/// 保持値をそのまま返す。
pub fn stored_value(value: f32) -> f32 { value }

/// ホイール初期値の集合。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelInit {
    pub vec00: [f32; 4], pub vec10: [f32; 4], pub w_of_vec10: f32,
    pub vec50: [f32; 4], pub scalar20: f32, pub vec60: [f32; 4], pub scalar70: f32,
    pub vec80: [f32; 4], pub vec_a0: [f32; 4], pub vec90: [f32; 4],
    pub field24: i32, pub field28: i32, pub vec_b0: [f32; 4],
    pub scalars_c0_d4: [f32; 6],
}
/// ホイール初期化定数で埋める。vec90 は (1,0,0,0)、field28 は -1、
/// vec10 の w 成分は 1、その他ベクトルはゼロ（vec00／vec10／vec_b0 は定数塊シーム値）。
pub fn init_wheel(const_a: [f32; 4], const_b: [f32; 4], const_c: [f32; 4]) -> WheelInit {
    WheelInit { vec00: const_a, vec10: const_b, w_of_vec10: 1.0, vec50: [0.0; 4], scalar20: 0.0, vec60: [0.0; 4], scalar70: 0.0, vec80: [0.0; 4], vec_a0: [0.0; 4], vec90: [1.0, 0.0, 0.0, 0.0], field24: 0, field28: -1, vec_b0: const_c, scalars_c0_d4: [0.0; 6] }
}

/// 車両状態。リセットでスカラ0x08を0、活動印を1、7本のベクトルをゼロにする。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct VehicleState { pub scalar08: f32, pub active: u8, pub vectors: [[f32; 4]; 7] }
/// 車両状態をリセットする（ベクトル順は 0x30,0x10,0x20,0x40,0x50,0x60,0x70）。
pub fn reset_vehicle_state(s: &mut VehicleState) {
    s.scalar08 = 0.0; s.active = 1;
    for v in s.vectors.iter_mut() { *v = [0.0; 4]; }
}

/// リスナ通知。保持リスナへ（値、本体、引数、指し先）で通知シームを呼ぶ。
pub fn notify_listener(f: f32, a: u32, pb_value: u32, notify: &mut dyn FnMut(f32, u32, u32)) { notify(f, a, pb_value); }

/// 車輪パラメータ（車軸番号）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelParam { pub axle: usize }
/// 接触体（逆質量の w 成分）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactBody { pub inv_mass_w: f32, pub id: u32 }
/// サスペンション段の中核。全車輪を順に処理し、車輪シーム後に接触体があれば
/// 車軸ごとの最大質量体を逆質量 w の小さい方へ更新し（未設定なら無条件）、
/// 最後に車軸データ付きで力計算シームを呼ぶ。
pub fn suspension_step(wheels: &[WheelParam], contact: &[Option<ContactBody>], dt: f32, linear_velocity_len: f32, susp_force: &mut [f32], total_force: &mut [f32], max_per_axle: &mut [Option<ContactBody>; 2], per_wheel: &mut dyn FnMut(f32, usize, &mut f32), force_calc: &mut dyn FnMut(usize, &mut f32, f32, f32, usize)) {
    for i in 0..wheels.len() {
        let axle = wheels[i].axle;
        per_wheel(dt, i, &mut susp_force[i]);
        if let Some(cb) = contact[i] {
            let cur = max_per_axle[axle];
            if cur.is_none() || cb.inv_mass_w < cur.unwrap().inv_mass_w { max_per_axle[axle] = Some(cb); }
        }
        force_calc(i, &mut total_force[i], susp_force[i], linear_velocity_len, axle);
    }
}

/// 速度（長さを2つの定数で割って掛ける）。定数はシーム値として受ける。
pub fn vehicle_speed(linear_velocity: [f32; 3], divisor: f64, multiplier: f64) -> f32 {
    let len = (linear_velocity[0] as f64).hypot(linear_velocity[1] as f64).hypot(linear_velocity[2] as f64);
    ((len / divisor) * multiplier) as f32
}
/// 速度（マイル毎時）。長さを 1609.300048828125 で割り 3600 を掛ける。
pub fn vehicle_speed_mph(v: [f32; 3]) -> f32 {
    let len = (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
    len / 1609.300048828125 * 3600.0
}

/// ステップ情報のコピー。時刻刻みとその逆数を写し、対象シームを呼ぶ。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct StepInfo { pub time_step: f32, pub inverse_time_step: f32 }
/// ステップ情報を複製して後段を呼ぶ。
pub fn step_with_info(info: &StepInfo, arg: u32, next: &mut dyn FnMut(&StepInfo, u32)) {
    let local = StepInfo { time_step: info.time_step, inverse_time_step: info.inverse_time_step };
    next(&local, arg);
}

/// 行列とベクトルの積の中核。結果 = x*列0 + y*列1 + z*列2（成分シャッフルの等価計算）。
pub fn matrix_mul_vec(cols: [[f32; 4]; 3], v: [f32; 4]) -> [f32; 4] {
    let mut r = [0.0; 4];
    for i in 0..4 { r[i] = v[0]*cols[0][i] + v[1]*cols[1][i] + v[2]*cols[2][i]; }
    r
}
/// 変換段。積を計算して変換シームを呼び、続けて次の入力で第2シームを呼ぶ。
pub fn transform_step(cols: [[f32; 4]; 3], inputs: &[[f32; 4]; 3], apply_t: &mut dyn FnMut([f32; 4]), next: &mut dyn FnMut([f32; 4])) {
    let result = matrix_mul_vec(cols, inputs[2]);
    apply_t(result);
    next(inputs[1]);
}

/// 摩擦段のスキップ判定つき走査。接地体が無いか印が5なら車軸を進めて飛ばし、
/// 車輪0以外で先頭2件の接地体が同一でも飛ばす。残りは摩擦シームへ渡す。
pub fn friction_scan(wheel_count: usize, ground: &[Option<u32>], ground_flag: &[u8], apply: &mut dyn FnMut(usize, usize)) -> usize {
    let mut axle = 0usize; let mut applied = 0usize;
    for i in 0..wheel_count {
        let body = ground.get(i).copied().flatten();
        if body.is_none() || ground_flag.get(i).copied().unwrap_or(0) == 5 { axle += 1; continue; }
        if i != 0 && ground.first().copied().flatten() == ground.get(1).copied().flatten() { axle += 1; continue; }
        apply(i, axle); applied += 1; axle += 1;
    }
    applied
}

/// 容量確保の中核。容量（状態の下位30ビット）が件数未満なら倍にし、
/// 件数がそれ以上なら件数まで広げ、確保シームを呼ぶ。
pub fn ensure_capacity(capacity_state: u32, count: u32, elem_size: u32, realloc: &mut dyn FnMut(u32, u32)) -> u32 {
    let mut capacity = capacity_state & 0x3fff_ffff;
    if capacity < count {
        capacity *= 2;
        if count >= capacity { capacity = count; }
        realloc(capacity, elem_size);
    }
    capacity
}

/// 車両状態更新の中核。2つの配列の容量を順に確保し件数を写し、値を往復コピーし、
/// ブレーキ状態を出力経由で本体へ戻す。ブレーキ計算はシーム。
pub fn update_vehicle_state(second_count: u32, first_count_src: u32, brake_state_in: f32, second_data: &[u8], out_second: &mut Vec<u8>, out_first_len: &mut u32, brake_calc: &mut dyn FnMut() -> f32, realloc: &mut dyn FnMut(u32, u32)) -> f32 {
    ensure_capacity(0x8000_0000, second_count, 1, realloc);
    *out_second = second_data[..second_count as usize].to_vec();
    ensure_capacity(0x8000_0000, first_count_src, 4, realloc);
    *out_first_len = first_count_src;
    let _ = brake_state_in;
    brake_calc()
}

/// 車両インスタンスの構成要素。生成時は全て空。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct VehicleComponents {
    pub data: u32, pub driver_input: u32, pub steering: u32, pub engine: u32,
    pub transmission: u32, pub brake: u32, pub suspension: u32, pub aerodynamics: u32,
    pub wheel_collide: u32, pub tyremarks: u32, pub velocity_damper: u32, pub driver_input_status: u32,
}
/// シャーシで基底生成シームを呼び、全構成要素を空にして返す。
pub fn new_vehicle_components(chassis: u32, base: &mut dyn FnMut(u32)) -> VehicleComponents {
    base(chassis); VehicleComponents::default()
}

/// 参照の解放順序（0x1c,0x20,0x24,0x28,0x2c,0x30,0x34,0x38,0x3c,0x44,0x9c,0x40）。
pub const RELEASE_ORDER: [u32; 12] = [0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x44, 0x9c, 0x40];
/// 配列解放の共通手順。件数を0にし、最上位ビットが立っていなければ
/// （容量の下位30ビット * 要素倍率）で解放シームを呼び、データを空にし容量状態を 0x80000000 にする。
pub fn release_array(data: &mut Option<Vec<u8>>, capacity_state: &mut u32, count: &mut u32, multiplier: u32, free: &mut dyn FnMut(u32)) {
    *count = 0;
    let c = *capacity_state;
    if c & 0x8000_0000 == 0 { free((c & 0x3fff_ffff) * multiplier); }
    *data = None;
    *capacity_state = 0x8000_0000;
}

/// 操舵更新。主操舵角と車輪角列を出力へ写し、操舵計算シーム後に写し戻す。
pub fn update_steering(main_angle: &mut f32, wheel_angles: &mut [f32], elapsed: f32, calc: &mut dyn FnMut(f32, &mut f32, &mut [f32])) {
    let mut out_main = *main_angle;
    let mut out_wheels = wheel_angles.to_vec();
    calc(elapsed, &mut out_main, &mut out_wheels);
    *main_angle = out_main;
    wheel_angles.copy_from_slice(&out_wheels);
}

/// 構成要素更新の順序シーム列。検出、駆動入力、操舵、変速、段、状態更新、
/// リスナ通知、空力の順に呼び、最後に各車輪で
/// 合計トルク = ブレーキ配列 + ギア比 を車輪半径で割って線形力を出す。
pub fn update_components(dt: f32, wheel_radii: &[f32], brake_arr: &[f32], gear_ratios: &[f32], total_linear: &mut [f32], stages: &mut dyn FnMut(&str, f32)) {
    for name in ["detect", "driver_input", "steering", "transmission", "step", "state", "notify", "aero"] { stages(name, dt); }
    for w in 0..wheel_radii.len() {
        let total_torque = brake_arr[w] + gear_ratios[w];
        total_linear[w] = total_torque / wheel_radii[w];
    }
}

/// スタック確保量。車輪数 * 4 + 0x7f を 0x7f 単位で切り上げる式のマスク適用。
pub fn stack_alloc_bytes(wheel_count: u32) -> u32 { (wheel_count * 4 + 0x7f) & !0x7f }
/// 車両ステップ入口の中核。前処理シーム後、スタック頂点を
/// ((車輪数*3 << 5) + 127) & !127 だけ進め、衝突シームと実行シームを呼び、頂点を戻す。
pub fn vehicle_step_entry(wheel_count: u32, stack_top: &mut u32, pre: &mut dyn FnMut(), collide: &mut dyn FnMut(u32), run: &mut dyn FnMut(u32)) {
    pre();
    let original = *stack_top;
    *stack_top = original + (((wheel_count * 3 << 5) + 127) & !127);
    collide(original);
    run(original);
    *stack_top = original;
}

/// 車両データの複製元／複製先が持つフィールド集合（代表フィールドを順序付きで保持）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct VehicleData {
    pub mem_size_and_flags: u16, pub ref_count: i16, pub ints08_44: [i32; 16],
    pub name: String, pub wheels: Vec<i32>, pub block54: Vec<u8>, pub int9c: i32,
    pub flags_ac: u8, pub f_ac: f32, pub b_b0: u8, pub floats_b4_d0: [f32; 8], pub bytes_cc_ce: [u8; 3],
}
/// 車両データを全フィールド順に複製する。
pub fn assign_vehicle_data(dst: &mut VehicleData, src: &VehicleData) { *dst = src.clone(); }

/// 変換データの複製（各フィールドを列挙順に写す）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TransformData {
    pub unk00: [f32; 4], pub unk10: [f32; 4], pub unk20: [f32; 4],
    pub scalars24_44: [f32; 9], pub unk50: [f32; 4], pub unk60: [f32; 4], pub unk70: [f32; 4],
    pub unk80: [f32; 4], pub unk90: [f32; 4], pub unka0: [f32; 4], pub unkb0: [f32; 4],
    pub unkc0: [f32; 4], pub scalars_c4_d4: [f32; 5],
}
/// 変換データを複製して返す。
pub fn copy_transform_data(dst: &mut TransformData, src: &TransformData) { *dst = *src; }

/// 生成元から車両インスタンスを複製する中核。形状で新規生成シームを呼び、
/// データ複製シーム後に2フィールドを0にし、形状を入れ、生成シームで作った
/// 衝突代理の状態を1にし、複製シームの結果を入れ、参照列へ加算シームを行う
/// （最後の参照は元がある場合のみ）。
pub fn create_vehicle_from_source(shape: u32, flags: i32, make: &mut dyn FnMut(u32) -> u32, copy_data: &mut dyn FnMut(u32), create_agent: &mut dyn FnMut(u32, i32) -> u32, clone_field: &mut dyn FnMut() -> u32, add_refs: &mut dyn FnMut(bool)) -> (u32, u32, u32) {
    let clone = make(shape);
    copy_data(clone);
    let agent = create_agent(shape, flags);
    let cloned = clone_field();
    add_refs(true);
    (clone, agent, cloned)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn serialize_writes_ref_or_zero() {
        let mut sink=Vec::new();
        serialize_vehicle_ref(&[1;12],&[2;12],None,&mut sink,&mut |s,b| s.extend_from_slice(b));
        assert_eq!(sink.len(),28); assert_eq!(&sink[24..],[0,0,0,0]);
        let mut sink=Vec::new();
        serialize_vehicle_ref(&[1;12],&[2;12],Some(0x11223344),&mut sink,&mut |s,b| s.extend_from_slice(b));
        assert_eq!(&sink[24..],[0x44,0x33,0x22,0x11]);
    }
    #[test] fn mph_conversion() {
        // 1609.300048828125 の長さ -> 3600
        assert!((vehicle_speed_mph([1609.300048828125,0.0,0.0])-3600.0).abs()<0.01);
        assert_eq!(vehicle_speed_mph([0.0,0.0,0.0]),0.0);
    }
    #[test] fn capacity_growth() {
        let mut seen=0;
        let cap=ensure_capacity(0x8000_0003, 10, 4, &mut |c,_| seen=c);
        assert_eq!(cap,10); assert_eq!(seen,10);
        let cap2=ensure_capacity(0x8000_0016, 10, 1, &mut |_,_| seen=99);
        assert_eq!(cap2,22); assert_eq!(seen,10);
    }
    #[test] fn steering_roundtrip_and_components_torque() {
        let mut main=0.5; let mut wheels=[1.0,2.0];
        update_steering(&mut main,&mut wheels,0.1,&mut |_,m,w| { *m+=1.0; w[0]+=10.0; });
        assert_eq!(main,1.5); assert_eq!(wheels,[11.0,2.0]);
        let mut total=[0.0;2];
        update_components(0.1,&[2.0,4.0],&[10.0,20.0],&[2.0,4.0],&mut total,&mut |_,_| {});
        assert_eq!(total,[6.0,6.0]);
    }
    #[test] fn release_array_rules() {
        let mut data=Some(vec![1u8;4]); let mut cap=3u32; let mut count=5u32; let mut freed=0;
        release_array(&mut data,&mut cap,&mut count,4,&mut |s| freed=s);
        assert_eq!(freed,12); assert_eq!(count,0); assert_eq!(cap,0x8000_0000); assert!(data.is_none());
        let mut data=None; let mut cap=0x8000_0003u32; let mut count=1u32;
        release_array(&mut data,&mut cap,&mut count,4,&mut |_| freed=99);
        assert_eq!(freed,12);
    }
    #[test] fn friction_skips() {
        let ground=[Some(7),Some(7),None,Some(9)]; let flags=[0u8,0,0,5];
        let applied=friction_scan(4,&ground,&flags,&mut |_,_| {});
        assert_eq!(applied,1); // i0のみ (i1重複, i2なし, i3印5)
        assert_eq!(stack_alloc_bytes(3),(12+0x7f)&!0x7f);
    }
    #[test] fn wheel_init_defaults() {
        let w=init_wheel([9.0;4],[8.0;4],[7.0;4]);
        assert_eq!(w.vec90,[1.0,0.0,0.0,0.0]); assert_eq!(w.field28,-1); assert_eq!(w.w_of_vec10,1.0);
    }
}
