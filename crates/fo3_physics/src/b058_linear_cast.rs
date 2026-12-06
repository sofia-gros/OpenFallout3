//! 車両の車輪向け線形キャスト衝突の下書き。
//!
//! 車輪ごとの状態（衝突形状・ファントム・変換）に対して、コマンド構築、
//! キャスト実行、AABB 更新、ファントム収集・設定、初期化、複製を行う。
//! 物理パラメータで再現する層であり、形状やファントムの実体はシーム越しに扱う。

use std::cell::RefCell;
use std::rc::Rc;

use fo3_gamebryo_core::b058_point3_interp::{new_shared_ref, SharedRef};

/// ファントムの記録。
#[derive(Debug, Default)]
pub struct Phantom {
    /// 参照カウント記録。
    pub ref_obj: SharedRef,
    /// メモリサイズとフラグ。
    pub mem_size_and_flags: u16,
    /// 重なり中コライダブルの識別子列。
    pub overlapping: Vec<u32>,
    /// 重なり除去が呼ばれた回数。
    pub remove_overlapping_calls: u32,
    /// リスナ追加先の記録。
    pub listeners_added: Vec<u32>,
    /// リスナ除去先の記録。
    pub listeners_removed: Vec<u32>,
    /// AABB 設定の記録。
    pub aabb_sets: Vec<Aabb>,
}

/// 共有ファントムを作成する。
pub fn new_phantom() -> Rc<RefCell<Phantom>> {
    Rc::new(RefCell::new(Phantom { ref_obj: new_shared_ref(1), ..Default::default() }))
}

/// AABB。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Aabb {
    /// 最小点。
    pub min: [f32; 4],
    /// 最大点。
    pub max: [f32; 4],
}

/// 車輪状態 1 件。
#[derive(Debug, Default)]
pub struct WheelState {
    /// 衝突形状（参照カウント付き識別子）。
    pub collision_shape: Option<SharedRef>,
    /// ファントム。
    pub phantom: Option<Rc<RefCell<Phantom>>>,
    /// 運動変換の平行移動。
    pub translation: [f32; 4],
    /// キャスト先。
    pub to: [f32; 4],
    /// 接触位置。
    pub contact_position: [f32; 4],
    /// 形状パラメータ位置（キャスト入力の元データ）。
    pub shape_param: u32,
    /// 位置データ。
    pub pos: [f32; 4],
    /// 生成されたカプセル形状。
    pub capsule: Option<CapsuleShape>,
}

/// 車両リスナ（シャーシのコライダブルを保持する）。
#[derive(Debug, Default)]
pub struct RejectChassisListener {
    /// シャーシのコライダブル識別子。
    pub chassis_collidable: Option<u32>,
    /// リスナ識別子。
    pub id: u32,
}

/// 線形キャスト車輪衝突の本体。
#[derive(Debug, Default)]
pub struct LinearCastWheelCollide {
    /// 車輪状態列。
    pub wheel_states: Vec<WheelState>,
    /// 車輪数。
    pub wheel_count: u32,
    /// 追加めり込み量。
    pub max_extra_penetration: f32,
    /// 固定物に対する追加めり込み量。
    pub max_extra_penetration_against_fixed: f32,
    /// シャーシ拒否リスナ。
    pub reject_listener: RejectChassisListener,
    /// 自身のメモリサイズとフラグ。
    pub mem_size_and_flags: u16,
}

/// カプセル形状。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapsuleShape {
    /// 上端中心。
    pub top: [f32; 4],
    /// 下端中心。
    pub bottom: [f32; 4],
    /// 半径。
    pub radius: f32,
    /// 予備値。
    pub extra: f32,
}

/// カプセル形状を作る: 上端は (0, 0, 高さ×0.5, 0)、下端はその符号反転。
pub fn create_capsule_shape(height: f32, radius: f32) -> CapsuleShape {
    let top = [0.0, 0.0, height * 0.5, 0.0];
    let bottom = [-top[0], -top[1], -top[2], -top[3]];
    CapsuleShape { top, bottom, radius, extra: 0.0 }
}

/// ヒット対象の記録。
#[derive(Debug, Default)]
pub struct HitTarget {
    /// 呼び出し引数の記録。
    pub calls: Vec<i32>,
}

/// ヒット対象列の全件処理: 件数があれば各対象へ引数 0 で通知シームを呼ぶ。
pub fn notify_all_hit_targets(targets: &[Option<Rc<RefCell<HitTarget>>>]) {
    for t in targets {
        if let Some(t) = t {
            t.borrow_mut().calls.push(0);
        }
    }
}

/// 車輪結果 1 件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WheelOutcome {
    /// ヒット適用済み。
    HitApplied,
    /// ヒットなし処理済み。
    NoHitApplied,
}

/// 全車輪更新: 各車輪についてキャスト問い合わせシームを行い、状態が
/// 0 でなければヒット適用、そうでなければヒットなし処理を行い、
/// 最後に車輪更新シームを呼ぶ。結果は車輪順に記録される。
pub fn update_all_wheels(
    num_wheels: usize,
    cast_query: &mut dyn FnMut(usize) -> (i32, u32),
    apply_hit: &mut dyn FnMut(usize, u32),
    no_hit: &mut dyn FnMut(usize),
    wheel_update: &mut dyn FnMut(usize),
) -> Vec<WheelOutcome> {
    let mut results = Vec::new();
    for i in 0..num_wheels {
        let (status, output) = cast_query(i);
        if status != 0 {
            apply_hit(i, output);
            results.push(WheelOutcome::HitApplied);
        } else {
            no_hit(i);
            results.push(WheelOutcome::NoHitApplied);
        }
        wheel_update(i);
    }
    results
}

/// ヒット候補 1 件。
#[derive(Debug, Clone, Copy)]
pub struct HitCandidate {
    /// 有効かどうか。
    pub valid: bool,
    /// ヒット距離。
    pub hit_distance: f32,
    /// 対象識別子。
    pub object_id: u32,
}

/// 最も近いヒットを探す: 有効な候補だけを見て、距離が厳密に小さい場合のみ
/// 更新する（同距離は先勝ち）。無ければ None。
pub fn find_nearest_hit(hits: &[HitCandidate]) -> Option<u32> {
    let mut nearest: Option<&HitCandidate> = None;
    for h in hits {
        if h.valid {
            let replace = match nearest {
                None => true,
                Some(n) => h.hit_distance < n.hit_distance,
            };
            if replace {
                nearest = Some(h);
            }
        }
    }
    nearest.map(|n| n.object_id)
}

/// 総ヒット数: 各車輪のヒット数シームを合計する。
pub fn get_total_hits(num_wheels: usize, get_num_hits: &dyn Fn(usize) -> i32) -> i32 {
    let mut total = 0i32;
    for i in 0..num_wheels {
        total += get_num_hits(i);
    }
    total
}

/// 車輪エントリ（96 バイト構造の先頭に車輪への参照を持つ形）。
#[derive(Debug, Default)]
pub struct WheelEntry {
    /// 対象車輪の記録。
    pub hit_count_calls: u32,
    /// フィールド（オフセット 0xd4）の値。
    pub field_at_d4: u32,
}

/// 車輪のヒット件数取得: 対象車輪へ通知シームを呼び、フィールド値を返す。
pub fn wheel_hit_count(entry: &mut WheelEntry, notify: &mut dyn FnMut(&mut WheelEntry)) -> u32 {
    notify(entry);
    entry.field_at_d4
}

/// 線形キャストコマンド 1 件。
#[derive(Debug, Clone, PartialEq)]
pub struct LinearCastCommand {
    /// コライダブル A の識別子。
    pub collidable_a: u32,
    /// コライダブル B の識別子。
    pub collidable_b: u32,
    /// 始点。
    pub from: [f32; 4],
    /// 終点。
    pub to: [f32; 4],
    /// 結果バッファ番号。
    pub result_buffer: usize,
    /// 結果数。
    pub result_count: i32,
    /// 結果容量。
    pub result_capacity: i32,
    /// 始点結果数。
    pub start_point_result_count: i32,
}

/// コマンド構築: 各車輪について、保存先があればコライダブルを構築シームで
/// 作り、ファントムの重なり除去を呼び、重なりごとにコマンドを 1 件ずつ
/// 追加する。ストレージ類は車輪ごとに前進する。総コマンド数を返す。
pub fn build_linear_cast_commands(
    collide: &LinearCastWheelCollide,
    has_collidable_storage: bool,
    construct: &mut dyn FnMut(usize),
) -> Vec<LinearCastCommand> {
    let mut commands = Vec::new();
    let mut buffer_index = 0usize;
    for (i, ws) in collide.wheel_states.iter().enumerate() {
        if has_collidable_storage {
            construct(i);
        }
        if let Some(p) = &ws.phantom {
            let mut p = p.borrow_mut();
            p.remove_overlapping_calls += 1;
            let overlapping = p.overlapping.clone();
            drop(p);
            for b in overlapping {
                commands.push(LinearCastCommand {
                    collidable_a: i as u32,
                    collidable_b: b,
                    from: ws.translation,
                    to: ws.to,
                    result_buffer: buffer_index,
                    result_count: 1,
                    result_capacity: 0,
                    start_point_result_count: 0,
                });
                buffer_index += 1;
            }
        }
    }
    commands
}

/// レイキャスト結果の出力。
#[derive(Debug, Default, PartialEq)]
pub struct RayCastOutput {
    /// 接触形状キー数。
    pub contact_shape_keys: u32,
    /// 接触摩擦（静止長が入る）。
    pub contact_friction: f32,
    /// オフセット 0x4c の値。
    pub value_at_4c: f32,
    /// 接触点位置。
    pub contact_position: [f32; 4],
    /// 分離法線（w 成分には静止長が入る）。
    pub separating_normal: [f32; 4],
    /// サスペンション長。
    pub suspension_length: f32,
    /// オフセット 0x50 の値。
    pub value_at_50: f32,
}

/// レイキャスト車輪衝突の無ヒット時出力: 静止長と車輪情報から出力を埋める。
pub fn ray_cast_wheel_no_hit(rest_length: f32, contact_point_velocity: [f32; 4], hard_point_ws: [f32; 4]) -> RayCastOutput {
    let neg = [-hard_point_ws[0], -hard_point_ws[1], -hard_point_ws[2], -hard_point_ws[3]];
    RayCastOutput {
        contact_shape_keys: 0,
        contact_friction: rest_length,
        value_at_4c: 0.0,
        contact_position: contact_point_velocity,
        separating_normal: [neg[0], neg[1], neg[2], rest_length],
        suspension_length: 0.0,
        value_at_50: 1.0,
    }
}

/// ホストへの一括通知: 件数が正なら、記録列（1 件 0x18 バイト）から
/// 先頭値を順に取り出して通知シームへ渡す。
pub fn notify_host_records(records: &[u32], notify: &mut dyn FnMut(u32)) {
    let count = records.len() / 6;
    for i in 0..count {
        notify(records[i * 6]);
    }
}

/// ターゲット引数の設定: 自身へ保持し、件数分だけ各エントリの対象
/// （存在するもの）のフィールドへ同じ値を書き込む。
pub fn set_target_arg(
    stored: &mut Option<u32>,
    targets: &mut [Option<&mut u32>],
    arg: u32,
) {
    *stored = Some(arg);
    for t in targets.iter_mut() {
        if let Some(field) = t {
            **field = arg;
        }
    }
}

/// 車輪結果の計算: 第 1 変換シーム→z を 0 にする→第 2 変換シーム→結果へ移す。
pub fn compute_wheel_result(
    wheel_data: [f32; 4],
    first_transform: &dyn Fn([f32; 4]) -> [f32; 4],
    second_transform: &dyn Fn([f32; 4], [f32; 4]) -> [f32; 4],
) -> [f32; 4] {
    let mut first = first_transform(wheel_data);
    first[2] = 0.0;
    second_transform(wheel_data, first)
}

/// 車輪 AABB の更新: 件数が正なら、状態番号 0 から順に設定シーム→
/// AABB 計算シーム→対象への AABB 設定記録、を件数分繰り返す。
pub fn update_wheel_aabbs(
    count: usize,
    setup: &mut dyn FnMut(usize),
    compute: &mut dyn FnMut(usize) -> Aabb,
    targets: &mut [Rc<RefCell<Phantom>>],
) {
    let mut state_index = 0usize;
    if count > 0 {
        loop {
            setup(state_index);
            let aabb = compute(state_index);
            targets[state_index].borrow_mut().aabb_sets.push(aabb);
            state_index += 1;
            if state_index >= count {
                break;
            }
        }
    }
}

