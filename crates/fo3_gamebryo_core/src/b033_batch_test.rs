//! B033 ドラフト (部分着地): バッチテストのモード切替状態機械。
//!
//! 中核 = モード前処理とワールドリスト選択の状態遷移。セル走査・
//! 入力注入・目的地生成・ログ出力の本体は名前付きシーム
//! `scan_pass` として明示する (原典では巨大な走査ループ)。

/// バッチテストの永続状態。
#[derive(Clone, Debug, Default)]
pub struct BatchTestState {
    /// 保留フラグ (モード 4/5/9 と 6/7 で立つ)
    pub flag_pending: bool,
    /// 保存されたモード
    pub stored_mode: i32,
    /// 稼働中フラグ
    pub active: bool,
    /// 対象リージョン (無し = None)
    pub region: Option<u64>,
    /// 現在のワールドリスト位置
    pub world_node: Option<usize>,
    /// ワールド再走査フラグ
    pub world_dirty: bool,
    /// ワールド総数 (0 = 未取得)
    pub world_count: u32,
    /// ワールド走査添字
    pub world_index: u32,
}

/// バッチテストのシーム群。
pub struct BatchTestSeams<'a> {
    /// カテゴリ設定 (モード 6/7 のとき)
    pub set_category: &'a mut dyn FnMut(),
    /// 稼働状態の外部通知
    pub batch_active: &'a mut dyn FnMut(bool),
    /// ワールド取得前の初期化 (保留フラグが無いとき)
    pub pre_world_init: &'a mut dyn FnMut(&mut BatchTestState),
    /// ワールド総数の再取得 (world_count を設定する)
    pub refresh_count: &'a mut dyn FnMut(&mut BatchTestState),
    /// セル走査パス本体 (world_index / world_node / world_dirty を進める)
    pub scan_pass: &'a mut dyn FnMut(&mut BatchTestState, i32),
}

/// モードを設定する。4/5/9 は保留フラグを立て、6/7 は 5 を引いて
/// カテゴリ設定を呼ぶ。第 2 段スイッチで -1 は停止、0 は無操作、
/// それ以外は稼働化してモード別のワールド選択を行う。その後、
/// 走査ループ骨格 (モード 9 は再実行、走査添字が総数へ達したら
/// 停止) を回す。
pub fn batch_test_set_mode(
    state: &mut BatchTestState,
    mode_in: i32,
    worlds: &[u64],
    current_world: u64,
    seams: &mut BatchTestSeams,
) {
    let mut mode = mode_in;
    if mode == 4 || mode == 5 || mode == 9 {
        state.flag_pending = true;
    }
    match mode {
        6 | 7 => {
            mode -= 5;
            state.flag_pending = true;
            (seams.set_category)();
        }
        _ => {}
    }
    match mode {
        -1 => {
            state.active = false;
            (seams.batch_active)(false);
            state.region = None;
        }
        0 => {}
        _ => {
            state.stored_mode = mode;
            state.active = true;
            (seams.batch_active)(true);
            if !state.flag_pending {
                (seams.pre_world_init)(state);
                state.flag_pending = true;
            }
            if (mode == 1 || mode == 4 || mode == 5 || mode == 9)
                && state.world_node.is_none()
                && state.world_count == 0
            {
                state.world_node = if worlds.is_empty() { None } else { Some(0) };
                state.world_dirty = true;
                (seams.refresh_count)(state);
                state.world_index = 0;
            } else if mode == 3 {
                if state.world_node.is_none()
                    || worlds[state.world_node.unwrap()] != current_world
                {
                    state.world_node = if worlds.is_empty() { None } else { Some(0) };
                    while let Some(idx) = state.world_node {
                        if worlds[idx] == current_world {
                            break;
                        }
                        state.world_node = if idx + 1 < worlds.len() {
                            Some(idx + 1)
                        } else {
                            None
                        };
                    }
                }
                if state.world_node.is_some() {
                    state.world_dirty = true;
                    (seams.refresh_count)(state);
                    state.world_index = 0;
                }
            } else if mode == 2 {
                if state.world_node.is_some() {
                    state.world_node = None;
                    state.world_dirty = false;
                }
                if state.world_count == 0 {
                    (seams.refresh_count)(state);
                    state.world_index = 0;
                }
            }
        }
    }
    let mut again = true;
    while again {
        again = false;
        if state.active {
            if mode == 9 {
                again = true;
            }
            (seams.scan_pass)(state, mode);
            if state.world_index >= state.world_count {
                state.world_count = 0;
                state.active = false;
                (seams.batch_active)(false);
                state.region = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(mode: i32) -> (BatchTestState, Vec<bool>) {
        let mut state = BatchTestState::default();
        let mut actives: Vec<bool> = Vec::new();
        let mut seams = BatchTestSeams {
            set_category: &mut || {},
            batch_active: &mut |on| actives.push(on),
            pre_world_init: &mut |_| {},
            refresh_count: &mut |s| s.world_count = 2,
            scan_pass: &mut |s, _| s.world_index = s.world_count,
        };
        batch_test_set_mode(&mut state, mode, &[10, 20], 20, &mut seams);
        (state, actives)
    }

    #[test]
    fn mode_stop_and_start() {
        let (state, actives) = run(-1);
        assert!(!state.active);
        assert_eq!(actives, vec![false]);
        let (state, _) = run(1);
        // scan completes -> deactivated at loop end
        assert!(!state.active);
        assert_eq!(state.world_node, Some(0));
        assert_eq!(state.stored_mode, 1);
    }

    #[test]
    fn mode3_seeks_current_world() {
        let (state, _) = run(3);
        assert_eq!(state.world_node, Some(1));
    }

    #[test]
    fn mode6_becomes_mode1_with_pending() {
        let (state, _) = run(6);
        assert_eq!(state.stored_mode, 1);
        assert!(state.flag_pending);
    }
}
