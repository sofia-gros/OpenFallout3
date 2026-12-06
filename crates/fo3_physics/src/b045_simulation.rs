//! 物理シミュレーションの進行制御（種別ディスパッチ、時刻の丸め、段取り）。
//!
//! 根拠: 台帳要素トレース（シミュレーション本体ファイルの各行）。
//! 実ステップ・衝突・タイマは名前つきシームとしてイベントで表す。

/// シミュレーションのモデル。
#[derive(Clone, Debug, Default)]
pub struct Simulation {
    /// シミュレーション種別（0 = 全段、1/2/3 = 個別段）。
    pub sim_type: u32,
    /// 現在のシミュレーション時刻。
    pub sim_time: f32,
    /// 1 ステップの時間幅。
    pub step_delta: f32,
    /// 経過時刻。
    pub elapsed_time: f32,
    /// フレーム目印時刻（-1.0 = 無効）。
    pub frame_marker_time: f32,
    /// 目印へ吸着させる許容差。
    pub frame_marker_snap: f32,
    /// ステップ済みか。
    pub has_stepped: bool,
    /// 記録されたイベント（シーム呼び出し順）。
    pub events: Vec<String>,
}

impl Simulation {
    /// 種別ディスパッチ: 種別 0 のときは全段、種別が段番号と一致する
    /// ときだけその段（シーム）を呼び、最後に種別を返す。
    pub fn dispatch_by_type(&mut self, delta: f32) -> u32 {
        if self.sim_type == 0 || self.sim_type == 1 {
            self.events.push(format!("stage10:{}", delta));
        }
        if self.sim_type == 0 || self.sim_type == 2 {
            self.events.push("stage14".to_string());
        }
        if self.sim_type == 0 || self.sim_type == 3 {
            self.events.push("stage18".to_string());
        }
        self.sim_type
    }

    /// 丸めた現在時刻: 目印が有効で差が許容差未満なら目印を現在時刻へ吸着させ、
    /// 目印が無効なら現在時刻、そうでなければ両者の小さい方を返す。
    pub fn clamped_simulation_time(&mut self) -> f32 {
        if self.frame_marker_time != -1.0 {
            if (self.frame_marker_time - self.sim_time).abs() < self.frame_marker_snap {
                self.frame_marker_time = self.sim_time;
            }
        }
        if self.frame_marker_time == -1.0 {
            self.sim_time
        } else {
            self.sim_time.min(self.frame_marker_time)
        }
    }

    /// 派生ステップ本体（部分着地）: 呼び出し（シーム）の後、種別 3 なら
    /// (経過時刻, 現在時刻)、そうでなければ (現在時刻, 現在時刻 + 幅) で
    /// ステップ情報（シーム）を作って実ステップ（シーム）を呼ぶ。
    /// 外部状態フラグ（引数）が立っていれば種別を返して終わる。
    /// 種別 2 では時刻を幅ぶん進め、後処理（シーム・任意）を挟んで
    /// ステップ済みにする。最後に種別を 0 に戻して 0 を返す。
    pub fn derived_step(&mut self, external_flag: bool, has_post: bool) -> u32 {
        self.events.push("world_prepare".to_string());
        let info = if self.sim_type == 3 {
            (self.elapsed_time, self.sim_time)
        } else {
            (self.sim_time, self.sim_time + self.step_delta)
        };
        self.events.push(format!("step:{}..{}", info.0, info.1));
        if external_flag {
            self.events.push("timer".to_string());
            return self.sim_type;
        }
        if self.sim_type == 2 {
            self.sim_time += self.step_delta;
            if has_post {
                self.events.push("post_collide".to_string());
            }
            self.has_stepped = true;
        }
        self.sim_type = 0;
        0
    }

    /// シミュレーション実行（部分着地）: 種別が 0 でなければ派生ステップへ
    /// 委ね、それ以外は開始時刻から幅ぶんのステップ（シーム）を行い、
    /// 外部状態（引数）で種別 2 を返し、そうでなければ時刻を進め、
    /// 後処理（任意・シーム）を挟んでステップ済みにし種別を 0 へ戻す。
    pub fn simulate(&mut self, external_state_is_2: bool, has_post: bool) -> u32 {
        if self.sim_type != 0 {
            let r = self.derived_step(false, has_post);
            return r;
        }
        let start = self.sim_time;
        self.events.push(format!("step:{}..{}", start, start + self.step_delta));
        if external_state_is_2 {
            self.sim_type = 2;
            return 2;
        }
        self.sim_time += self.step_delta;
        if has_post {
            self.events.push("post_collide".to_string());
        }
        self.has_stepped = true;
        self.sim_type = 0;
        0
    }

    /// コマンド実行（部分着地）: 丸めた時刻をコマンド ID に入れ、
    /// 上限以上かつ節点条件（引数）が成り立てば計時（シーム）を挟んで
    /// 処理（シーム）し、最後に内容個数を 0 にして 0 を返す。
    pub fn run_command(&mut self, free_list_limit: u32, node_ready: bool) -> u32 {
        let clamped = self.clamped_simulation_time();
        let command_id = clamped as u32;
        if command_id >= free_list_limit && node_ready {
            self.events.push("timer_a".to_string());
            self.events.push("process_node".to_string());
            self.events.push("timer_b".to_string());
        }
        self.events.push("clear_content".to_string());
        0
    }

    /// ローカルステップ（部分着地）: 幅を保存し、必要メモリ（シーム値）が
    /// 空きを超え、かつ確保可能でなければ状態を立て種別を 1 にして 1 を返す。
    /// そうでなければステップ情報の設定・保守（シーム）・実ステップ（シーム）
    /// を行い、ステップ済みを落として種別を 0 にし 0 を返す。
    pub fn step_local(&mut self, delta: f32, mem_needed: i32, free_bytes: i32, can_allocate: bool) -> u32 {
        self.step_delta = delta;
        if mem_needed > free_bytes && !can_allocate {
            self.events.push("memory_state=1".to_string());
            self.sim_type = 1;
            return 1;
        }
        self.events.push("set_step_info".to_string());
        self.events.push("maintenance".to_string());
        self.events.push("step_internal".to_string());
        self.has_stepped = false;
        self.sim_type = 0;
        0
    }
}

/// 2 引数への転送（第 3 引数は使わない）。
pub fn forward_two_args(a: i32, b: i32, _unused: i32) -> (i32, i32) {
    (a, b)
}

/// 内部積分への転送（シーム）。正準本体に return 文が無い行のため、
/// 戻り値はシーム側の値をそのまま返す部分着地とする。
pub fn forward_integrate(seam_result: i32) -> i32 {
    seam_result
}

/// 線形キャスト収集の初期化（部分着地）: 早期終了距離に定数を入れ、
/// ヒット数を 0 にし、データ先を内蔵ストレージへ戻し、ディスパッチャから
/// 接触 ID と生成関数トークンを移す順序をイベントで返す。
pub fn collect_linear_cast_init(agent_count_is_zero_type: usize) -> Vec<String> {
    vec![
        "early_out=const".to_string(),
        "hit_count=0".to_string(),
        "data=storage".to_string(),
        "contact_ids=agent0".to_string(),
        format!("create_func=agent{}", agent_count_is_zero_type),
        "cast_call".to_string(),
    ]
}

/// 境界集め（部分着地）: 各要素について、境界の第 1 成分が第 2 成分より
/// 大きければ通知（シーム）を出し、境界 2 ブロックを出力へ順にコピーする。
/// 戻り値はコピーされたブロック総数。
pub fn gather_bounds(bounds: &[[[f32; 4]; 2]], out: &mut Vec<[f32; 4]>, events: &mut Vec<String>) -> usize {
    for (i, b) in bounds.iter().enumerate() {
        if b[0][0] > b[1][0] {
            events.push(format!("notify:{}", i));
        }
        out.push(b[0]);
        out.push(b[1]);
    }
    bounds.len() * 2
}

/// 汎用 4 引数転送: (a1, a2, a3, 線形キャスト収集トークン, a4) の順で渡す。
pub fn forward_with_collector(a1: i32, a2: i32, a3: i32, a4: i32) -> (i32, i32, i32, &'static str, i32) {
    (a1, a2, a3, "collect_linear_cast", a4)
}

/// 歩行ステップの設定（部分着地）: 世界の保持値へステップベクトルを写し、
/// 別フィールドへも写し、情報ブロックへ設定（シーム）した後、
/// カウンタを 1 増やして各要素へ通知（シーム）する順序をイベントで返す。
pub fn apply_gravity_step(element_count: usize, interrupted: bool) -> Vec<String> {
    let mut events = vec![
        "copy_to_world".to_string(),
        "copy_to_field".to_string(),
        "set_step_info".to_string(),
        "counter+=1".to_string(),
    ];
    for i in 0..element_count {
        events.push(format!("notify_entity:{}", i));
        if interrupted {
            events.push("native_done".to_string());
            events.push("stamp_end".to_string());
            return events;
        }
    }
    events.push("native_done".to_string());
    events.push("counter+=1".to_string());
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_types() {
        let mut s = Simulation { sim_type: 0, ..Default::default() };
        assert_eq!(s.dispatch_by_type(0.016), 0);
        assert_eq!(s.events.len(), 3);
        let mut s2 = Simulation { sim_type: 2, ..Default::default() };
        assert_eq!(s2.dispatch_by_type(0.016), 2);
        assert_eq!(s2.events, vec!["stage14".to_string()]);
    }

    #[test]
    fn clamped_time_snaps_and_mins() {
        let mut s = Simulation { sim_time: 10.0, frame_marker_time: 10.05, frame_marker_snap: 0.1, ..Default::default() };
        assert_eq!(s.clamped_simulation_time(), 10.0);
        assert_eq!(s.frame_marker_time, 10.0);
        let mut s2 = Simulation { sim_time: 10.0, frame_marker_time: -1.0, frame_marker_snap: 0.1, ..Default::default() };
        assert_eq!(s2.clamped_simulation_time(), 10.0);
        let mut s3 = Simulation { sim_time: 10.0, frame_marker_time: 9.0, frame_marker_snap: 0.1, ..Default::default() };
        assert_eq!(s3.clamped_simulation_time(), 9.0);
    }

    #[test]
    fn simulate_type2_advances() {
        let mut s = Simulation { sim_type: 2, sim_time: 1.0, step_delta: 0.5, ..Default::default() };
        // simulate は種別 != 0 で派生ステップへ委ねる。種別 2 は時刻を進める。
        assert_eq!(s.simulate(false, false), 0);
        assert_eq!(s.sim_time, 1.5);
        assert!(s.has_stepped);
        assert_eq!(s.sim_type, 0);
    }

    #[test]
    fn step_local_memory_gate() {
        let mut s = Simulation::default();
        assert_eq!(s.step_local(0.016, 100, 10, false), 1);
        assert_eq!(s.sim_type, 1);
        let mut s2 = Simulation::default();
        assert_eq!(s2.step_local(0.016, 5, 10, false), 0);
        assert_eq!(s2.sim_type, 0);
    }

    #[test]
    fn forwards_and_gather() {
        assert_eq!(forward_two_args(1, 2, 99), (1, 2));
        assert_eq!(forward_with_collector(1, 2, 3, 4), (1, 2, 3, "collect_linear_cast", 4));
        let bounds = [[[2.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]]];
        let mut out = vec![];
        let mut ev = vec![];
        assert_eq!(gather_bounds(&bounds, &mut out, &mut ev), 2);
        assert_eq!(ev, vec!["notify:0".to_string()]);
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn gravity_step_order() {
        let ev = apply_gravity_step(2, false);
        assert_eq!(ev[0], "copy_to_world");
        assert_eq!(ev[3], "counter+=1");
        assert_eq!(ev[4], "notify_entity:0");
        let ev2 = apply_gravity_step(2, true);
        assert_eq!(ev2.last().map(|s| s.as_str()), Some("stamp_end"));
    }
}
