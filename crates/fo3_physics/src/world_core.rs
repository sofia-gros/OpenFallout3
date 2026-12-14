//! # ワールド意味論レイヤー
//!
//! 物理ワールドのゲーム可視な振る舞い (ワールドステップの順序、重力の適用、
//! 衝突フィルタ入力、エンティティ追加/削除の観測可能な意味論) を担う層。
//! 遅延オペレーションキュー、クリティカルオペレーションロック、リスナー
//! レジストリ、ファントム、シミュレーションアイランドの台帳を保持し、
//! バックエンド (Rapier) はこの層が実行したオペレーションを受けて
//! ソルバ内部へ反映する。ソルバ/ブロードフェーズ/ディスパッチャの内部
//! 機構そのものは現代化層としてバックエンド側に委ねる。

use glam::Vec3;
use std::collections::{HashMap, HashSet};

/// ワールド内オブジェクト (エンティティ/ファントム/アクション/拘束) の識別子。
pub type WorldObjectId = u64;

/// 遅延オペレーションの種別コード。
pub mod pending_op_type {
    /// 単体エンティティ削除
    pub const REMOVE_ENTITY: u8 = 2;
    /// エンティティ一括削除
    pub const REMOVE_ENTITIES: u8 = 7;
    /// 拘束追加
    pub const ADD_CONSTRAINT: u8 = 8;
    /// 拘束削除
    pub const REMOVE_CONSTRAINT: u8 = 9;
    /// アクション削除ディスパッチ
    pub const REMOVE_ACTION_DISPATCH: u8 = 0x0b;
    /// ファントム追加
    pub const ADD_PHANTOM: u8 = 0x0d;
    /// アクション削除 (ファントム単体削除も同じ入口を使う)
    pub const REMOVE_ACTION: u8 = 0x0e;
    /// ファントム一括追加
    pub const ADD_PHANTOMS: u8 = 0x0f;
    /// ファントム一括削除
    pub const REMOVE_PHANTOMS: u8 = 0x10;
    /// エンティティ衝突更新
    pub const REFRESH_ENTITY_COLLISION: u8 = 0x12;
    /// ファントム更新
    pub const UPDATE_PHANTOM: u8 = 0x13;
    /// シミュレーション引数設定
    pub const SET_SIMULATION_PARAMETERS: u8 = 0x16;
    /// エンティティ位置設定 (位置のみ、回転なし)
    pub const SET_ENTITY_POSITION: u8 = 0x18;
    /// ワールド全体の衝突/拘束更新
    pub const UPDATE_WORLD_COLLISION: u8 = 20;
}

/// 2つの float のうち大きい方を返す (a > b のとき a、それ以外は b)。
pub fn max_float(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

/// コンタクトリスナーの既定述語が書き込む受付フラグ。常に 1 を書く。
pub fn write_accept_flag(flag: &mut u8) {
    *flag = 1;
}

/// ワールド生成情報の既定値群 (重力、ソルバ、非活性化、アイランド設定)。
/// 値はワールド生成情報コンストラクタの既定そのもの。
#[derive(Clone, Debug)]
pub struct WorldSettings {
    /// ブロードフェーズクエリバッファサイズ
    pub broad_phase_query_size: i32,
    /// TOI イベントキューのサイズ
    pub toi_event_queue_size: i32,
    /// 最大拘束違反量
    pub maximum_constraint_violation: f32,
    /// 衝突許容誤差
    pub collision_tolerance: f32,
    /// 期待最大線速度
    pub expected_maximum_linear_velocity: f32,
    /// 期待最小ステップ時間
    pub expected_minimum_step_delta_time: f32,
    /// ソルバ tau
    pub solver_tau: f32,
    /// ソルバ damp
    pub solver_damp: f32,
    /// ソルバ反復回数
    pub solver_iterations: i32,
    /// ソルバマイクロステップ数
    pub solver_microsteps: i32,
    /// 凸エッジへのスナップ閾値 (ラジアン)
    pub snap_collision_to_convex_edge_threshold: f32,
    /// 凹エッジへのスナップ閾値 (ラジアン)
    pub snap_collision_to_concave_edge_threshold: f32,
    /// TOI 溶接棄却を有効にするか
    pub enable_toi_weld_rejection: bool,
    /// TOI 貫通閾値
    pub toi_penetration_threshold: f32,
    /// TOI 衝突応答の法線回転量
    pub toi_collision_response_rotate_normal: f32,
    /// 非活性化参照距離
    pub deactivation_reference_distance: f32,
    /// ソルバ非活性化クラス
    pub solver_deactivation_class: i32,
    /// 変換変更時にボディを活性化するか
    pub activate_on_body_transform_change: bool,
    /// ミッドフェーズタスクあたりの最大セクタ数
    pub maximum_sectors_per_midphase_task: i32,
    /// ミッドフェーズ TOI タスクあたりの最大エントリ数
    pub maximum_entries_per_midphase_toi_task: i32,
    /// ナローフェーズ TOI タスクあたりの最大エントリ数
    pub maximum_entries_per_narrowphase_toi_task: i32,
    /// TOI をマルチスレッドで処理するか (基盤設定、意味論には影響しない)
    pub process_tois_multithreaded: bool,
    /// シミュレーションアイランドを有効にするか
    pub want_simulation_islands: bool,
    /// 望ましい最小アイランドサイズ
    pub minimum_desired_island_size: i32,
    /// アクションを単一スレッドで処理するか
    pub process_actions_in_single_thread: bool,
    /// コンタクトポイント生成モード
    pub contact_point_generation: u8,
    /// フレームマーカーのステップスナップ
    pub frame_marker_step_snap: f32,
    /// ワールド境界の最小点 (生成情報の Y-up 系)
    pub world_bounds_min: [f32; 3],
    /// ワールド境界の最大点 (生成情報の Y-up 系)
    pub world_bounds_max: [f32; 3],
}

impl Default for WorldSettings {
    fn default() -> Self {
        Self {
            broad_phase_query_size: 0x400,
            toi_event_queue_size: 250,
            maximum_constraint_violation: 3.40282e38,
            collision_tolerance: 0.1,
            expected_maximum_linear_velocity: 200.0,
            expected_minimum_step_delta_time: 0.033333335,
            solver_tau: 0.6,
            solver_damp: 1.0,
            solver_iterations: 4,
            solver_microsteps: 1,
            snap_collision_to_convex_edge_threshold: 0.524,
            snap_collision_to_concave_edge_threshold: 0.698,
            enable_toi_weld_rejection: false,
            toi_penetration_threshold: 0.02,
            toi_collision_response_rotate_normal: 0.2,
            deactivation_reference_distance: 0.01,
            solver_deactivation_class: 20,
            activate_on_body_transform_change: true,
            maximum_sectors_per_midphase_task: 4,
            maximum_entries_per_midphase_toi_task: 1,
            maximum_entries_per_narrowphase_toi_task: 2,
            process_tois_multithreaded: true,
            want_simulation_islands: true,
            minimum_desired_island_size: 64,
            process_actions_in_single_thread: true,
            contact_point_generation: 2,
            frame_marker_step_snap: 0.0001,
            world_bounds_min: [-500.0, -500.0, -500.0],
            world_bounds_max: [500.0, 500.0, 500.0],
        }
    }
}

/// 衝突フィルタ。ペア単位の有効/無効だけがゲームから観測できる入力であり、
/// フィルタ内部のレイヤー照合はバックエンド側の基盤に委ねる。
#[derive(Default)]
pub struct WorldCollisionFilter {
    disabled_pairs: HashSet<(WorldObjectId, WorldObjectId)>,
}

impl WorldCollisionFilter {
    fn pair_key(a: WorldObjectId, b: WorldObjectId) -> (WorldObjectId, WorldObjectId) {
        if a <= b {
            (a, b)
        } else {
            (b, a)
        }
    }

    /// ペアの衝突が有効かどうかを返す。
    pub fn is_enabled(&self, a: WorldObjectId, b: WorldObjectId) -> bool {
        !self.disabled_pairs.contains(&Self::pair_key(a, b))
    }

    /// ペアの衝突を無効化する。
    pub fn disable_pair(&mut self, a: WorldObjectId, b: WorldObjectId) {
        self.disabled_pairs.insert(Self::pair_key(a, b));
    }

    /// ペアの衝突を再有効化する。
    pub fn enable_pair(&mut self, a: WorldObjectId, b: WorldObjectId) {
        self.disabled_pairs.remove(&Self::pair_key(a, b));
    }
}

/// コライダブル品質フラグの計算。
///
/// 2つの16ビット品質ワードについて、下位14ビットを保持し、上位2ビットへ
/// ワールド側フラグを埋め込む。第一ワードはコードと現在状態の剰余4の比較で、
/// 第二ワードは大小比較で、それぞれ条件付きでビット反転してから 14 ビット
/// 左シフトした値を合成する。
pub fn compute_collidable_quality_flags(
    current_first: u16,
    current_second: u16,
    current_state: i32,
    world_flag_a: u32,
    world_flag_b: u32,
    code: i32,
) -> (u16, u16) {
    let mut shifted_a = world_flag_a as i32;
    if (code as u32) % 4 < (current_state as u32) % 4 {
        shifted_a = !shifted_a;
    }
    let first = ((current_first & 0x3fff) as i32 | (shifted_a << 14)) as u16;

    let mut shifted_b = world_flag_b as i32;
    if code < current_state {
        shifted_b = !shifted_b;
    }
    let second = ((current_second & 0x3fff) as i32 | (shifted_b << 14)) as u16;

    (first, second)
}

/// 形状レコード。形状種別の畳み込み (unwrap) と集合収集に使う。
#[derive(Clone, Debug)]
pub struct ShapeRecord {
    /// 形状種別コード
    pub shape_type: u8,
    /// ラッパー形状の子形状
    pub child: Option<Box<ShapeRecord>>,
    /// レコードが指すワールドオブジェクト
    pub object: WorldObjectId,
}

/// 形状種別が 0x17 以上の間は子形状へ畳み込み、最終種別が 0x16 でない
/// レコードのオブジェクトを集合へ収集する (重複は入れない)。
pub fn collect_shapes_into_set(records: &[ShapeRecord], set: &mut Vec<WorldObjectId>) {
    for record in records {
        let mut shape = record;
        while shape.shape_type >= 0x17 {
            match &shape.child {
                Some(child) => shape = child,
                None => break,
            }
        }
        if shape.shape_type != 0x16 && !set.contains(&record.object) {
            set.push(record.object);
        }
    }
}

/// 物理システムのオーナー (剛体/アクションの供給元)。
#[derive(Default, Clone, Debug)]
pub struct SystemOwner {
    /// (剛体, 先頭剛体の有効フラグ) の並び
    pub rigid_bodies: Vec<(WorldObjectId, bool)>,
    /// アクションの並び
    pub actions: Vec<WorldObjectId>,
    /// 形状レコードの並び
    pub shape_records: Vec<ShapeRecord>,
}

/// システムへの剛体収集。第一オーナーは先頭剛体をその有効フラグが
/// 立っている場合だけ含め、第二オーナー群は全剛体を含む。
/// 戻り値は「第一オーナーの剛体が1つ以上ある、または第二オーナーが存在する」。
pub fn add_bodies_to_system(
    first_owner: Option<&SystemOwner>,
    other_owners: &[SystemOwner],
    sink: &mut Vec<WorldObjectId>,
) -> bool {
    let mut first_had_bodies = false;
    if let Some(owner) = first_owner {
        for (index, (body, first_body_enabled)) in owner.rigid_bodies.iter().enumerate() {
            if index != 0 || *first_body_enabled {
                sink.push(*body);
            }
        }
        first_had_bodies = !owner.rigid_bodies.is_empty();
    }
    for owner in other_owners {
        for (body, _) in &owner.rigid_bodies {
            sink.push(*body);
        }
    }
    !other_owners.is_empty() || first_had_bodies
}

/// 要素群の形状をコンテナへ収集し、要素が1つでもあったかを返す。
pub fn collect_shapes_from_elements(
    elements: &[Vec<ShapeRecord>],
    container: &mut Vec<ShapeRecord>,
) -> bool {
    for shapes in elements {
        for shape in shapes {
            container.push(shape.clone());
        }
    }
    !elements.is_empty()
}

/// システムをアクティブ化する: 剛体収集を行い、次に文脈全体 (第一
/// オーナーと第二オーナー群の全要素) へ形状収集をかけ、その結果を
/// システムのアクティブ状態へ格納して返す。
pub fn activate_physics_system(
    first_owner: Option<&SystemOwner>,
    other_owners: &[SystemOwner],
    system: &mut PhysicsSystemRecord,
) -> bool {
    add_bodies_to_system(first_owner, other_owners, &mut system.bodies);
    let mut elements: Vec<Vec<ShapeRecord>> = Vec::new();
    if let Some(owner) = first_owner {
        elements.push(owner.shape_records.clone());
    }
    for owner in other_owners {
        elements.push(owner.shape_records.clone());
    }
    let active = collect_shapes_from_elements(&elements, &mut system.shapes);
    system.active = active;
    active
}

/// 全オーナー (第一オーナー、次に第二オーナー群) を順に走査し、各オーナーの
/// 形状レコード列へ形状集合収集をかける。
pub fn invoke_on_all_owners(
    first_owner: Option<&SystemOwner>,
    other_owners: &[SystemOwner],
    system: &mut PhysicsSystemRecord,
) {
    if let Some(owner) = first_owner {
        collect_shapes_into_set(&owner.shape_records, &mut system.shape_set);
    }
    for owner in other_owners {
        collect_shapes_into_set(&owner.shape_records, &mut system.shape_set);
    }
}

/// 全オーナー (第一オーナー、次に第二オーナー群) のアクションを順に
/// システムへ収集する。
pub fn collect_actions_into_system(
    first_owner: Option<&SystemOwner>,
    other_owners: &[SystemOwner],
    system: &mut PhysicsSystemRecord,
) {
    if let Some(owner) = first_owner {
        for action in &owner.actions {
            system.actions.push(*action);
        }
    }
    for owner in other_owners {
        for action in &owner.actions {
            system.actions.push(*action);
        }
    }
}

/// 遅延オペレーション。ロック中に要求されたワールド変更はこの形で
/// キューへ積まれ、ロック解除時に順序通り実行される。
#[derive(Clone, Debug, PartialEq)]
pub enum PendingOperation {
    /// エンティティ追加 (種別コードは本単位の表には現れない)
    AddEntity {
        entity: WorldObjectId,
        activation_state: i32,
    },
    /// 単体エンティティ削除 (種別 2)
    RemoveEntity { entity: WorldObjectId },
    /// エンティティ一括削除 (種別 7)
    RemoveEntities { entities: Vec<WorldObjectId> },
    /// 拘束追加 (種別 8)
    AddConstraint { constraint: WorldObjectId },
    /// 拘束削除 (種別 9)
    RemoveConstraint { constraint: WorldObjectId },
    /// アクション削除ディスパッチ (種別 0x0b、ハンドラキュー側)
    RemoveActionDispatch { action: WorldObjectId },
    /// ファントム追加 (種別 0x0d)
    AddPhantom { phantom: WorldObjectId },
    /// アクション削除 (種別 0x0e)
    RemoveAction { action: WorldObjectId },
    /// ファントム単体削除 (種別 0x0e と同じ入口)
    RemovePhantom { phantom: WorldObjectId },
    /// ファントム一括追加 (種別 0x0f)
    AddPhantoms { phantoms: Vec<WorldObjectId> },
    /// ファントム一括削除 (種別 0x10)
    RemovePhantoms { phantoms: Vec<WorldObjectId> },
    /// エンティティ衝突更新 (種別 0x12)
    RefreshEntityCollision {
        entity: WorldObjectId,
        update_collection: bool,
        update_shape: bool,
    },
    /// ファントム更新 (種別 0x13)
    UpdatePhantom {
        phantom: WorldObjectId,
        process_contacts: bool,
    },
    /// シミュレーション引数設定 (種別 0x16)
    SetSimulationParameters {
        value: i32,
        point_a: i16,
        point_b: u8,
    },
    /// エンティティ位置設定 (種別 0x18、位置のみ)
    SetEntityPosition {
        entity: WorldObjectId,
        position: [f32; 3],
    },
    /// ワールド全体の衝突/拘束更新 (種別 20)
    UpdateWorldCollision { mode: u8, update: u8 },
    /// アクション追加 (種別コードは本単位の表には現れない)
    AddAction { action: WorldObjectId },
}

impl PendingOperation {
    /// 種別コード。追加系2種は本単位の種別表に現れないため None を返す。
    pub fn type_code(&self) -> Option<u8> {
        use pending_op_type::*;
        Some(match self {
            PendingOperation::AddEntity { .. } => return None,
            PendingOperation::AddAction { .. } => return None,
            PendingOperation::RemoveEntity { .. } => REMOVE_ENTITY,
            PendingOperation::RemoveEntities { .. } => REMOVE_ENTITIES,
            PendingOperation::AddConstraint { .. } => ADD_CONSTRAINT,
            PendingOperation::RemoveConstraint { .. } => REMOVE_CONSTRAINT,
            PendingOperation::RemoveActionDispatch { .. } => REMOVE_ACTION_DISPATCH,
            PendingOperation::AddPhantom { .. } => ADD_PHANTOM,
            PendingOperation::RemoveAction { .. } => REMOVE_ACTION,
            PendingOperation::RemovePhantom { .. } => REMOVE_ACTION,
            PendingOperation::AddPhantoms { .. } => ADD_PHANTOMS,
            PendingOperation::RemovePhantoms { .. } => REMOVE_PHANTOMS,
            PendingOperation::RefreshEntityCollision { .. } => REFRESH_ENTITY_COLLISION,
            PendingOperation::UpdatePhantom { .. } => UPDATE_PHANTOM,
            PendingOperation::SetSimulationParameters { .. } => SET_SIMULATION_PARAMETERS,
            PendingOperation::SetEntityPosition { .. } => SET_ENTITY_POSITION,
            PendingOperation::UpdateWorldCollision { .. } => UPDATE_WORLD_COLLISION,
        })
    }
}

/// ワールドに登録されたエンティティの台帳レコード。
#[derive(Clone, Debug)]
pub struct WorldEntity {
    /// オブジェクト識別子
    pub id: WorldObjectId,
    /// 追加時に採番される連番 UID (1 始まり)
    pub uid: u32,
    /// 現在位置 (位置設定はこの値だけを書き換える)
    pub position: Vec3,
    /// 形状を持つか (一括削除時のブロードフェーズハンドル収集条件)
    pub has_shape: bool,
    /// コライダブル品質ワード (第一)
    pub quality_first: u16,
    /// コライダブル品質ワード (第二)
    pub quality_second: u16,
    /// 品質計算に使う現在状態
    pub quality_state: i32,
    /// 品質種別 (品質ペア表の添字)
    pub quality_type: u32,
    /// 所属シミュレーションアイランドの添字
    pub simulation_island: usize,
    /// アイランド内ストレージ添字 (未格納は 0xffff)
    pub island_storage_index: u16,
    /// エージェントリセットで書き換わるソルバフラグワード
    pub solver_flags: u32,
    /// 現在結び付いている衝突エージェントの相手
    pub agent_partners: Vec<WorldObjectId>,
    /// 追加時に指定された活性化状態
    pub activation_state: i32,
    /// 追加経路でゼロクリアされる補助ステータス (2つの16ビット値)
    pub extra_status: [u16; 2],
    /// このエンティティに結び付いたアクション
    pub actions: Vec<WorldObjectId>,
    /// メモリサイズ兼フラグ (0 のとき削除時に内部配列の解放コールバックが走る)
    pub memory_size_and_flags: u16,
}

/// ワールドに登録されたファントムの台帳レコード。
#[derive(Clone, Debug)]
pub struct WorldPhantom {
    /// オブジェクト識別子
    pub id: WorldObjectId,
    /// 現在位置
    pub position: Vec3,
    /// コライダブル種別 (2 = ファントム所有コライダブル、重なりが鏡写しになる)
    pub collidable_kind: u8,
    /// ワールドに所属しているか
    pub in_world: bool,
    /// メモリサイズ兼フラグ (0 のとき削除時に内部配列の解放コールバックが走る)
    pub memory_size_and_flags: u16,
    /// リフレッシュが呼ばれた回数
    pub refresh_count: usize,
}

/// ワールドに登録されたアクションの台帳レコード。
#[derive(Clone, Debug)]
pub struct WorldAction {
    /// オブジェクト識別子
    pub id: WorldObjectId,
    /// 対象エンティティ
    pub entities: Vec<WorldObjectId>,
    /// 登録先アイランド (未登録は None)
    pub registered_island: Option<usize>,
    /// ワールドに所属しているか
    pub in_world: bool,
    /// メモリサイズ兼フラグ (0 のとき削除時に解放コールバックが走る)
    pub memory_size_and_flags: u16,
}

/// ヒンジ拘束のデータ。ストリーム読み書きとデバッグ文字列化の対象。
#[derive(Clone, Debug, Default)]
pub struct HingeConstraintData {
    /// ピボット (A 側)
    pub pivot_in_a: [f32; 3],
    /// ピボット (B 側)
    pub pivot_in_b: [f32; 3],
    /// 車軸 (B 側)
    pub axle_in_b: [f32; 3],
    /// 車軸直交ベクトル1 (A 側)
    pub perpendicular_to_axle_in_a1: [f32; 3],
    /// 車軸直交ベクトル2 (A 側)
    pub perpendicular_to_axle_in_a2: [f32; 3],
    /// 最小角度 (ラジアン)
    pub minimum_angle: f32,
    /// 最大角度 (ラジアン)
    pub maximum_angle: f32,
    /// 最大摩擦トルク
    pub maximum_friction_torque: f32,
    /// モーターが有効か
    pub motor_active: bool,
    /// モーター角度 (ラジアン)
    pub motor_angle: f32,
}

/// ワールドに登録された拘束の台帳レコード。
#[derive(Clone, Debug)]
pub struct WorldConstraint {
    /// オブジェクト識別子
    pub id: WorldObjectId,
    /// 拘束種別 (12 = ピボット取得対象の種別)
    pub constraint_type: u32,
    /// 所有者 (物理システム登録時の必須条件の片方)
    pub owner: Option<WorldObjectId>,
    /// 接続先 (物理システム登録時の必須条件の片方)
    pub attachment: Option<WorldObjectId>,
    /// ピボットを取得済みか
    pub pivot_fetched: bool,
    /// 取得したピボット (2成分)
    pub pivot: [f32; 2],
    /// アクション登録が必要な種別か
    pub requires_action_registration: bool,
    /// 結び付いたアクション
    pub linked_action: Option<WorldObjectId>,
    /// 拘束が有効か (全体更新の除去判定)
    pub enabled: bool,
    /// ヒンジデータ (該当する拘束だけが持つ)
    pub hinge: Option<HingeConstraintData>,
    /// 作成時に情報オブジェクトからコピーされる値
    pub copied_info_value: i32,
    /// メモリサイズ兼フラグ (作成時は 0x2c が入る)
    pub memory_size_and_flags: u16,
    /// コントローラの完了コールバックが呼ばれた回数
    pub controller_finalize_count: usize,
}

/// シミュレーションアイランドの台帳レコード。
#[derive(Clone, Debug)]
pub struct SimulationIsland {
    /// アイランド UID
    pub uid: u32,
    /// ストレージ添字 (未格納は 0xffff)
    pub storage_index: u16,
    /// ダーティリスト内の添字 (未登録は 0xffff)
    pub dirty_index: u16,
    /// 所属エンティティ
    pub entities: Vec<WorldObjectId>,
    /// 登録アクション
    pub actions: Vec<WorldObjectId>,
    /// 拘束スイープで書き換わるフラグワード
    pub solver_flags: u32,
    /// 所属拘束
    pub constraints: Vec<WorldObjectId>,
}

/// ワールドリスナー。通知は登録順に、ロック保護の下で呼ばれる。
pub trait WorldListener: Send + Sync {
    /// エンティティ追加の通知
    fn entity_added(&self, _entity: WorldObjectId) {}
    /// アクション追加の通知
    fn action_added(&self, _action: WorldObjectId) {}
    /// アクション削除の通知 (即時削除の冒頭で呼ばれる)
    fn action_removed(&self, _action: WorldObjectId) {}
    /// 整数引数3つの汎用通知
    fn notify_three(&self, _args: [i32; 3]) {}
    /// 整数引数4つの汎用通知
    fn notify_four(&self, _args: [i32; 4]) {}
    /// 整数引数5つの汎用通知
    fn notify_five(&self, _args: [i32; 5]) {}
    /// 点つきコンタクト通知 (対象2つ、付随値、点の3成分、末尾の付随値)
    fn notify_contact(
        &self,
        _first: WorldObjectId,
        _second: WorldObjectId,
        _extra: WorldObjectId,
        _point: [f32; 3],
        _trailing: WorldObjectId,
    ) {
    }
    /// 変換済みの点ペアと整数引数2つの通知
    fn notify_point_pair(&self, _first: [f32; 3], _second: [f32; 3], _x: i32, _y: i32) {}
}

/// リスナーの種別 (ワールドが保持する通知先配列の区分)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ListenerKind {
    /// アクション
    Action,
    /// エンティティ
    Entity,
    /// ファントム
    Phantom,
    /// 拘束
    Constraint,
    /// ワールド削除
    WorldDeletion,
    /// アイランド活性化
    IslandActivation,
    /// ワールドシミュレーション後
    WorldPostSimulation,
    /// ワールド積分後
    WorldPostIntegrate,
    /// ワールド衝突後
    WorldPostCollide,
    /// アイランド積分後
    IslandPostIntegrate,
    /// アイランド衝突後
    IslandPostCollide,
    /// コンタクト
    Contact,
    /// コンタクトインパルス上限超過
    ContactImpulseLimitBreached,
}

/// 衝突更新の結果集計。
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefreshOutcome {
    /// リセットされたエージェント数
    pub agents_reset: usize,
    /// 再構築されたエージェント数
    pub agents_rebuilt: usize,
}

/// 全体衝突更新の結果集計。
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldCollisionUpdateOutcome {
    /// 処理したエンティティ数
    pub entities_refreshed: usize,
    /// 解かれた拘束数
    pub constraints_solved: usize,
    /// 除去された拘束数
    pub constraints_removed: usize,
    /// 更新したファントム数
    pub phantoms_updated: usize,
}

/// 物理システムの内容物 (追加/削除の括り)。
#[derive(Default, Clone, Debug)]
pub struct PhysicsSystemContents {
    /// 剛体 (None は空きスロット)
    pub rigid_bodies: Vec<Option<WorldObjectId>>,
    /// ファントム (None は空きスロット)
    pub phantoms: Vec<Option<WorldObjectId>>,
    /// アクション (None は空きスロット)
    pub actions: Vec<Option<WorldObjectId>>,
    /// 拘束 (None は空きスロット)
    pub constraints: Vec<Option<WorldObjectId>>,
    /// システムがアクティブか (エンティティ追加時の活性化状態になる)
    pub is_active: bool,
}

/// 物理システム生成の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicsSystemActivation {
    /// 生成されたシステム記録の数
    pub systems_created: usize,
    /// 形状収集で判定されたアクティブ状態
    pub active: bool,
}

/// 物理システムの台帳レコード (生成されたシステムが保持する収集結果)。
#[derive(Default, Clone, Debug)]
pub struct PhysicsSystemRecord {
    /// 剛体収集で集まった剛体
    pub bodies: Vec<WorldObjectId>,
    /// 形状収集で集まった形状
    pub shapes: Vec<ShapeRecord>,
    /// 全オーナー走査で集まった形状集合
    pub shape_set: Vec<WorldObjectId>,
    /// コピーされたファントム
    pub phantoms: Vec<WorldObjectId>,
    /// 全オーナー走査で集まったアクション
    pub actions: Vec<WorldObjectId>,
    /// アクティブ状態
    pub active: bool,
}

/// 変換行列 (基底3本と平行移動)。点の変換に使う。
#[derive(Clone, Copy, Debug)]
pub struct WorldTransform {
    /// 基底ベクトル3本 (列)
    pub basis: [[f32; 3]; 3],
    /// 平行移動
    pub translation: [f32; 3],
}

impl WorldTransform {
    /// 点を変換する: 基底の線形結合 + 平行移動。
    pub fn transform_point(&self, point: [f32; 3]) -> [f32; 3] {
        let mut out = self.translation;
        for axis in 0..3 {
            for component in 0..3 {
                out[component] += self.basis[axis][component] * point[axis];
            }
        }
        out
    }
}

/// ストリーム読み書き対象のデータブロック。
#[derive(Clone, Debug)]
pub struct SerializedWorldDataBlock {
    /// 第一ブロック (64バイト)
    pub first_block: [u8; 0x40],
    /// 第二ブロック (64バイト)
    pub second_block: [u8; 0x40],
    /// 値1
    pub value_c4: u32,
    /// 値2
    pub value_c8: u32,
    /// 既定フロート (読み値が 0.0 のとき 100.0 になる)
    pub default_float: f32,
    /// 形状を持つか (条件付き値の書き込み条件)
    pub has_shape: bool,
    /// 条件付き値 (参照オブジェクトがある場合だけ読み、形状がある場合だけ書く)
    pub conditional_value: u16,
}

impl Default for SerializedWorldDataBlock {
    fn default() -> Self {
        Self {
            first_block: [0; 0x40],
            second_block: [0; 0x40],
            value_c4: 0,
            value_c8: 0,
            default_float: 0.0,
            has_shape: false,
            conditional_value: 0,
        }
    }
}

impl SerializedWorldDataBlock {
    fn swap_block(block: &mut [u8; 0x40]) {
        for word in block.chunks_exact_mut(4) {
            word.reverse();
        }
    }

    /// ストリームから読み取る。読んだバイト数を返す。
    ///
    /// 順序: 第一ブロック64バイト、第二ブロック64バイト、値2つ、既定フロート。
    /// エンディアンスワップでない場合は両ブロックをワード単位で入れ替える。
    /// フォーマットバージョンが 0x1d を超え、参照オブジェクトがある場合は
    /// 条件付き値を読む。既定フロートが 0.0 なら 100.0 に置き換える。
    pub fn read_from_stream(
        &mut self,
        bytes: &[u8],
        endian_swap: bool,
        format_version: u32,
        has_referenced_object: bool,
    ) -> usize {
        fn read_block(bytes: &[u8], cursor: &mut usize, block: &mut [u8; 0x40]) {
            for slot in block.iter_mut() {
                *slot = bytes.get(*cursor).copied().unwrap_or(0);
                *cursor += 1;
            }
        }
        fn read_u32(bytes: &[u8], cursor: &mut usize) -> u32 {
            let mut buf = [0u8; 4];
            for slot in buf.iter_mut() {
                *slot = bytes.get(*cursor).copied().unwrap_or(0);
                *cursor += 1;
            }
            u32::from_le_bytes(buf)
        }
        let mut cursor = 0usize;
        read_block(bytes, &mut cursor, &mut self.first_block);
        read_block(bytes, &mut cursor, &mut self.second_block);
        self.value_c4 = read_u32(bytes, &mut cursor);
        self.value_c8 = read_u32(bytes, &mut cursor);
        self.default_float = f32::from_bits(read_u32(bytes, &mut cursor));
        if !endian_swap {
            Self::swap_block(&mut self.first_block);
            Self::swap_block(&mut self.second_block);
        }
        if format_version > 0x1d && has_referenced_object {
            let mut buf = [0u8; 2];
            let end = (cursor + 2).min(bytes.len());
            if end > cursor {
                buf[..end - cursor].copy_from_slice(&bytes[cursor..end]);
            }
            cursor = end;
            self.conditional_value = u16::from_le_bytes(buf);
        }
        if self.default_float == 0.0 {
            self.default_float = 100.0;
        }
        cursor
    }

    /// ストリームへ書き出す。順序はブロック2つ、値2つ、既定フロート、
    /// 形状がある場合だけ条件付き値。
    pub fn write_to_stream(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.first_block);
        out.extend_from_slice(&self.second_block);
        out.extend_from_slice(&self.value_c4.to_le_bytes());
        out.extend_from_slice(&self.value_c8.to_le_bytes());
        out.extend_from_slice(&self.default_float.to_le_bytes());
        if self.has_shape {
            out.extend_from_slice(&self.conditional_value.to_le_bytes());
        }
        out
    }
}

/// ラジアンから度への変換定数。
pub const RADIANS_TO_DEGREES: f64 = 57.2957763671875;

/// ヒンジ拘束のデバッグ文字列 (ラベル, 値) の並びを組み立てる。
/// 角度は倍精度で度へ変換してから単精度に戻す。
pub fn hinge_constraint_debug_strings(hinge: &HingeConstraintData) -> Vec<(String, String)> {
    let point = |p: &[f32; 3]| format!("({}, {}, {})", p[0], p[1], p[2]);
    let degrees = |radians: f32| (radians as f64 * RADIANS_TO_DEGREES) as f32;
    vec![
        ("PivotInA".to_string(), point(&hinge.pivot_in_a)),
        ("PivotInB".to_string(), point(&hinge.pivot_in_b)),
        ("AxleInB".to_string(), point(&hinge.axle_in_b)),
        (
            "Perp2AxleInA1".to_string(),
            point(&hinge.perpendicular_to_axle_in_a1),
        ),
        (
            "Perp2AxleInA2".to_string(),
            point(&hinge.perpendicular_to_axle_in_a2),
        ),
        ("MinAngle".to_string(), degrees(hinge.minimum_angle).to_string()),
        ("MaxAngle".to_string(), degrees(hinge.maximum_angle).to_string()),
        (
            "MaxFrictionTrq".to_string(),
            hinge.maximum_friction_torque.to_string(),
        ),
        (
            "Motor".to_string(),
            if hinge.motor_active {
                "Active".to_string()
            } else {
                "Inactive".to_string()
            },
        ),
        ("MotorAngle".to_string(), degrees(hinge.motor_angle).to_string()),
    ]
}

/// ワールド意味論の中核。台帳、ロック、遅延キュー、リスナーを保持する。
pub struct WorldCore {
    /// ワールド設定 (生成情報の既定値)
    pub settings: WorldSettings,
    /// 重力 (生成情報の Y-up 系、メートル毎秒毎秒、4成分)
    gravity: [f32; 4],
    critical_operations_lock_count: i32,
    phantom_lock_count: i32,
    block_executing_pending_operations: bool,
    block_executing_pending_operation_queues: bool,
    pending_operations: Vec<PendingOperation>,
    queued_operations: Vec<PendingOperation>,
    pending_operation_queue_count: i32,
    last_entity_uid: u32,
    last_island_uid: u32,
    last_constraint_uid: u32,
    entities: Vec<WorldEntity>,
    entity_index: HashMap<WorldObjectId, usize>,
    phantoms: Vec<WorldPhantom>,
    phantom_index: HashMap<WorldObjectId, usize>,
    /// ファントム登録列 (追加順、重複を含む)
    phantom_entries: Vec<WorldObjectId>,
    /// 生成された物理システムの台帳
    physics_systems: Vec<PhysicsSystemRecord>,
    actions: Vec<WorldAction>,
    action_index: HashMap<WorldObjectId, usize>,
    constraints: Vec<WorldConstraint>,
    constraint_index: HashMap<WorldObjectId, usize>,
    islands: Vec<SimulationIsland>,
    dirty_islands: Vec<usize>,
    actor_entries: Vec<WorldObjectId>,
    /// ワールドモードバイト (固定アイランド振り分けの分岐条件)
    pub simulation_mode: u8,
    /// 品質フラグ計算に使うワールド側の値3つ
    pub world_quality_flag_a: u32,
    pub world_quality_flag_b: u32,
    pub world_quality_code: i32,
    /// 衝突フィルタ
    pub collision_filter: WorldCollisionFilter,
    /// 品質ペア表で無効な組み合わせ
    disabled_quality_pairs: HashSet<(u32, u32)>,
    /// 重なりペア (ファントム, 相手) と鏡写し (相手, ファントム)
    overlap_pairs: HashSet<(WorldObjectId, WorldObjectId)>,
    listeners: HashMap<ListenerKind, Vec<std::sync::Arc<dyn WorldListener>>>,
    executed_operations: Vec<PendingOperation>,
    executing_pending: bool,
    /// 固定扱いのエンティティ (固定アイランドへ入る)
    fixed_entities: HashSet<WorldObjectId>,
    /// シミュレーション時刻 (読み取り専用アクセサの対象)
    simulation_time: f32,
    /// シミュレーション引数の保持値
    simulation_parameter: f32,
    /// シミュレーション引数の累積先 (時刻フィールドへの引数加算結果)
    simulation_accumulated_parameter: f32,
    /// 削除時に解放コールバックが走った回数
    pub deallocation_callback_count: usize,
    /// ファントムのコンタクト処理が走った回数
    pub phantom_contact_processing_count: usize,
    /// 最後の一括削除で収集された形状つきハンドル数
    pub last_removed_shape_handle_count: usize,
    /// リセット対象の登録有無 (通知先オブジェクトの有無)
    reset_target_registered: bool,
    /// リセット通知が走った回数
    pub reset_notification_count: usize,
    /// ポーズ入力の保持値
    pose_input: i32,
}

/// 固定アイランドの添字。
pub const FIXED_ISLAND_INDEX: usize = 0;

impl Default for WorldCore {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldCore {
    /// 既定設定と既定重力でワールド意味論を初期化する。
    /// 重力の既定は生成情報コンストラクタの (0, -9.8, 0, 0)。
    pub fn new() -> Self {
        let fixed_island = SimulationIsland {
            uid: 0,
            storage_index: 0,
            dirty_index: 0xffff,
            entities: Vec::new(),
            actions: Vec::new(),
            solver_flags: 0,
            constraints: Vec::new(),
        };
        Self {
            settings: WorldSettings::default(),
            gravity: [0.0, -9.8, 0.0, 0.0],
            critical_operations_lock_count: 0,
            phantom_lock_count: 0,
            block_executing_pending_operations: false,
            block_executing_pending_operation_queues: false,
            pending_operations: Vec::new(),
            queued_operations: Vec::new(),
            pending_operation_queue_count: 1,
            last_entity_uid: 0,
            last_island_uid: 0,
            last_constraint_uid: 0,
            entities: Vec::new(),
            entity_index: HashMap::new(),
            phantoms: Vec::new(),
            phantom_index: HashMap::new(),
            phantom_entries: Vec::new(),
            physics_systems: Vec::new(),
            actions: Vec::new(),
            action_index: HashMap::new(),
            constraints: Vec::new(),
            constraint_index: HashMap::new(),
            islands: vec![fixed_island],
            dirty_islands: Vec::new(),
            actor_entries: Vec::new(),
            simulation_mode: 0,
            world_quality_flag_a: 0,
            world_quality_flag_b: 0,
            world_quality_code: 0,
            collision_filter: WorldCollisionFilter::default(),
            disabled_quality_pairs: HashSet::new(),
            overlap_pairs: HashSet::new(),
            listeners: HashMap::new(),
            executed_operations: Vec::new(),
            executing_pending: false,
            fixed_entities: HashSet::new(),
            simulation_time: 0.0,
            simulation_parameter: 0.0,
            simulation_accumulated_parameter: 0.0,
            deallocation_callback_count: 0,
            phantom_contact_processing_count: 0,
            last_removed_shape_handle_count: 0,
            reset_target_registered: false,
            reset_notification_count: 0,
            pose_input: 0,
        }
    }

    /// 重力 (生成情報の Y-up 系、メートル毎秒毎秒) を返す。
    pub fn gravity(&self) -> [f32; 4] {
        self.gravity
    }

    /// 重力を設定する (生成情報の Y-up 系)。
    pub fn set_gravity(&mut self, gravity: [f32; 4]) {
        self.gravity = gravity;
    }

    /// 重力をポートの Z-up ゲーム単位系へ変換する。
    ///
    /// 変換係数は原典 exe の Havok→Gamebryo ベクトル変換
    /// (FUN_00432ce0 / FUN_00434400、いずれも community match で検証済み)
    /// が使う 6.999040126800537 (Havok 単位→ゲーム単位)。
    /// 生成情報の重力 (0, -9.8, 0) は Havok 単位系の値であるため
    /// (hkpWorldCinfo コンストラクタ、f3_decomp/src/f3staging/
    /// f3blk_00900000_o2.cpp の `gravity.Set(0.0f, (-9.8f), 0.0f, 0.0f)`)、
    /// ゲーム単位では -9.8 × 6.999040126800537 = -68.5906 units/s^2 になる。
    /// 旧実装の「1ゲーム単位 = 0.014 メートルで割り -700」は exe 内に
    /// 根拠のない換算だったため、この係数へ修正した (2026-12-14 再調査)。
    pub fn gravity_in_game_units(&self) -> Vec3 {
        const HAVOK_TO_GAME_SCALE: f32 = 6.999040126800537;
        Vec3::new(
            self.gravity[0] * HAVOK_TO_GAME_SCALE,
            self.gravity[2] * HAVOK_TO_GAME_SCALE,
            self.gravity[1] * HAVOK_TO_GAME_SCALE,
        )
    }

    /// クリティカルオペレーションがロックされているか。
    pub fn are_critical_operations_locked(&self) -> bool {
        self.critical_operations_lock_count != 0
    }

    /// ワールド側ロック数。
    pub fn critical_operations_lock_count(&self) -> i32 {
        self.critical_operations_lock_count
    }

    /// ファントム側ロック数。
    pub fn phantom_lock_count(&self) -> i32 {
        self.phantom_lock_count
    }

    /// クリティカルオペレーションをロックする。
    pub fn lock_critical_operations(&mut self) {
        self.critical_operations_lock_count += 1;
    }

    /// ロックを解除し、条件が揃えば遅延オペレーションを実行する。
    pub fn unlock_critical_operations(&mut self) {
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
    }

    /// ファントム側のクリティカルオペレーションをロックする。
    pub fn lock_critical_operations_for_phantoms(&mut self) {
        self.phantom_lock_count += 1;
    }

    /// ファントム側のロックを解除する。
    pub fn unlock_critical_operations_for_phantoms(&mut self) {
        self.phantom_lock_count -= 1;
    }

    /// ハンドラキューの登録数を設定する (実行規則の分岐条件)。
    pub fn set_pending_operation_queue_count(&mut self, count: i32) {
        self.pending_operation_queue_count = count;
    }

    /// ロックされておらずブロックもされていなければ、保留オペレーションと
    /// ハンドラキューを実行する (ステップ開始時の実行点)。
    pub fn execute_pending_operations_if_unlocked(&mut self) {
        self.attempt_execute_pending_operations();
    }

    /// 保留中オペレーション数。
    pub fn pending_operation_count(&self) -> usize {
        self.pending_operations.len()
    }

    /// ハンドラキュー側の保留数。
    pub fn queued_operation_count(&self) -> usize {
        self.queued_operations.len()
    }

    /// 遅延実行のブロックフラグを設定する。
    pub fn set_block_executing_pending_operations(&mut self, blocked: bool) {
        self.block_executing_pending_operations = blocked;
    }

    /// ロック解除時の実行規則: ロック数が 0 でブロックされておらず、
    /// 保留があれば実行し、ハンドラキューが1つでそちらにも保留があれば実行する。
    fn attempt_execute_pending_operations(&mut self) {
        if self.executing_pending {
            return;
        }
        if self.critical_operations_lock_count == 0 && !self.block_executing_pending_operations {
            if !self.pending_operations.is_empty() {
                self.execute_pending_operations();
            }
            if self.pending_operation_queue_count == 1 && !self.queued_operations.is_empty() {
                self.execute_queued_operations();
            }
        }
    }

    /// 保留オペレーションを順序通り全て実行する。
    pub fn execute_pending_operations(&mut self) {
        if self.executing_pending {
            return;
        }
        self.executing_pending = true;
        self.block_executing_pending_operation_queues = true;
        let operations = std::mem::take(&mut self.pending_operations);
        for operation in operations {
            self.execute_operation(operation);
        }
        self.block_executing_pending_operation_queues = false;
        self.executing_pending = false;
    }

    /// ハンドラキュー側の保留を順序通り全て実行する。
    pub fn execute_queued_operations(&mut self) {
        if self.executing_pending {
            return;
        }
        self.executing_pending = true;
        let operations = std::mem::take(&mut self.queued_operations);
        for operation in operations {
            self.execute_operation(operation);
        }
        self.executing_pending = false;
    }

    /// 実行済みオペレーションを取り出す (バックエンド反映用)。
    pub fn take_executed_operations(&mut self) -> Vec<PendingOperation> {
        std::mem::take(&mut self.executed_operations)
    }

    fn execute_operation(&mut self, operation: PendingOperation) {
        match &operation {
            PendingOperation::AddEntity {
                entity,
                activation_state,
            } => {
                self.add_entity_direct(*entity, *activation_state);
            }
            PendingOperation::RemoveEntity { entity } => {
                self.remove_entity_direct(*entity);
            }
            PendingOperation::RemoveEntities { entities } => {
                self.remove_entities_direct(entities);
            }
            PendingOperation::AddConstraint { constraint } => {
                self.add_constraint_direct(*constraint, None);
            }
            PendingOperation::RemoveConstraint { constraint } => {
                self.remove_constraint_direct(*constraint);
            }
            PendingOperation::RemoveActionDispatch { action } => {
                self.remove_action_immediate(*action);
            }
            PendingOperation::AddPhantom { phantom } => {
                self.add_phantom_direct(*phantom);
            }
            PendingOperation::RemoveAction { action } => {
                self.remove_action_direct(*action);
            }
            PendingOperation::RemovePhantom { phantom } => {
                self.remove_phantom_direct(*phantom);
            }
            PendingOperation::AddPhantoms { phantoms } => {
                self.add_phantoms_direct(phantoms);
            }
            PendingOperation::RemovePhantoms { phantoms } => {
                self.remove_phantoms_direct(phantoms);
            }
            PendingOperation::RefreshEntityCollision {
                entity,
                update_collection,
                update_shape,
            } => {
                let partners = self
                    .entity(*entity)
                    .map(|e| e.agent_partners.clone())
                    .unwrap_or_default();
                self.refresh_entity_collision_direct(
                    *entity,
                    *update_collection,
                    *update_shape as i32,
                    &partners,
                );
            }
            PendingOperation::UpdatePhantom {
                phantom,
                process_contacts,
            } => {
                let candidates: Vec<WorldObjectId> = self
                    .overlap_pairs
                    .iter()
                    .filter(|(owner, _)| owner == phantom)
                    .map(|(_, other)| *other)
                    .collect();
                self.update_phantom_direct(*phantom, *process_contacts as i32, &candidates);
            }
            PendingOperation::SetSimulationParameters {
                value,
                point_a,
                point_b,
            } => {
                self.set_simulation_parameters_direct(*value, *point_a, *point_b);
            }
            PendingOperation::SetEntityPosition { entity, position } => {
                self.set_entity_position_direct(*entity, *position);
            }
            PendingOperation::UpdateWorldCollision { mode, update } => {
                self.update_world_collision_direct(*mode, *update);
            }
            PendingOperation::AddAction { action } => {
                self.add_action_direct(*action);
            }
        }
    }

    /// エンティティ台帳を引く。
    pub fn entity(&self, id: WorldObjectId) -> Option<&WorldEntity> {
        self.entity_index.get(&id).map(|&i| &self.entities[i])
    }

    /// エンティティ台帳を引く (可変)。
    pub fn entity_mut(&mut self, id: WorldObjectId) -> Option<&mut WorldEntity> {
        match self.entity_index.get(&id) {
            Some(&i) => Some(&mut self.entities[i]),
            None => None,
        }
    }

    /// 登録エンティティ数。
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// ファントム台帳を引く。
    pub fn phantom(&self, id: WorldObjectId) -> Option<&WorldPhantom> {
        self.phantom_index.get(&id).map(|&i| &self.phantoms[i])
    }

    /// 登録ファントム数。
    pub fn phantom_count(&self) -> usize {
        self.phantoms.len()
    }

    /// ファントム登録列の件数 (重複登録を含む)。
    pub fn phantom_entry_count(&self) -> usize {
        self.phantom_entries.len()
    }

    /// エンティティを固定扱いにする (追加時に固定アイランドへ入る)。
    pub fn mark_entity_fixed(&mut self, entity: WorldObjectId) {
        self.fixed_entities.insert(entity);
    }

    /// エンティティの形状有無を記録する。
    pub fn set_entity_has_shape(&mut self, entity: WorldObjectId, has_shape: bool) {
        if let Some(record) = self.entity_mut(entity) {
            record.has_shape = has_shape;
        }
    }

    /// エンティティを追加する。ロック中は遅延オペレーション (追加) として
    /// 積まれ、戻り値は None。実行された場合は採番された UID を返す。
    pub fn add_entity(
        &mut self,
        entity: WorldObjectId,
        activation_state: i32,
    ) -> Option<u32> {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations.push(PendingOperation::AddEntity {
                entity,
                activation_state,
            });
            return None;
        }
        self.add_entity_direct(entity, activation_state)
    }

    fn add_entity_direct(
        &mut self,
        entity: WorldObjectId,
        activation_state: i32,
    ) -> Option<u32> {
        if self.entity_index.contains_key(&entity) {
            return self.entity(entity).map(|e| e.uid);
        }
        self.block_executing_pending_operation_queues = false;
        self.last_entity_uid += 1;
        let uid = self.last_entity_uid;

        let island_index = if self.fixed_entities.contains(&entity) {
            FIXED_ISLAND_INDEX
        } else {
            self.ensure_dynamic_island()
        };

        let mut record = WorldEntity {
            id: entity,
            uid,
            position: Vec3::ZERO,
            has_shape: false,
            quality_first: 0,
            quality_second: 0,
            quality_state: 0,
            quality_type: 0,
            simulation_island: island_index,
            island_storage_index: 0xffff,
            solver_flags: 0,
            agent_partners: Vec::new(),
            activation_state,
            extra_status: [0, 0],
            actions: Vec::new(),
            memory_size_and_flags: 1,
        };
        let (first, second) = compute_collidable_quality_flags(
            record.quality_first,
            record.quality_second,
            record.quality_state,
            self.world_quality_flag_a,
            self.world_quality_flag_b,
            self.world_quality_code,
        );
        record.quality_first = first;
        record.quality_second = second;

        self.critical_operations_lock_count += 1;
        self.block_executing_pending_operation_queues = true;

        let storage_index = self.islands[island_index].entities.len() as u16;
        record.island_storage_index = storage_index;
        self.islands[island_index].entities.push(entity);
        self.entity_index.insert(entity, self.entities.len());
        self.entities.push(record);

        self.notify_entity_added(entity);

        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations.push(PendingOperation::AddEntity {
            entity,
            activation_state,
        });
        Some(uid)
    }

    fn ensure_dynamic_island(&mut self) -> usize {
        if self.islands.len() > 1 {
            return 1;
        }
        self.last_island_uid += 1;
        self.islands.push(SimulationIsland {
            uid: self.last_island_uid,
            storage_index: 0,
            dirty_index: 0xffff,
            entities: Vec::new(),
            actions: Vec::new(),
            solver_flags: 0,
            constraints: Vec::new(),
        });
        1
    }

    /// エンティティを1つ削除する。ロック中は種別 2 で積まれ false を返す。
    pub fn remove_entity(&mut self, entity: WorldObjectId) -> bool {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations.push(PendingOperation::RemoveEntity { entity });
            return false;
        }
        self.remove_entity_direct(entity)
    }

    fn remove_entity_direct(&mut self, entity: WorldObjectId) -> bool {
        self.critical_operations_lock_count += 1;
        let removed = self.remove_entity_from_registries(entity);
        // 対象への処理は無条件に行われ、結果は常に成功で書き込まれる。
        // 台帳に無い対象はメモリサイズ兼フラグが 0 として扱われ、
        // 解放コールバックの段も飛ばされない。
        let memory_size_and_flags = removed
            .as_ref()
            .map(|record| record.memory_size_and_flags)
            .unwrap_or(0);
        if memory_size_and_flags == 0 {
            self.deallocation_callback_count += 1;
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations
            .push(PendingOperation::RemoveEntity { entity });
        true
    }

    /// エンティティのメモリサイズ兼フラグを設定する。
    pub fn set_entity_memory_size_and_flags(&mut self, entity: WorldObjectId, value: u16) {
        if let Some(record) = self.entity_mut(entity) {
            record.memory_size_and_flags = value;
        }
    }

    fn remove_entity_from_registries(
        &mut self,
        entity: WorldObjectId,
    ) -> Option<WorldEntity> {
        let index = self.entity_index.remove(&entity)?;
        let record = self.entities.remove(index);
        for (offset, other) in self.entities.iter().enumerate().skip(index) {
            self.entity_index.insert(other.id, offset);
        }
        let island_index = record.simulation_island;
        if let Some(island) = self.islands.get_mut(island_index) {
            island.entities.retain(|&e| e != entity);
            Self::refresh_island_storage_indices(&mut self.entities, &mut self.entity_index, island);
        }
        self.actor_entries.retain(|&e| e != entity);
        Some(record)
    }

    fn refresh_island_storage_indices(
        entities: &mut [WorldEntity],
        index: &HashMap<WorldObjectId, usize>,
        island: &SimulationIsland,
    ) {
        for (position, entity_id) in island.entities.iter().enumerate() {
            if let Some(&entity_slot) = index.get(entity_id) {
                entities[entity_slot].island_storage_index = position as u16;
            }
        }
    }

    /// エンティティを一括削除する。要素数 1 未満では即座に戻る。
    /// ロック中は種別 7 で積まれる。
    pub fn remove_entities(&mut self, entities: &[WorldObjectId]) {
        if entities.len() < 1 {
            return;
        }
        if self.critical_operations_lock_count != 0 {
            self.pending_operations.push(PendingOperation::RemoveEntities {
                entities: entities.to_vec(),
            });
            return;
        }
        self.remove_entities_direct(entities);
    }

    fn remove_entities_direct(&mut self, entities: &[WorldObjectId]) {
        self.critical_operations_lock_count += 1;
        let mut shape_handles = 0usize;
        for entity in entities {
            if self.entity(*entity).map(|e| e.has_shape).unwrap_or(false) {
                shape_handles += 1;
            }
        }
        self.last_removed_shape_handle_count = shape_handles;
        for entity in entities {
            if let Some(record) = self.remove_entity_from_registries(*entity) {
                if record.memory_size_and_flags == 0 {
                    self.deallocation_callback_count += 1;
                }
            }
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations.push(PendingOperation::RemoveEntities {
            entities: entities.to_vec(),
        });
    }

    /// エンティティ一括追加 (物理システム登録の括り経路)。
    /// 全体を1つのロック区間として直接追加する。
    pub fn add_entities_batch(&mut self, entities: &[WorldObjectId], activation_state: i32) {
        self.critical_operations_lock_count += 1;
        for entity in entities {
            self.add_entity_direct(*entity, activation_state);
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
    }

    /// エンティティの位置だけを設定する (回転は一切触らない)。
    /// ロック中は種別 0x18 で積まれ、位置の3成分だけが運ばれる。
    pub fn set_entity_position(&mut self, entity: WorldObjectId, position: Vec3) {
        if self.are_critical_operations_locked() {
            self.pending_operations
                .push(PendingOperation::SetEntityPosition {
                    entity,
                    position: [position.x, position.y, position.z],
                });
            return;
        }
        self.set_entity_position_direct(entity, [position.x, position.y, position.z]);
    }

    fn set_entity_position_direct(&mut self, entity: WorldObjectId, position: [f32; 3]) {
        if let Some(record) = self.entity_mut(entity) {
            record.position = Vec3::from_array(position);
        }
        self.executed_operations
            .push(PendingOperation::SetEntityPosition { entity, position });
    }

    /// シミュレーション引数の設定。ロック中は種別 0x16 で積まれる
    /// (値は i32、付随値2つは short と byte に切り詰められる)。
    pub fn dispatch_simulation_parameters(&mut self, value: i32, arg1: i32, arg2: i32) {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::SetSimulationParameters {
                    value,
                    point_a: arg1 as i16,
                    point_b: arg2 as u8,
                });
            return;
        }
        self.set_simulation_parameters_direct(value, arg1 as i16, arg2 as u8);
    }

    fn set_simulation_parameters_direct(&mut self, value: i32, point_a: i16, point_b: u8) {
        self.simulation_parameter = value as f32;
        self.executed_operations
            .push(PendingOperation::SetSimulationParameters {
                value,
                point_a,
                point_b,
            });
    }

    /// シミュレーション時刻を返す。
    pub fn simulation_time(&self) -> f32 {
        self.simulation_time
    }

    /// シミュレーション引数の保持値を返す。
    pub fn simulation_parameter(&self) -> f32 {
        self.simulation_parameter
    }

    /// シミュレーション時刻を進める (ステップ側から呼ばれる)。
    pub fn advance_simulation_time(&mut self, delta: f32) {
        self.simulation_time += delta;
    }

    /// シミュレーション引数を float で設定する。保持中の時刻フィールドへ
    /// 引数を加算した結果が、別の累積先フィールドへ書き込まれる。
    pub fn set_simulation_parameter_float(&mut self, value: f32) {
        self.simulation_accumulated_parameter = self.simulation_time + value;
    }

    /// シミュレーション引数の累積先フィールドを返す。
    pub fn simulation_accumulated_parameter(&self) -> f32 {
        self.simulation_accumulated_parameter
    }

    /// リセット通知先を登録する。
    pub fn register_reset_target(&mut self) {
        self.reset_target_registered = true;
    }

    /// リセット通知。通知先が登録されている場合だけ数えられる。
    pub fn notify_simulation_reset(&mut self) {
        if self.reset_target_registered {
            self.reset_notification_count += 1;
        }
    }

    /// ポーズ入力を設定する。
    pub fn set_pose_from_input(&mut self, input: i32) {
        self.pose_input = input;
    }

    /// ポーズ入力の保持値を返す。
    pub fn pose_input(&self) -> i32 {
        self.pose_input
    }
}

impl WorldCore {
    // ---- ファントムと重なり同期 ----

    /// ファントムを追加する。ワールド側/ファントム側いずれかのロック中は
    /// 種別 0x0d で積まれ、戻り値は None。
    pub fn add_phantom(&mut self, phantom: WorldObjectId) -> Option<WorldObjectId> {
        if self.critical_operations_lock_count + self.phantom_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::AddPhantom { phantom });
            return None;
        }
        self.add_phantom_direct(phantom)
    }

    fn add_phantom_direct(&mut self, phantom: WorldObjectId) -> Option<WorldObjectId> {
        self.critical_operations_lock_count += 1;
        if !self.phantom_index.contains_key(&phantom) {
            self.phantom_index.insert(phantom, self.phantoms.len());
            self.phantoms.push(WorldPhantom {
                id: phantom,
                position: Vec3::ZERO,
                collidable_kind: 0,
                in_world: true,
                memory_size_and_flags: 1,
                refresh_count: 0,
            });
        } else if let Some(&index) = self.phantom_index.get(&phantom) {
            self.phantoms[index].in_world = true;
        }
        // 登録列への追加は無条件 (既に登録済みのファントムも重ねて入る)。
        self.phantom_entries.push(phantom);
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations
            .push(PendingOperation::AddPhantom { phantom });
        Some(phantom)
    }

    /// ファントムを一括追加する。ロック中は種別 0x0f で積まれる。
    pub fn add_phantoms(&mut self, phantoms: &[WorldObjectId]) {
        if self.critical_operations_lock_count + self.phantom_lock_count != 0 {
            self.pending_operations.push(PendingOperation::AddPhantoms {
                phantoms: phantoms.to_vec(),
            });
            return;
        }
        self.add_phantoms_direct(phantoms);
    }

    fn add_phantoms_direct(&mut self, phantoms: &[WorldObjectId]) {
        self.critical_operations_lock_count += 1;
        for phantom in phantoms {
            if !self.phantom_index.contains_key(phantom) {
                self.phantom_index.insert(*phantom, self.phantoms.len());
                self.phantoms.push(WorldPhantom {
                    id: *phantom,
                    position: Vec3::ZERO,
                    collidable_kind: 0,
                    in_world: true,
                    memory_size_and_flags: 1,
                    refresh_count: 0,
                });
            } else if let Some(&index) = self.phantom_index.get(phantom) {
                self.phantoms[index].in_world = true;
            }
            // 登録列への追加は無条件 (既に登録済みのファントムも重ねて入る)。
            self.phantom_entries.push(*phantom);
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations.push(PendingOperation::AddPhantoms {
            phantoms: phantoms.to_vec(),
        });
    }

    /// ファントムを1つ削除する (種別 0x0e の入口)。
    pub fn remove_phantom(&mut self, phantom: WorldObjectId) {
        if self.critical_operations_lock_count + self.phantom_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::RemovePhantom { phantom });
            return;
        }
        self.remove_phantom_direct(phantom);
    }

    fn remove_phantom_direct(&mut self, phantom: WorldObjectId) {
        if let Some(index) = self.phantom_index.remove(&phantom) {
            self.phantoms.remove(index);
            for (offset, other) in self.phantoms.iter().enumerate().skip(index) {
                self.phantom_index.insert(other.id, offset);
            }
        }
        self.phantom_entries.retain(|&p| p != phantom);
        self.overlap_pairs.retain(|(a, b)| *a != phantom && *b != phantom);
        self.executed_operations
            .push(PendingOperation::RemovePhantom { phantom });
    }

    /// ファントムを一括削除する。ロック中は種別 0x10 で積まれる。
    pub fn remove_phantoms(&mut self, phantoms: &[WorldObjectId]) {
        if self.critical_operations_lock_count + self.phantom_lock_count != 0 {
            self.pending_operations.push(PendingOperation::RemovePhantoms {
                phantoms: phantoms.to_vec(),
            });
            return;
        }
        self.remove_phantoms_direct(phantoms);
    }

    fn remove_phantoms_direct(&mut self, phantoms: &[WorldObjectId]) {
        self.critical_operations_lock_count += 1;
        // 第2ループ: 所属クリア、登録列からの削除、メモリサイズ兼フラグが
        // 0 の場合の解放、の順で各ファントムを処理する。台帳に無い対象も
        // 無条件に処理され、フラグは 0 として扱われる。
        for phantom in phantoms {
            if let Some(&index) = self.phantom_index.get(phantom) {
                self.phantoms[index].in_world = false;
            }
            if let Some(position) = self.phantom_entries.iter().position(|&p| p == *phantom) {
                self.phantom_entries.remove(position);
            }
            let memory_size_and_flags = self
                .phantom(*phantom)
                .map(|p| p.memory_size_and_flags)
                .unwrap_or(0);
            if let Some(index) = self.phantom_index.remove(phantom) {
                self.phantoms.remove(index);
                for (offset, other) in self.phantoms.iter().enumerate().skip(index) {
                    self.phantom_index.insert(other.id, offset);
                }
            }
            if memory_size_and_flags == 0 {
                self.deallocation_callback_count += 1;
            }
            self.overlap_pairs
                .retain(|(a, b)| *a != *phantom && *b != *phantom);
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations
            .push(PendingOperation::RemovePhantoms {
                phantoms: phantoms.to_vec(),
            });
    }

    /// ファントムの種別を設定する。
    pub fn set_phantom_collidable_kind(&mut self, phantom: WorldObjectId, kind: u8) {
        if let Some(&index) = self.phantom_index.get(&phantom) {
            self.phantoms[index].collidable_kind = kind;
        }
    }

    /// ファントムと相手の重なりを同期する。
    ///
    /// フィルタが有効なら未登録の重なりを追加し、無効なら登録済みの重なりを
    /// 外す。相手の種別が 2 の場合は相手側へも鏡写しに同期する。
    /// 戻り値は重なり状態が変化したかどうか。
    pub fn sync_phantom_overlap(
        &mut self,
        phantom: WorldObjectId,
        other: WorldObjectId,
        other_kind: u8,
    ) -> bool {
        let was_overlapping = self.overlap_pairs.contains(&(phantom, other));
        let mut changed = false;
        if self.collision_filter.is_enabled(phantom, other) {
            if !was_overlapping {
                self.overlap_pairs.insert((phantom, other));
                changed = true;
            }
            if other_kind == 2 && !self.overlap_pairs.contains(&(other, phantom)) {
                self.overlap_pairs.insert((other, phantom));
                changed = true;
            }
        } else {
            if was_overlapping {
                self.overlap_pairs.remove(&(phantom, other));
                changed = true;
            }
            if other_kind == 2 && self.overlap_pairs.contains(&(other, phantom)) {
                self.overlap_pairs.remove(&(other, phantom));
                changed = true;
            }
        }
        changed
    }

    /// 重なりが登録されているかを返す。
    pub fn phantom_overlaps(&self, phantom: WorldObjectId, other: WorldObjectId) -> bool {
        self.overlap_pairs.contains(&(phantom, other))
    }

    /// ファントムを更新する。ロック中は種別 0x13 で積まれる。
    /// 候補はブロードフェーズの AABB クエリ結果 (基盤側が供給する) で、
    /// 自分自身は除外し、各候補と重なりを同期する。コンタクト処理指定時は
    /// ファントム側のコンタクト処理が追加で走る。
    pub fn update_phantom(
        &mut self,
        phantom: WorldObjectId,
        process_contacts: bool,
        aabb_query_candidates: &[WorldObjectId],
    ) {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations.push(PendingOperation::UpdatePhantom {
                phantom,
                process_contacts,
            });
            return;
        }
        self.update_phantom_direct(phantom, process_contacts as i32, aabb_query_candidates);
    }

    fn update_phantom_direct(
        &mut self,
        phantom: WorldObjectId,
        process_contacts: i32,
        aabb_query_candidates: &[WorldObjectId],
    ) {
        self.critical_operations_lock_count = 1;
        for candidate in aabb_query_candidates {
            if *candidate != phantom {
                let kind = self
                    .phantom(*candidate)
                    .map(|p| p.collidable_kind)
                    .unwrap_or(0);
                self.sync_phantom_overlap(phantom, *candidate, kind);
            }
        }
        if process_contacts != 0 {
            self.phantom_contact_processing_count += 1;
        }
        self.critical_operations_lock_count = 0;
        self.attempt_execute_pending_operations();
        self.executed_operations.push(PendingOperation::UpdatePhantom {
            phantom,
            process_contacts: process_contacts != 0,
        });
    }

    /// ボーダーファントム (ブロードフェーズ境界の6つ) を除いた全ファントムを
    /// 供給先へ列挙する。境界が無い場合は全て列挙する。
    pub fn collect_phantoms_excluding_border(
        &self,
        border_phantoms: Option<&[WorldObjectId; 6]>,
        sink: &mut Vec<WorldObjectId>,
    ) {
        for phantom in &self.phantom_entries {
            let excluded = match border_phantoms {
                Some(border) => border.contains(phantom),
                None => false,
            };
            if !excluded {
                sink.push(*phantom);
            }
        }
    }

    // ---- 衝突更新 ----

    /// 品質ペアを無効化する (ディスパッチャの品質表)。
    pub fn disable_quality_pair(&mut self, first: u32, second: u32) {
        self.disabled_quality_pairs.insert((first, second));
    }

    fn quality_pair_enabled(&self, first: u32, second: u32) -> bool {
        !self.disabled_quality_pairs.contains(&(first, second))
    }

    /// エンティティの衝突エージェントを更新する。ロック中は種別 0x12 で積まれる。
    ///
    /// コレクション更新でない場合は、種別 2 の相手について重なり同期を行う。
    /// その後、各エージェント相手についてフィルタと品質ペアを照合し、
    /// どちらかが無効ならエージェントをリセットして対象エンティティの
    /// フラグを (flags & ~2) | 1 に書き換え、有効で形状更新指定がある場合は
    /// エージェントを再構築する。
    pub fn refresh_entity_collision(
        &mut self,
        entity: WorldObjectId,
        update_collection: bool,
        update_shape: bool,
        current_partners: &[WorldObjectId],
    ) -> RefreshOutcome {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::RefreshEntityCollision {
                    entity,
                    update_collection,
                    update_shape,
                });
            return RefreshOutcome::default();
        }
        self.refresh_entity_collision_direct(
            entity,
            update_collection,
            update_shape as i32,
            current_partners,
        )
    }

    fn refresh_entity_collision_direct(
        &mut self,
        entity: WorldObjectId,
        update_collection: bool,
        update_shape: i32,
        current_partners: &[WorldObjectId],
    ) -> RefreshOutcome {
        self.critical_operations_lock_count += 1;
        let mut outcome = RefreshOutcome::default();

        if !update_collection {
            let partners: Vec<WorldObjectId> = current_partners.to_vec();
            for partner in &partners {
                let kind = self.phantom(*partner).map(|p| p.collidable_kind).unwrap_or(0);
                if kind == 2 {
                    self.sync_phantom_overlap(*partner, entity, 0);
                    // 形状更新の指定がある場合はファントム側のリフレッシュも走る。
                    if update_shape != 0 {
                        if let Some(&index) = self.phantom_index.get(partner) {
                            self.phantoms[index].refresh_count += 1;
                        }
                    }
                }
            }
        }

        let quality = self.entity(entity).map(|e| e.quality_type).unwrap_or(0);
        let partners = if current_partners.is_empty() {
            self.entity(entity)
                .map(|e| e.agent_partners.clone())
                .unwrap_or_default()
        } else {
            current_partners.to_vec()
        };
        for partner in partners {
            let partner_quality = self.entity(partner).map(|e| e.quality_type).unwrap_or(0);
            let filter_ok = self.collision_filter.is_enabled(entity, partner);
            let quality_ok = self.quality_pair_enabled(quality, partner_quality);
            if !filter_ok || !quality_ok {
                outcome.agents_reset += 1;
                if let Some(record) = self.entity_mut(entity) {
                    record.solver_flags = (record.solver_flags & !2) | 1;
                    record.agent_partners.retain(|&p| p != partner);
                }
            } else if update_shape == 1 {
                outcome.agents_rebuilt += 1;
            }
        }

        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations
            .push(PendingOperation::RefreshEntityCollision {
                entity,
                update_collection,
                update_shape: update_shape != 0,
            });
        outcome
    }

    /// ワールド全体の衝突/拘束を更新する。ロック中は種別 20 で積まれる。
    ///
    /// モード 0: アクティブ/非アクティブ両アイランドの全エンティティへ
    /// 衝突更新 (コレクション更新なし) をかけ、最後に全ファントムを更新する。
    /// それ以外: アイランドごとに拘束を走査し、無効な拘束はアイランドの
    /// フラグを (flags & ~2) | 1 に書き換えて除去リストへ積み、更新指定が
    /// 1 の有効な拘束は解く。除去はリストを後ろから取り出して行う。
    pub fn update_world_collision(&mut self, mode: u8, update: u8) -> WorldCollisionUpdateOutcome {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::UpdateWorldCollision { mode, update });
            return WorldCollisionUpdateOutcome::default();
        }
        self.update_world_collision_direct(mode, update)
    }

    fn update_world_collision_direct(
        &mut self,
        mode: u8,
        update: u8,
    ) -> WorldCollisionUpdateOutcome {
        let mut outcome = WorldCollisionUpdateOutcome::default();
        self.block_executing_pending_operations = true;
        if mode == 0 {
            let island_entities: Vec<WorldObjectId> = self
                .islands
                .iter()
                .flat_map(|island| island.entities.iter().copied())
                .collect();
            for entity in island_entities {
                let partners = self
                    .entity(entity)
                    .map(|e| e.agent_partners.clone())
                    .unwrap_or_default();
                self.refresh_entity_collision_direct(entity, false, update as i32, &partners);
                outcome.entities_refreshed += 1;
            }
        } else {
            self.critical_operations_lock_count += 1;
            let island_count = self.islands.len();
            for island_index in 0..island_count {
                let constraint_ids: Vec<WorldObjectId> =
                    self.islands[island_index].constraints.clone();
                let mut removed: Vec<WorldObjectId> = Vec::new();
                for constraint_id in constraint_ids {
                    let enabled = self
                        .constraint_index
                        .get(&constraint_id)
                        .map(|&i| self.constraints[i].enabled)
                        .unwrap_or(false);
                    if !enabled {
                        removed.push(constraint_id);
                        let island = &mut self.islands[island_index];
                        island.solver_flags = (island.solver_flags & !2) | 1;
                    } else if update == 1 {
                        outcome.constraints_solved += 1;
                    }
                }
                while let Some(constraint_id) = removed.pop() {
                    self.islands[island_index]
                        .constraints
                        .retain(|&c| c != constraint_id);
                    self.remove_constraint_direct(constraint_id);
                    outcome.constraints_removed += 1;
                }
            }
            self.critical_operations_lock_count -= 1;
        }
        if mode == 0 {
            let phantom_ids: Vec<WorldObjectId> =
                self.phantoms.iter().map(|p| p.id).collect();
            for phantom in phantom_ids {
                let candidates: Vec<WorldObjectId> = self
                    .overlap_pairs
                    .iter()
                    .filter(|(owner, _)| *owner == phantom)
                    .map(|(_, other)| *other)
                    .collect();
                self.update_phantom_direct(phantom, update as i32, &candidates);
                outcome.phantoms_updated += 1;
            }
        }
        self.block_executing_pending_operations = false;
        self.attempt_execute_pending_operations();
        self.executed_operations
            .push(PendingOperation::UpdateWorldCollision { mode, update });
        outcome
    }

    // ---- アクション ----

    /// アクションを登録する (台帳側の事前登録)。
    pub fn register_action(&mut self, action: WorldObjectId, entities: Vec<WorldObjectId>) {
        if !self.action_index.contains_key(&action) {
            self.action_index.insert(action, self.actions.len());
            self.actions.push(WorldAction {
                id: action,
                entities,
                registered_island: None,
                in_world: false,
                memory_size_and_flags: 1,
            });
        }
    }

    /// アクションを追加する。ロック中は遅延オペレーションとして積まれ None。
    ///
    /// 直接実行時は、対象エンティティ全てへアクションを結び付け、ストレージ
    /// 添字が 0xffff でない最初の可動エンティティのアイランドへ登録する。
    /// 途中で別のアイランドのエンティティが現れた場合は、そのペア間の衝突を
    /// 再有効化する。可動エンティティが無い場合は先頭エンティティの
    /// アイランドへ登録する。最後にアクション追加を通知する。
    pub fn add_action(&mut self, action: WorldObjectId) -> Option<WorldObjectId> {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::AddAction { action });
            return None;
        }
        self.add_action_direct(action)
    }

    fn add_action_direct(&mut self, action: WorldObjectId) -> Option<WorldObjectId> {
        self.critical_operations_lock_count += 1;
        let entities = match self.action_index.get(&action) {
            Some(&i) => {
                self.actions[i].in_world = true;
                self.actions[i].entities.clone()
            }
            None => Vec::new(),
        };
        let mut first_movable: Option<(WorldObjectId, usize)> = None;
        for entity in &entities {
            if let Some(record) = self.entity_mut(*entity) {
                record.actions.push(action);
            }
            let (island_index, storage_index) = match self.entity(*entity) {
                Some(record) => (record.simulation_island, record.island_storage_index),
                None => continue,
            };
            if storage_index != 0xffff {
                match first_movable {
                    None => {
                        first_movable = Some((*entity, island_index));
                        self.islands[island_index].actions.push(action);
                        if let Some(&i) = self.action_index.get(&action) {
                            self.actions[i].registered_island = Some(island_index);
                        }
                    }
                    Some((first_entity, first_island)) => {
                        if first_island != island_index {
                            self.collision_filter.enable_pair(first_entity, *entity);
                        }
                    }
                }
            }
        }
        if first_movable.is_none() {
            if let Some(first) = entities.first() {
                if let Some(record) = self.entity(*first) {
                    let island_index = record.simulation_island;
                    self.islands[island_index].actions.push(action);
                    if let Some(&i) = self.action_index.get(&action) {
                        self.actions[i].registered_island = Some(island_index);
                    }
                }
            }
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.notify_action_added(action);
        self.executed_operations
            .push(PendingOperation::AddAction { action });
        Some(action)
    }

    /// アクションを削除する (ワールドのアクション配列からの末尾入替削除)。
    /// ロック中 (ワールド側+ファントム側) は種別 0x0e で積まれる。
    pub fn remove_action(&mut self, action: WorldObjectId) {
        if self.critical_operations_lock_count + self.phantom_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::RemoveAction { action });
            return;
        }
        self.remove_action_direct(action);
    }

    fn remove_action_direct(&mut self, action: WorldObjectId) {
        self.critical_operations_lock_count += 1;
        if let Some(index) = self.action_index.remove(&action) {
            let mut removed = self.actions.swap_remove(index);
            if let Some(survivor) = self.actions.get(index) {
                let survivor_id = survivor.id;
                self.action_index.insert(survivor_id, index);
            }
            // 末尾入替削除の後に所属ワールドをクリアする。
            removed.in_world = false;
            if removed.memory_size_and_flags == 0 {
                self.deallocation_callback_count += 1;
            }
            self.executed_operations
                .push(PendingOperation::RemoveAction { action });
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
    }

    /// アクション削除の振り分け。ロック中は種別 0x0b をハンドラキューへ積み、
    /// それ以外は即時削除 (アイランドのダーティ化つき) を行う。
    pub fn dispatch_or_queue_remove_action(&mut self, action: WorldObjectId) {
        if self.critical_operations_lock_count != 0 {
            self.queued_operations
                .push(PendingOperation::RemoveActionDispatch { action });
            return;
        }
        self.remove_action_immediate(action);
    }

    /// アクションを即時削除する。対象エンティティから結び付けを外し、
    /// アイランドから登録を外して、アイランドがダーティリストに無ければ
    /// 末尾へ積む (ダーティ添字は 0xffff が未登録)。
    pub fn remove_action_immediate(&mut self, action: WorldObjectId) {
        self.critical_operations_lock_count += 1;
        // ロック取得直後、結び付け解除に先立って削除通知が走る。
        self.notify_action_removed(action);
        let (entities, island_index) = match self.action_index.get(&action) {
            Some(&i) => (
                self.actions[i].entities.clone(),
                self.actions[i].registered_island,
            ),
            None => (Vec::new(), None),
        };
        for entity in &entities {
            if let Some(record) = self.entity_mut(*entity) {
                record.actions.retain(|&a| a != action);
            }
        }
        if let Some(island_index) = island_index {
            self.islands[island_index].actions.retain(|&a| a != action);
        }
        // 所属ワールドのクリアはダーティ登録より前に行われる。
        if let Some(&i) = self.action_index.get(&action) {
            self.actions[i].in_world = false;
            self.actions[i].registered_island = None;
        }
        if let Some(island_index) = island_index {
            if self.islands[island_index].dirty_index == 0xffff {
                self.islands[island_index].dirty_index = self.dirty_islands.len() as u16;
                self.dirty_islands.push(island_index);
            }
        }
        self.critical_operations_lock_count -= 1;
        self.attempt_execute_pending_operations();
        self.executed_operations
            .push(PendingOperation::RemoveActionDispatch { action });
    }

    /// ダーティアイランドの添字一覧。
    pub fn dirty_islands(&self) -> &[usize] {
        &self.dirty_islands
    }

    // ---- 拘束 ----

    /// 拘束を登録する (台帳側の事前登録)。UID を採番して返す。
    pub fn register_constraint(&mut self, constraint: WorldConstraint) -> u32 {
        self.last_constraint_uid += 1;
        if !self.constraint_index.contains_key(&constraint.id) {
            self.constraint_index
                .insert(constraint.id, self.constraints.len());
            self.constraints.push(constraint);
        }
        self.last_constraint_uid
    }

    /// 拘束を追加する。ロック中は種別 8 で積まれ None。
    ///
    /// 直接実行時は、種別 12 でピボット未取得なら供給元からピボットを取得し、
    /// ワールドの拘束台帳へ入れる。アクション登録が必要な種別で、結び付いた
    /// アクションの対象エンティティが空なら、そのアクションを追加する。
    pub fn add_constraint(
        &mut self,
        constraint: WorldObjectId,
        pivot_source: Option<[f32; 2]>,
    ) -> Option<WorldObjectId> {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::AddConstraint { constraint });
            return None;
        }
        self.add_constraint_direct(constraint, pivot_source)
    }

    fn add_constraint_direct(
        &mut self,
        constraint: WorldObjectId,
        pivot_source: Option<[f32; 2]>,
    ) -> Option<WorldObjectId> {
        let mut linked_action_to_add = None;
        let mut finalize_controller = false;
        if let Some(&i) = self.constraint_index.get(&constraint) {
            let record = &mut self.constraints[i];
            // ピボットの再取得判定は、取得済みフラグではなく保持中の
            // ピボット第1成分が 0 かどうかで行われる。
            if record.constraint_type == 12 && record.pivot[0] == 0.0 {
                if let Some(pivot) = pivot_source {
                    record.pivot = pivot;
                    record.pivot_fetched = true;
                }
            }
            if record.requires_action_registration {
                if let Some(action) = record.linked_action {
                    let action_empty = self
                        .action_index
                        .get(&action)
                        .map(|&ai| self.actions[ai].entities.is_empty())
                        .unwrap_or(false);
                    if action_empty {
                        linked_action_to_add = Some(action);
                    }
                }
                finalize_controller = true;
            }
        }
        // 追加処理の間は遅延実行がブロックされる (入れ子の追加が途中で
        // 保留オペレーションを実行しない)。
        self.block_executing_pending_operations = true;
        if let Some(action) = linked_action_to_add {
            self.add_action_direct(action);
        }
        if finalize_controller {
            if let Some(&i) = self.constraint_index.get(&constraint) {
                self.constraints[i].controller_finalize_count += 1;
            }
        }
        self.block_executing_pending_operations = false;
        self.attempt_execute_pending_operations();
        self.executed_operations
            .push(PendingOperation::AddConstraint { constraint });
        Some(constraint)
    }

    /// 拘束を作成して即座に追加する。作成時にメモリサイズ兼フラグへ
    /// 0x2c が入り、情報オブジェクトの値が拘束側のフィールドへコピーされる。
    pub fn create_constraint(
        &mut self,
        mut constraint: WorldConstraint,
        pivot_source: Option<[f32; 2]>,
        info_value: i32,
    ) -> Option<WorldObjectId> {
        let id = constraint.id;
        constraint.memory_size_and_flags = 0x2c;
        constraint.copied_info_value = info_value;
        self.register_constraint(constraint);
        self.add_constraint(id, pivot_source)
    }

    /// 拘束を削除する。
    pub fn remove_constraint(&mut self, constraint: WorldObjectId) {
        if self.critical_operations_lock_count != 0 {
            self.pending_operations
                .push(PendingOperation::RemoveConstraint { constraint });
            return;
        }
        self.remove_constraint_direct(constraint);
    }

    fn remove_constraint_direct(&mut self, constraint: WorldObjectId) {
        let was_present = self.constraint_index.contains_key(&constraint);
        if let Some(index) = self.constraint_index.remove(&constraint) {
            self.constraints.remove(index);
            for (offset, other) in self.constraints.iter().enumerate().skip(index) {
                self.constraint_index.insert(other.id, offset);
            }
        }
        for island in &mut self.islands {
            island.constraints.retain(|&c| c != constraint);
        }
        if was_present {
            self.executed_operations
                .push(PendingOperation::RemoveConstraint { constraint });
        }
    }

    /// 拘束をアイランドへ結び付ける。
    pub fn attach_constraint_to_island(&mut self, constraint: WorldObjectId, island: usize) {
        if island < self.islands.len() && !self.islands[island].constraints.contains(&constraint) {
            self.islands[island].constraints.push(constraint);
        }
    }

    // ---- 物理システム ----

    /// 物理システムを生成する。まず1つ目のシステムへ剛体収集を行い、
    /// 剛体があった場合はそのシステムのアクティブ状態を 0 にして台帳へ
    /// 積み、2つ目のシステムを用意する (無かった場合は1つ目がそのまま
    /// 使われる)。次にそのシステムへ文脈全体の形状収集、ファントムの
    /// コピー、全オーナー走査、アクション収集の順で内容を集める。
    pub fn add_physics_system(
        &mut self,
        first_owner: Option<&SystemOwner>,
        other_owners: &[SystemOwner],
        border_phantoms: Option<&[WorldObjectId; 6]>,
    ) -> PhysicsSystemActivation {
        let systems_before = self.physics_systems.len();
        let mut first = PhysicsSystemRecord::default();
        let had_bodies = add_bodies_to_system(first_owner, other_owners, &mut first.bodies);
        let mut system;
        if had_bodies {
            first.active = false;
            self.physics_systems.push(first);
            system = PhysicsSystemRecord::default();
        } else {
            system = first;
        }
        let mut elements: Vec<Vec<ShapeRecord>> = Vec::new();
        if let Some(owner) = first_owner {
            elements.push(owner.shape_records.clone());
        }
        for owner in other_owners {
            elements.push(owner.shape_records.clone());
        }
        let active = collect_shapes_from_elements(&elements, &mut system.shapes);
        system.active = active;
        self.collect_phantoms_excluding_border(border_phantoms, &mut system.phantoms);
        invoke_on_all_owners(first_owner, other_owners, &mut system);
        collect_actions_into_system(first_owner, other_owners, &mut system);
        self.physics_systems.push(system);
        PhysicsSystemActivation {
            systems_created: self.physics_systems.len() - systems_before,
            active,
        }
    }

    /// 生成された物理システムの台帳。
    pub fn physics_systems(&self) -> &[PhysicsSystemRecord] {
        &self.physics_systems
    }

    /// 物理システムの内容物をワールドへ登録する。
    ///
    /// 剛体とファントムは、空きスロットが無ければ一括経路、あれば個別経路。
    /// アクションは常に個別。拘束は所有者か接続先があるものだけ追加する。
    /// 活性化状態はエンティティ追加時の活性化状態 (アクティブなら 1) になる。
    pub fn add_physics_system_contents(&mut self, contents: &PhysicsSystemContents) {
        let activation_state = if contents.is_active { 1 } else { 0 };
        if !contents.rigid_bodies.is_empty() {
            if !contents.rigid_bodies.iter().any(|b| b.is_none()) {
                let bodies: Vec<WorldObjectId> =
                    contents.rigid_bodies.iter().map(|b| b.unwrap()).collect();
                self.add_entities_batch(&bodies, activation_state);
            } else {
                for body in contents.rigid_bodies.iter().flatten() {
                    self.add_entity(*body, activation_state);
                }
            }
        }
        if !contents.phantoms.is_empty() {
            if !contents.phantoms.iter().any(|p| p.is_none()) {
                let phantoms: Vec<WorldObjectId> =
                    contents.phantoms.iter().map(|p| p.unwrap()).collect();
                self.add_phantoms(&phantoms);
            } else {
                for phantom in contents.phantoms.iter().flatten() {
                    self.add_phantom(*phantom);
                }
            }
        }
        for action in contents.actions.iter().flatten() {
            self.add_action(*action);
        }
        for constraint in contents.constraints.iter().flatten() {
            let should_add = self
                .constraint_index
                .get(constraint)
                .map(|&i| {
                    self.constraints[i].owner.is_some()
                        || self.constraints[i].attachment.is_some()
                })
                .unwrap_or(false);
            if should_add {
                self.add_constraint(*constraint, None);
            }
        }
    }

    /// 物理システムの内容物をワールドから外す (追加の鏡像)。
    ///
    /// 拘束、アクション (振り分け経由)、剛体、ファントムの順。
    /// 剛体とファントムは空きスロットが無ければ一括経路、あれば個別経路で、
    /// ファントムの個別経路はアクション削除と同じ入口を使う。
    pub fn remove_physics_system_contents(&mut self, contents: &PhysicsSystemContents) {
        for constraint in contents.constraints.iter().flatten() {
            self.remove_constraint(*constraint);
        }
        for action in contents.actions.iter().flatten() {
            self.dispatch_or_queue_remove_action(*action);
        }
        if !contents.rigid_bodies.iter().any(|b| b.is_none()) {
            let bodies: Vec<WorldObjectId> =
                contents.rigid_bodies.iter().map(|b| b.unwrap()).collect();
            self.remove_entities(&bodies);
        } else {
            for body in contents.rigid_bodies.iter().flatten() {
                self.remove_entity(*body);
            }
        }
        if !contents.phantoms.iter().any(|p| p.is_none()) {
            let phantoms: Vec<WorldObjectId> =
                contents.phantoms.iter().map(|p| p.unwrap()).collect();
            self.remove_phantoms(&phantoms);
        } else {
            for phantom in contents.phantoms.iter().flatten() {
                self.remove_phantom(*phantom);
            }
        }
    }

    // ---- 固定アイランドへの追加 ----

    /// エンティティをアクターエントリへ追加し、固定アイランドへ振り分ける。
    ///
    /// まずアクターエントリ配列へ末尾追加する。所属アイランドのストレージ
    /// 添字が 0xffff の場合、ワールドモードが 7 でなければ元のアイランドから
    /// 外して固定アイランドへ移す。既に固定アイランド所属なら何もしない。
    /// モードが 7 の場合も何もしない。それ以外の場合は所属アイランドの
    /// 先頭エンティティを対象に振り分け処理が走る (対象を記録する)。
    pub fn append_entity_to_actor_entries(&mut self, entity: WorldObjectId) -> Option<WorldObjectId> {
        self.actor_entries.push(entity);
        let (island_index, storage_index) = match self.entity(entity) {
            Some(record) => (record.simulation_island, record.island_storage_index),
            None => return None,
        };
        if storage_index == 0xffff {
            if self.simulation_mode != 7 {
                self.move_entity_to_island(entity, FIXED_ISLAND_INDEX);
                return None;
            }
        }
        if island_index == FIXED_ISLAND_INDEX {
            return None;
        }
        if self.simulation_mode == 7 {
            return None;
        }
        self.islands[island_index].entities.first().copied()
    }

    fn move_entity_to_island(&mut self, entity: WorldObjectId, target: usize) {
        let source = match self.entity(entity) {
            Some(record) => record.simulation_island,
            None => return,
        };
        if source == target {
            return;
        }
        self.islands[source].entities.retain(|&e| e != entity);
        let storage_index = self.islands[target].entities.len() as u16;
        self.islands[target].entities.push(entity);
        if let Some(record) = self.entity_mut(entity) {
            record.simulation_island = target;
            record.island_storage_index = storage_index;
        }
    }

    /// アクターエントリの並び。
    pub fn actor_entries(&self) -> &[WorldObjectId] {
        &self.actor_entries
    }

    // ---- インデックス付き値のクリア ----

    /// インデックス付き値 (ファントム) の並びをクリアする。
    ///
    /// 件数が 200 以上なら 200 に切り詰める。全件をファントム一括追加し、
    /// 各要素について、サブオブジェクトを持つ場合はそのフラグに 0xef を
    /// AND し、持たない場合は削除入口 (種別 0x0e と同じ入口) へ回す。
    /// 最後に並びを空にする。
    pub fn clear_indexed_values(&mut self, values: &mut Vec<IndexedValue>) {
        if values.is_empty() {
            return;
        }
        if values.len() >= 200 {
            values.truncate(200);
        }
        let phantoms: Vec<WorldObjectId> = values.iter().map(|v| v.phantom).collect();
        self.add_phantoms(&phantoms);
        for value in values.iter_mut() {
            match &mut value.sub_flags {
                Some(flags) => {
                    *flags &= 0xef;
                }
                None => {
                    self.remove_phantom(value.phantom);
                }
            }
        }
        values.clear();
    }

    // ---- リスナー ----

    /// リスナーを登録する。
    pub fn add_listener(
        &mut self,
        kind: ListenerKind,
        listener: std::sync::Arc<dyn WorldListener>,
    ) {
        self.listeners.entry(kind).or_default().push(listener);
    }

    /// リスナーを削除する。ロック保護の下で、末尾の要素と入れ替える
    /// 末尾入替削除を行う。削除できたら true。
    pub fn remove_listener(
        &mut self,
        kind: ListenerKind,
        listener: &std::sync::Arc<dyn WorldListener>,
    ) -> bool {
        if let Some(list) = self.listeners.get_mut(&kind) {
            if let Some(index) = list.iter().position(|l| std::sync::Arc::ptr_eq(l, listener)) {
                list.swap_remove(index);
                return true;
            }
        }
        false
    }

    /// 登録リスナー数。
    pub fn listener_count(&self, kind: ListenerKind) -> usize {
        self.listeners.get(&kind).map(|l| l.len()).unwrap_or(0)
    }

    fn notify_entity_added(&mut self, entity: WorldObjectId) {
        if let Some(list) = self.listeners.get(&ListenerKind::Entity) {
            let snapshot: Vec<_> = list.clone();
            for listener in snapshot {
                listener.entity_added(entity);
            }
        }
    }

    /// アクションリスナーへ削除を通知する (登録の逆順)。
    fn notify_action_removed(&mut self, action: WorldObjectId) {
        if let Some(list) = self.listeners.get(&ListenerKind::Action) {
            let snapshot: Vec<_> = list.clone();
            for listener in snapshot.iter().rev() {
                listener.action_removed(action);
            }
        }
    }

    fn notify_action_added(&mut self, action: WorldObjectId) {
        if let Some(list) = self.listeners.get(&ListenerKind::Action) {
            let snapshot: Vec<_> = list.clone();
            for listener in snapshot {
                listener.action_added(action);
            }
        }
    }

    /// エンティティリスナーへ整数引数3つで通知する (登録順)。
    pub fn notify_listeners_three(&self, args: [i32; 3]) {
        if let Some(list) = self.listeners.get(&ListenerKind::Entity) {
            for listener in list {
                listener.notify_three(args);
            }
        }
    }

    /// エンティティリスナーへ整数引数4つで通知する (登録順)。
    pub fn notify_listeners_four(&self, args: [i32; 4]) {
        if let Some(list) = self.listeners.get(&ListenerKind::Entity) {
            for listener in list {
                listener.notify_four(args);
            }
        }
    }

    /// エンティティリスナーへ整数引数5つで通知する (登録順)。
    pub fn notify_listeners_five(&self, args: [i32; 5]) {
        if let Some(list) = self.listeners.get(&ListenerKind::Entity) {
            for listener in list {
                listener.notify_five(args);
            }
        }
    }

    /// コンタクトリスナーへ通知する (登録順)。対象2つ、付随値、点の
    /// 3成分、末尾の付随値の7値がそのまま転送される。
    pub fn notify_contact_listeners(
        &self,
        first: WorldObjectId,
        second: WorldObjectId,
        extra: WorldObjectId,
        point: [f32; 3],
        trailing: WorldObjectId,
    ) {
        if let Some(list) = self.listeners.get(&ListenerKind::Contact) {
            for listener in list {
                listener.notify_contact(first, second, extra, point, trailing);
            }
        }
    }

    /// 2点を変換してからエンティティリスナーへ点ペアとして通知する。
    pub fn notify_transformed_contact_pair(
        &self,
        transform: &WorldTransform,
        first_point: [f32; 3],
        second_point: [f32; 3],
        x: i32,
        y: i32,
    ) {
        let transformed_first = transform.transform_point(first_point);
        let transformed_second = transform.transform_point(second_point);
        if let Some(list) = self.listeners.get(&ListenerKind::Entity) {
            for listener in list {
                listener.notify_point_pair(transformed_first, transformed_second, x, y);
            }
        }
    }
}

/// インデックス付き値 (クリア対象のファントムとサブオブジェクトフラグ)。
#[derive(Clone, Debug)]
pub struct IndexedValue {
    /// ファントム
    pub phantom: WorldObjectId,
    /// サブオブジェクトのフラグワード (無い場合は削除入口へ回る)
    pub sub_flags: Option<u32>,
}

/// 保留追加フラッシュの閾値。
pub const PENDING_ADD_FLUSH_THRESHOLD: usize = 3000;
/// ステップ先頭の保留処理キャップ。
pub const PENDING_PROCESS_CAP: usize = 0xbb8;

/// ラッパー側エンティティフラグの対象ビット (0x30 のどちらかが立っていれば追跡済み)。
pub const WRAPPER_FLAG_TRACKED_MASK: u32 = 0x30;
/// 保留追加時に立つフラグビット。
pub const WRAPPER_FLAG_PENDING: u32 = 0x20;

/// 保留追加の結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PendingAddOutcome {
    /// 追跡済みのため何もしない (戻り値は成功扱い)
    AlreadyTracked,
    /// 保留追加リストへ積まれた
    Queued,
    /// バッチ外のためワールドへ直接処理する
    Direct,
}

/// ワールドラッパーの保留追加/保留削除キュー。
///
/// バッチ中は追加を保留リストへ積み (3000件で全フラッシュ)、ステップ先頭で
/// 保留追加を末尾ウィンドウ分だけ処理し、ステップ末尾で保留削除を
/// 末尾ウィンドウ分だけ流す (フラッシュ時は所有者フラグの 0x20 が落ちる)。
#[derive(Default)]
pub struct GamebryoPendingAdds {
    batch_depth: u32,
    pending_adds: Vec<WorldObjectId>,
    pending_removals: Vec<WorldObjectId>,
    entity_flags: HashMap<WorldObjectId, u32>,
    /// ステップ先頭で処理できる件数 (供給側の都合で決まる)
    pub process_available_count: usize,
    /// フラッシュで流せる件数 (供給側の都合で決まる)
    pub removal_available_count: usize,
    /// 閾値フラッシュが走った回数
    pub full_flush_count: usize,
}

impl GamebryoPendingAdds {
    /// 予算無制限の既定で生成する。
    pub fn new() -> Self {
        Self {
            batch_depth: 0,
            pending_adds: Vec::new(),
            pending_removals: Vec::new(),
            entity_flags: HashMap::new(),
            process_available_count: usize::MAX,
            removal_available_count: usize::MAX,
            full_flush_count: 0,
        }
    }

    /// バッチを開始する。
    pub fn begin_batch(&mut self) {
        self.batch_depth += 1;
    }

    /// バッチを終了する。
    pub fn end_batch(&mut self) {
        self.batch_depth = self.batch_depth.saturating_sub(1);
    }

    /// バッチ深さ。
    pub fn batch_depth(&self) -> u32 {
        self.batch_depth
    }

    /// エンティティのラッパーフラグ。
    pub fn entity_flags(&self, entity: WorldObjectId) -> u32 {
        self.entity_flags.get(&entity).copied().unwrap_or(0)
    }

    /// エンティティのラッパーフラグを設定する。
    pub fn set_entity_flags(&mut self, entity: WorldObjectId, flags: u32) {
        self.entity_flags.insert(entity, flags);
    }

    /// 保留追加の件数。
    pub fn pending_add_count(&self) -> usize {
        self.pending_adds.len()
    }

    /// 保留削除の件数。
    pub fn pending_removal_count(&self) -> usize {
        self.pending_removals.len()
    }

    /// エンティティの追加を要求する。
    ///
    /// 物理エンティティが無い、またはフラグの 0x30 のどちらかが立っていれば
    /// 追跡済みとして成功を返す。バッチ中はフラグに 0x20 を立てて保留リストへ
    /// 積む (積む前に 3000 件へ達していた場合は保留全件をフラッシュして返す)。
    /// バッチ外は Direct を返し、呼び出し側がワールドへ直接処理する。
    pub fn add_entity(
        &mut self,
        entity: WorldObjectId,
        has_physics_entity: bool,
    ) -> (PendingAddOutcome, Vec<WorldObjectId>) {
        let flags = self.entity_flags(entity);
        if !has_physics_entity || (flags & WRAPPER_FLAG_TRACKED_MASK) != 0 {
            return (PendingAddOutcome::AlreadyTracked, Vec::new());
        }
        if self.batch_depth > 0 {
            self.entity_flags.insert(entity, flags | WRAPPER_FLAG_PENDING);
            let mut flushed = Vec::new();
            if self.pending_adds.len() >= PENDING_ADD_FLUSH_THRESHOLD {
                flushed = std::mem::take(&mut self.pending_adds);
                self.full_flush_count += 1;
            }
            self.pending_adds.push(entity);
            return (PendingAddOutcome::Queued, flushed);
        }
        (PendingAddOutcome::Direct, Vec::new())
    }

    /// 削除を保留リストへ積む。
    pub fn queue_removal(&mut self, entity: WorldObjectId) {
        self.pending_removals.push(entity);
    }

    /// ステップ先頭の保留追加処理。件数を 0xbb8 でキャップし、
    /// 処理できる件数との小さい方だけ末尾ウィンドウを処理対象として返す。
    pub fn process_pending_adds(&mut self) -> Vec<WorldObjectId> {
        if self.pending_adds.is_empty() {
            return Vec::new();
        }
        let mut count = self.pending_adds.len();
        if count >= PENDING_PROCESS_CAP {
            count = PENDING_PROCESS_CAP;
        }
        let take = count.min(self.process_available_count);
        let start = self.pending_adds.len() - take;
        self.pending_adds.drain(start..).collect()
    }

    /// 保留削除のフラッシュ。件数を 3000 でキャップし、流せる件数との
    /// 小さい方だけ末尾ウィンドウを削除対象として返し、各対象の
    /// ラッパーフラグから 0x20 を落とす。
    pub fn flush_removals(&mut self) -> Vec<WorldObjectId> {
        if self.pending_removals.is_empty() {
            return Vec::new();
        }
        let mut count = self.pending_removals.len();
        if count >= PENDING_ADD_FLUSH_THRESHOLD {
            count = PENDING_ADD_FLUSH_THRESHOLD;
            self.pending_removals.truncate(count);
        }
        let take = count.min(self.removal_available_count);
        let start = count - take;
        let flushed: Vec<WorldObjectId> = self.pending_removals.drain(start..).collect();
        for entity in &flushed {
            if let Some(flags) = self.entity_flags.get_mut(entity) {
                *flags &= !WRAPPER_FLAG_PENDING;
            }
        }
        flushed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravity_default_converts_to_port_units() {
        let core = WorldCore::new();
        let gravity = core.gravity_in_game_units();
        assert!((gravity.x - 0.0).abs() < 1e-3);
        assert!((gravity.y - 0.0).abs() < 1e-3);
        assert!((gravity.z - (-68.5906)).abs() < 1e-3, "{}", gravity.z);
    }

    #[test]
    fn quality_flags_match_canon_formula() {
        // state=3, code=5: 5%4=1 < 3%4=3 で第一ワードは反転 (!1 << 14 = 0x8000),
        // 5 < 3 は偽で第二ワードはそのまま (2 << 14 = 0x8000)
        let (first, second) = compute_collidable_quality_flags(0x0001, 0x0002, 3, 1, 2, 5);
        assert_eq!(first, 0x8001);
        assert_eq!(second, 0x8002);
        // state=3, code=2: 両方とも反転条件を満たす (!1 << 14 = 0x8000)
        let (first, second) = compute_collidable_quality_flags(0x3fff, 0x3fff, 3, 1, 1, 2);
        assert_eq!(first, 0xbfff);
        assert_eq!(second, 0xbfff);
        // state=0, code=0: どちらの反転条件も満たさない (3 << 14 = 0xc000)
        let (first, second) = compute_collidable_quality_flags(0, 0, 0, 3, 3, 0);
        assert_eq!(first, 0xc000);
        assert_eq!(second, 0xc000);
    }

    #[test]
    fn locked_add_entity_queues_and_executes_on_unlock() {
        let mut core = WorldCore::new();
        core.lock_critical_operations();
        assert_eq!(core.add_entity(42, 1), None);
        assert_eq!(core.pending_operation_count(), 1);
        assert_eq!(core.entity_count(), 0);
        core.unlock_critical_operations();
        assert_eq!(core.entity_count(), 1);
        assert_eq!(core.entity(42).map(|e| e.uid), Some(1));
        let executed = core.take_executed_operations();
        assert_eq!(executed.len(), 1);
    }

    #[test]
    fn set_entity_position_is_position_only_and_queues_when_locked() {
        let mut core = WorldCore::new();
        core.add_entity(7, 1);
        core.set_entity_position(7, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(core.entity(7).unwrap().position, Vec3::new(1.0, 2.0, 3.0));
        core.lock_critical_operations();
        core.set_entity_position(7, Vec3::new(9.0, 9.0, 9.0));
        assert_eq!(core.entity(7).unwrap().position, Vec3::new(1.0, 2.0, 3.0));
        let pending = core.pending_operation_count();
        assert_eq!(pending, 1);
        core.unlock_critical_operations();
        assert_eq!(core.entity(7).unwrap().position, Vec3::new(9.0, 9.0, 9.0));
    }

    #[test]
    fn remove_entities_empty_batch_is_noop_and_locked_batch_queues_type7() {
        let mut core = WorldCore::new();
        core.add_entity(1, 1);
        core.remove_entities(&[]);
        assert_eq!(core.entity_count(), 1);
        core.lock_critical_operations();
        core.remove_entities(&[1]);
        assert_eq!(core.entity_count(), 1);
        core.unlock_critical_operations();
        assert_eq!(core.entity_count(), 0);
    }

    #[test]
    fn phantom_overlap_sync_is_filter_gated_and_mirrored_for_kind2() {
        let mut core = WorldCore::new();
        core.add_phantom(10);
        assert!(core.sync_phantom_overlap(10, 20, 2));
        assert!(core.phantom_overlaps(10, 20));
        assert!(core.phantom_overlaps(20, 10));
        core.collision_filter.disable_pair(10, 20);
        assert!(core.sync_phantom_overlap(10, 20, 2));
        assert!(!core.phantom_overlaps(10, 20));
        assert!(!core.phantom_overlaps(20, 10));
    }

    #[test]
    fn pending_adds_wrapper_threshold_and_flags() {
        let mut queue = GamebryoPendingAdds::new();
        // 物理エンティティなしは追跡済み扱い
        assert_eq!(
            queue.add_entity(1, false).0,
            PendingAddOutcome::AlreadyTracked
        );
        // バッチ外は直接
        assert_eq!(queue.add_entity(2, true).0, PendingAddOutcome::Direct);
        queue.begin_batch();
        assert_eq!(queue.add_entity(3, true).0, PendingAddOutcome::Queued);
        assert_eq!(queue.entity_flags(3) & WRAPPER_FLAG_PENDING, WRAPPER_FLAG_PENDING);
        // 0x20 が立っているので再追加は追跡済み
        assert_eq!(
            queue.add_entity(3, true).0,
            PendingAddOutcome::AlreadyTracked
        );
    }

    #[test]
    fn flush_removals_takes_tail_window_and_clears_flag() {
        let mut queue = GamebryoPendingAdds::new();
        queue.removal_available_count = 2;
        queue.set_entity_flags(5, WRAPPER_FLAG_PENDING);
        queue.queue_removal(5);
        queue.queue_removal(6);
        queue.queue_removal(7);
        let flushed = queue.flush_removals();
        assert_eq!(flushed, vec![6, 7]);
        assert_eq!(queue.pending_removal_count(), 1);
        assert_eq!(queue.entity_flags(5) & WRAPPER_FLAG_PENDING, WRAPPER_FLAG_PENDING);
    }

    #[test]
    fn stream_block_round_trip_and_default_float() {
        let mut block = SerializedWorldDataBlock::default();
        block.first_block[0] = 0x11;
        block.value_c4 = 7;
        block.default_float = 2.5;
        block.has_shape = true;
        block.conditional_value = 0x1234;
        let bytes = block.write_to_stream();
        let mut read_back = SerializedWorldDataBlock::default();
        let consumed = read_back.read_from_stream(&bytes, true, 0x1e, true);
        assert_eq!(consumed, bytes.len());
        assert_eq!(read_back.first_block[0], 0x11);
        assert_eq!(read_back.value_c4, 7);
        assert_eq!(read_back.default_float, 2.5);
        assert_eq!(read_back.conditional_value, 0x1234);

        let mut zero_float = SerializedWorldDataBlock::default();
        zero_float.default_float = 0.0;
        let bytes = zero_float.write_to_stream();
        let mut read_zero = SerializedWorldDataBlock::default();
        read_zero.read_from_stream(&bytes, true, 0, false);
        assert_eq!(read_zero.default_float, 100.0);
    }

    #[test]
    fn shape_collection_unwraps_and_excludes() {
        let records = vec![
            ShapeRecord {
                shape_type: 0x17,
                child: Some(Box::new(ShapeRecord {
                    shape_type: 0x05,
                    child: None,
                    object: 100,
                })),
                object: 100,
            },
            ShapeRecord {
                shape_type: 0x16,
                child: None,
                object: 200,
            },
        ];
        let mut set = Vec::new();
        collect_shapes_into_set(&records, &mut set);
        assert_eq!(set, vec![100]);
    }
}
