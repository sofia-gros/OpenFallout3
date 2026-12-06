//! B021 ドラフト: ワールド保守マネージャの時刻リベースと計時。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 宛先フィールドの設定（台帳 G295:2）。
/// 引数の宛先の 0x14 と 0x18 へ自身の値を書く。
pub fn set_destination_fields(self_value: i32, destination: &mut (i32, i32)) {
    destination.0 = self_value;
    destination.1 = self_value;
}

/// 保守パラメータ（台帳 G295:3）。2 点の既定値を持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaintenanceParams {
    /// 第1点（33.0）
    pub point_a: f32,
    /// 第2点（63.0）
    pub point_b: f32,
}

impl Default for MaintenanceParams {
    fn default() -> Self {
        MaintenanceParams {
            point_a: 33.0,
            point_b: 63.0,
        }
    }
}

/// 時刻ログ名（台帳 G295:4 / G295:5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogName {
    /// 開始
    Begin,
    /// 詳細その1
    DetailFirst,
    /// 詳細その2
    DetailSecond,
    /// 終了
    End,
}

/// 時刻ログ（台帳 G295:4）。容量内でのみ記録する。
#[derive(Debug, Default)]
pub struct TraceLog {
    /// 記録列（名前、詳細、時刻印）
    pub records: Vec<(LogName, Option<LogName>, u32)>,
    /// 使用バイト数
    pub bytes_used: usize,
    /// 容量バイト数
    pub capacity_bytes: usize,
}

impl TraceLog {
    /// 16 バイト記録。現在位置が終端未満なら書く。
    pub fn record16(&mut self, name: LogName, detail: LogName, stamp: u32) {
        if self.bytes_used < self.capacity_bytes {
            self.records.push((name, Some(detail), stamp));
            self.bytes_used += 16;
        }
    }
    /// 12 バイト記録。現在位置が終端未満なら書く。
    pub fn record12(&mut self, name: LogName, stamp: u32) {
        if self.bytes_used < self.capacity_bytes {
            self.records.push((name, None, stamp));
            self.bytes_used += 12;
        }
    }
}

/// 計時つきステップ（台帳 G295:4）。
/// 開始記録、前処理、第2値が閾値以上なら第2記録とリベース、
/// 終了記録の順に行う。
pub fn traced_step(
    log: &mut TraceLog,
    stamp_of: &dyn Fn() -> u32,
    first: &mut f32,
    second: &f32,
    threshold: f32,
    prepare: fn(&mut f32),
    rebase: fn(&mut f32, &f32),
) {
    log.record16(LogName::Begin, LogName::DetailFirst, stamp_of());
    prepare(first);
    if *second >= threshold {
        log.record12(LogName::DetailSecond, stamp_of());
        rebase(first, second);
    }
    log.record12(LogName::End, stamp_of());
}

/// 計時つき条件呼び出し（台帳 G295:5）。
/// 開始記録（詳細は第2）、第2値が閾値以上ならリベース、
/// 終了記録の順に行う。
pub fn traced_conditional_call(
    log: &mut TraceLog,
    stamp_of: &dyn Fn() -> u32,
    first: &mut f32,
    second: &f32,
    threshold: f32,
    rebase: fn(&mut f32, &f32),
) {
    log.record16(LogName::Begin, LogName::DetailSecond, stamp_of());
    if *second >= threshold {
        rebase(first, second);
    }
    log.record12(LogName::End, stamp_of());
}

/// ステップ情報（台帳 G295:6）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct StepInfo {
    /// 開始時刻
    pub start_time: f32,
    /// 終了時刻
    pub end_time: f32,
    /// 時間刻み
    pub time_step: f32,
    /// 逆数
    pub inverse_delta_time: f32,
}

/// シミュレーション状態（台帳 G295:6）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SimulationState {
    /// 経過時間
    pub elapsed_time: f32,
    /// 現在時刻
    pub simulation_time: f32,
    /// フレームマーカ時刻（-1 は無効）
    pub frame_marker_time: f32,
}

/// エンティティ（台帳 G295:6）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TimedEntity {
    /// コマンド id
    pub command_id: u32,
}

/// アイランド（台帳 G295:6）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SimulationIsland {
    /// アクタエントリ列
    pub actors: Vec<TimedEntity>,
    /// トークン
    pub token: usize,
}

/// 時刻リベース対象ワールド（台帳 G295:6）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RebaseWorld {
    /// ステップ情報
    pub step_info: StepInfo,
    /// シミュレーション状態
    pub simulation: SimulationState,
    /// アクティブアイランド列
    pub islands: Vec<SimulationIsland>,
    /// 衝突入力のステップ情報
    pub collision_input_step_info: StepInfo,
    /// 衝突入力トークン
    pub collision_input_token: usize,
}

/// 時刻のリベース（台帳 G295:6）。
/// 引数ステップの差分を保ったままワールド側ステップを新しい
/// 時刻へ移し、ずれ分を経過時間・全アクタ・シミュレーションへ
/// 伝播させ、最後に引数へ結果を写し戻す。
pub fn rebase_time(
    new_time: f32,
    world: &mut RebaseWorld,
    step_info: &mut StepInfo,
    shift_island: fn(usize, f32, f32, usize),
    shift_time: fn(&mut SimulationState, f32),
) {
    let delta_time = step_info.end_time - step_info.start_time;
    world.step_info.start_time = new_time;
    world.step_info.end_time = new_time + delta_time;
    world.step_info.time_step = delta_time;
    world.step_info.inverse_delta_time = 1.0 / world.step_info.time_step;
    let shift = world.step_info.start_time - step_info.start_time;
    world.simulation.elapsed_time += shift;
    world.simulation.simulation_time = world.step_info.start_time;
    if world.simulation.frame_marker_time != -1.0 {
        world.simulation.frame_marker_time = world.simulation.frame_marker_time + shift;
    }
    for island in &mut world.islands {
        for actor in &mut island.actors {
            actor.command_id = (actor.command_id as f32 + shift) as u32;
        }
        shift_island(
            island.token,
            step_info.end_time,
            world.step_info.end_time,
            world.collision_input_token,
        );
    }
    shift_time(&mut world.simulation, shift);
    *step_info = world.step_info;
    world.collision_input_step_info = world.step_info;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maintenance_defaults() {
        let p = MaintenanceParams::default();
        assert_eq!(p.point_a, 33.0);
        assert_eq!(p.point_b, 63.0);
    }

    #[test]
    fn rebase_shifts() {
        let mut world = RebaseWorld {
            step_info: StepInfo::default(),
            simulation: SimulationState {
                elapsed_time: 10.0,
                simulation_time: 0.0,
                frame_marker_time: -1.0,
            },
            islands: vec![SimulationIsland {
                actors: vec![TimedEntity { command_id: 100 }],
                token: 5,
            }],
            collision_input_step_info: StepInfo::default(),
            collision_input_token: 9,
        };
        let mut arg = StepInfo {
            start_time: 2.0,
            end_time: 3.5,
            time_step: 0.0,
            inverse_delta_time: 0.0,
        };
        rebase_time(5.0, &mut world, &mut arg, |_t, _a, _b, _c| {}, |_s, _sh| {});
        assert_eq!(world.step_info.start_time, 5.0);
        assert_eq!(world.step_info.end_time, 6.5);
        assert_eq!(world.step_info.time_step, 1.5);
        assert_eq!(world.simulation.elapsed_time, 13.0);
        assert_eq!(world.islands[0].actors[0].command_id, 103);
        assert_eq!(arg.start_time, 5.0);
    }

    #[test]
    fn traced_step_records() {
        let mut log = TraceLog {
            records: Vec::new(),
            bytes_used: 0,
            capacity_bytes: 1024,
        };
        let mut first = 1.0f32;
        traced_step(&mut log, &|| 7, &mut first, &2.0, 1.0, |_f| {}, |_f, _s| {});
        assert_eq!(log.records.len(), 3);
        assert_eq!(log.bytes_used, 16 + 12 + 12);
    }
}
