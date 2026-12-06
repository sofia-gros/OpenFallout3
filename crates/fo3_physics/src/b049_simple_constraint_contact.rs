//! 単純制約コンタクトマネージャ群の下書き。
//!
//! コンタクト生成・除去、プロパティ計算、インデックス表の操作を、
//! ワールドや制約オーナへの通知をシームとして明示して表す。
//! 物理パラメータの計算自体は原典の式のまま保持する。

use std::sync::atomic::AtomicI32;

/// グローバルなコンタクト作業セルへの参照を返す。
pub fn global_contact_cell() -> &'static AtomicI32 {
    static CELL: AtomicI32 = AtomicI32::new(0);
    &CELL
}

/// コンタクト対の処理レコード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContactPairRecord {
    pub first_input: usize, // 第1入力の識別子。
    pub second_input: usize, // 第2入力の識別子。
    pub owner: usize, // 所有マネージャの識別子。
    pub flags: u16, // フラグ（初期値は全ビット立て）。
    pub first_contact: usize, // 第1コンタクトの識別子。
    pub second_contact: usize, // 第2コンタクトの識別子。
}

/// コンタクト対を処理する。
///
/// 順序: 所有者の第1実体からディスパッチ先を得る → レコードを組み立てる
/// （フラグは 0xffff）→ ディスパッチする → 第1実体のリスナ語が非0なら通知する
/// → 第2実体についても同様に通知する。
#[allow(clippy::too_many_arguments)]
pub fn process_contact_pair(
    owner: usize,
    entity_a: usize,
    entity_b: usize,
    dispatch_target: usize,
    first_input: usize,
    second_input: usize,
    listener_words: (u16, u16),
    dispatch: &mut dyn FnMut(usize, &ContactPairRecord),
    notify: &mut dyn FnMut(usize, &ContactPairRecord),
) {
    let record = ContactPairRecord {
        first_input,
        second_input,
        owner,
        flags: 0xffff,
        first_contact: entity_a,
        second_contact: entity_b,
    };
    dispatch(dispatch_target, &record);
    if listener_words.0 != 0 {
        notify(entity_a, &record);
    }
    if listener_words.1 != 0 {
        notify(entity_b, &record);
    }
}

/// 位置前進を試みるマネージャ状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceState {
    pub position: u16, // 現在位置。
    pub data_field4: i32, // データ側の加算フィールド。
    pub data_limit: u16, // データ側の上限（符号なし16ビット）。
}

impl AdvanceState {
    /// 値を前進させる。限界を超えたら1を返して位置を変えない。
    ///
    /// 計算: フィールドへ値を加える → 現在位置へ加えたフィールドを加える →
    /// 上限から2を引く → 現在位置が上限を超えたら1を返す。そうでなければ
    /// 位置の下位1バイト同士の和を位置へ書く（上位バイトは消える）。
    pub fn try_advance(&mut self, value: i32) -> i32 {
        let field4 = self.data_field4 + value;
        let current = self.position as i32 + field4;
        let limit = self.data_limit as i32 - 2;
        if current > limit {
            return 1;
        }
        self.data_field4 = field4;
        self.position = ((self.position as u8).wrapping_add(value as u8)) as u16;
        0
    }
}

/// 仮想関数テーブル経由の転送（6引数）。
pub fn forward_to_vf44<F: FnMut(i32, f32, i32, i32, i32, i32)>(mut sink: F, a: i32, b: f32, c: i32, d: i32, e: i32, f: i32) {
    sink(a, b, c, d, e, f);
}

/// 衝突クエリの文脈。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionQueryContext {
    pub result: i32, // 結果コード（初期値は0）。
    pub f: f32, // 浮動小数フィールド。
}

/// 2実体への衝突クエリを実行する。
///
/// 順序: 対象オブジェクトを引数 (a1, a2, 7, a9) で得る → 相手オブジェクトは
/// 両者の排他的論理和で表される → 文脈を組み立て結果を0にする → 本処理シームを呼ぶ
/// → 各オブジェクトのリスナ語が非0なら個別処理シームを呼ぶ →
/// 結果が1なら後処理シームを呼び、そうでなければ文脈の浮動小数を出力へ書く。
#[allow(clippy::too_many_arguments)]
pub fn run_collision_query(
    object_a_flag: u16,
    object_b_flag: u16,
    process: &mut dyn FnMut(&mut CollisionQueryContext),
    per_object: &mut dyn FnMut(&CollisionQueryContext),
    on_hit: &mut dyn FnMut(),
    out: &mut f32,
) -> i32 {
    let mut ctx = CollisionQueryContext { result: 0, f: 0.0 };
    process(&mut ctx);
    if object_a_flag != 0 {
        per_object(&ctx);
    }
    if object_b_flag != 0 {
        per_object(&ctx);
    }
    if ctx.result == 1 {
        on_hit();
    } else {
        *out = ctx.f;
    }
    ctx.result
}

/// 閾値を超えるバイトをすべて1減らす（逆順に走査し、0xff は対象外）。
pub fn decrement_bytes_above_value(bytes: &mut [u8], threshold: u32) {
    for i in (0..bytes.len()).rev() {
        let c = bytes[i];
        if c != 0xff && (c as i32) > threshold as i32 {
            bytes[i] -= 1;
        }
    }
}

/// プロパティブロックへのオフセット（添字表のバイト×32 + 0x30）。
pub fn property_block_offset(index_byte: u8) -> usize {
    0x30 + index_byte as usize * 32
}

/// プロパティブロックへのオフセット（可変長形式）。
///
/// 添字バイトが 0xff なら無効。そうでなければ
/// 0x30 + （ヘッダの16ビット値 << 5） + （ヘッダのバイト × 符号付き添字値）。
pub fn property_block_offset_variable(header_word: u16, header_byte: u8, index_byte: u8) -> Option<usize> {
    if index_byte == 0xff {
        return None;
    }
    let signed = index_byte as i16;
    Some(0x30 + ((header_word as usize) << 5) + (header_byte as i32 * signed as i32) as usize)
}

/// マネージャの構築（所有ワールドを保持するだけ）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContactManagerCore {
    pub owning_world: usize, // 所有ワールドの識別子。
}

/// ワールドを保持してマネージャを構築する。
pub fn construct_contact_manager(world: usize) -> ContactManagerCore {
    ContactManagerCore { owning_world: world }
}

/// コンタクト初期化の結果（記録された代入列）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitContactResult {
    pub state06: u8, // 状態フラグ（1が書かれる）。
    pub cache_mode: u8, // キャッシュのモード（0が書かれる）。
    pub data_mode: u8, // データのモード（0が書かれる）。
    pub active_index: u16, // 選択されたアクティブ添字。
}

/// コンタクトを初期化し、テーブルからアクティブ添字を選ぶ。
///
/// 添字1は第2入力の +0x2a の16ビット値、添字2は第3入力の +0x2a の16ビット値。
/// エントリは テーブル[0x1bb0 + 添字1*10 + 添字2] の符号付きバイト、
/// アクティブ添字は テーブル[0x1c58 + (エントリ << 6)] の16ビット値。
pub fn init_contact_active_index(table: &[u8], second: &[u8], third: &[u8]) -> InitContactResult {
    let read_u16 = |bytes: &[u8], off: usize| u16::from_le_bytes([bytes[off], bytes[off + 1]]);
    let idx1 = read_u16(second, 0x2a) as usize;
    let idx2 = read_u16(third, 0x2a) as usize;
    let entry = table[0x1bb0 + idx1 * 10 + idx2] as i8;
    let active = read_u16(table, 0x1c58 + ((entry as i32) << 6) as usize);
    InitContactResult { state06: 1, cache_mode: 0, data_mode: 0, active_index: active }
}

/// コンタクトプロパティの計算結果。
#[derive(Clone, Debug, PartialEq)]
pub struct ContactProperties {
    pub slip_angle: f32, // 滑り角（両剛体の値の積の平方根）。
    pub elasticity: u8, // 弾性（積の平方根をスケールして整数化したバイト値）。
    pub flags: u16, // フラグ（0で初期化）。
    pub contact_data: Vec<i32>, // 書き込まれた形状キー列。
    pub body: usize, // 返される剛体の識別子。
}

/// コンタクトプロパティを計算し、形状キー列を埋める。
///
/// 順序: 滑り角 = sqrt(Bの値 * Aの値)、弾性 = sqrt(Bの値 * Aの値) に
/// スケールを掛けて整数化 → 第1入力のルート所有者を得る →
/// 個数の合計が非0なら所有者と一致する側を先にし、個数を上限で丸め、
/// 先側のキーを親方向へ辿って書き、残りを後側で埋める → 所有者を返す。
#[allow(clippy::too_many_arguments)]
pub fn compute_contact_properties(
    body_a: usize,
    body_b: usize,
    slip_a: f32,
    slip_b: f32,
    elasticity_a: f32,
    elasticity_b: f32,
    elasticity_scale: f32,
    root_owner_of_a: usize,
    chain_a: &[i32],
    chain_b: &[i32],
    num_a: i32,
    num_b: i32,
    max_num: i32,
) -> ContactProperties {
    let slip_angle = (slip_b * slip_a).sqrt();
    let elasticity_raw = (elasticity_b * elasticity_a).sqrt();
    let elasticity = (elasticity_raw * elasticity_scale) as i32 as u8;
    let mut contact_data = Vec::new();
    let mut body = root_owner_of_a;
    if num_a + num_b != 0 {
        let (first, second, mut count_a, mut count_b) = if body == body_a {
            (chain_a, chain_b, num_a, num_b)
        } else {
            body = body_b;
            (chain_b, chain_a, num_a, num_b)
        };
        if count_a >= max_num {
            count_a = max_num;
        }
        let remaining = max_num - count_a;
        if count_b >= remaining {
            count_b = remaining;
        }
        for i in 0..count_a.max(0) as usize {
            if i < first.len() {
                contact_data.push(first[i]);
            }
        }
        for i in 0..count_b.max(0) as usize {
            if i < second.len() {
                contact_data.push(second[i]);
            }
        }
    }
    ContactProperties { slip_angle, elasticity, flags: 0, contact_data, body }
}

/// 制約情報の加算記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintInfoAdd {
    /// 2点の場合の加算 (0x20, 1, 1)。
    TwoPoints(u32, u32, u32),
    /// 奇数点の場合の加算 (0x30, 1, 1)。
    OddPoints(u32, u32, u32),
    /// 偶数点の場合の加算 (0x40, 1, 1)。
    EvenPoints(u32, u32, u32),
}

/// コンタクト点を除去する中核処理の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct RemovePointState {
    pub index_table: Vec<u8>, // 添字表。
    pub num_points: i32, // コンタクト点の個数。
    pub atom_flags: u16, // アトムのフラグ。
    pub properties: Vec<[u8; 16]>, // プロパティ列（点ごと）。
}

/// コンタクト点を除去し、残り個数を返す。
///
/// 順序: 添字を取り出して表を 0xff にする → 制約情報を個数に応じて加算する
/// （2点なら 0x20、奇数なら 0x30、偶数なら 0x40）→ 除去シームを呼ぶ →
/// プロパティの第0xfバイトのビット1を消す → 縮小シームで再割当を判定する →
/// 添字より大きいバイトを減らす → 制約内部があれば情報差し引きシームを呼ぶ →
/// 再割当があれば置換シームを呼ぶ → フラグへ5を立てる → 個数-1を返す。
pub fn remove_contact_point(
    state: &mut RemovePointState,
    point_id: usize,
    has_internal: bool,
    remove_seam: &mut dyn FnMut(i32),
    shrink_seam: &mut dyn FnMut() -> bool,
    sub_info_seam: &mut dyn FnMut(ConstraintInfoAdd),
    replace_seam: &mut dyn FnMut(),
) -> (i32, ConstraintInfoAdd) {
    let index = state.index_table[point_id] as i32;
    state.index_table[point_id] = 0xff;
    let info = if state.num_points == 2 {
        ConstraintInfoAdd::TwoPoints(0x20, 1, 1)
    } else if state.num_points & 1 != 0 {
        ConstraintInfoAdd::OddPoints(0x30, 1, 1)
    } else {
        ConstraintInfoAdd::EvenPoints(0x40, 1, 1)
    };
    remove_seam(index);
    if let Some(props) = state.properties.get_mut(index as usize) {
        props[0xf] &= !2;
    }
    let reallocated = shrink_seam();
    decrement_bytes_above_value(&mut state.index_table, index as u32);
    if has_internal {
        sub_info_seam(info);
    }
    if reallocated {
        replace_seam();
    }
    state.atom_flags |= 5;
    (state.num_points - 1, info)
}

/// コンタクト点の追加結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AddPointOutcome {
    /// 容量超過で拒否（0xffff）。
    Rejected,
    /// イベント結果により除去された（0xffff）。
    RemovedByEvent,
    /// 追加された点の識別子。
    Added(u16),
}

/// コンタクト点を追加する中核計算。
///
/// 順序: 現在数 + 新規数が上限-2を超えたら拒否する → 新規数が0なら
/// クリティカルセクション追加を記録する → 点を割り当て位置と法線を写す →
/// プロパティ計算シームで主剛体を得て相手を選ぶ → 両剛体の点速度から
/// 相対速度を作り法線へ射影する → イベントを組み立てて発火する →
/// リスナがあれば各剛体へ通知する → 結果が1なら除去して拒否値を返す →
/// 反発が0でリスナが無ければ、逆質量の和から蓄積インパルスを計算する。
/// そうでなければコールバック要求を記録する。
#[allow(clippy::too_many_arguments)]
pub fn add_contact_point_core(
    current_count: u32,
    new_points: u32,
    max_properties: u32,
    point_id: u16,
    vel_a: [f32; 3],
    vel_b: [f32; 3],
    normal: [f32; 3],
    elasticity: f32,
    restitution_scale: f32,
    impulse_scale: f32,
    inv_mass_a: f32,
    inv_mass_b: f32,
    distance: f32,
    listener_counts: (i32, i32),
    event_result: i32,
    next_delay: u16,
    properties: &mut ContactPointPropertiesOut,
) -> (AddPointOutcome, bool, bool) {
    if current_count + new_points > max_properties - 2 {
        return (AddPointOutcome::Rejected, false, false);
    }
    let add_to_critical_section = new_points == 0;
    let projected = (vel_a[0] - vel_b[0]) * normal[0] + (vel_a[1] - vel_b[1]) * normal[1] + (vel_a[2] - vel_b[2]) * normal[2];
    properties.accumulated_impulse = 0.0;
    properties.user_data = 0;
    if event_result == 1 {
        return (AddPointOutcome::RemovedByEvent, add_to_critical_section, false);
    }
    properties.next_delay = next_delay;
    let restitution = elasticity * restitution_scale;
    let mut callback_requested = false;
    if restitution == 0.0 && listener_counts.0 <= 0 && listener_counts.1 <= 0 {
        let inv_mass_sum = inv_mass_a + inv_mass_b;
        let factor = 1.0f64 / (inv_mass_sum as f64 + 1.0e-10f64);
        properties.accumulated_impulse = (factor as f32) * impulse_scale * projected;
        properties.impulse_limit = 0.0;
        properties.distance = distance;
    } else {
        callback_requested = true;
    }
    (AddPointOutcome::Added(point_id), add_to_critical_section, callback_requested)
}

/// 追加されるコンタクト点のプロパティ出力。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactPointPropertiesOut {
    pub accumulated_impulse: f32, // 蓄積インパルス。
    pub user_data: u32, // ユーザデータ。
    pub impulse_limit: f32, // インパルス上限。
    pub distance: f32, // 距離。
    pub next_delay: u16, // 次回処理の遅延。
}

#[cfg(test)]
#[path = "b049_simple_constraint_contact_tests.rs"]
mod tests;
