//! 水ターゲットのクリアと水システムの破棄。正典根拠:
//! vv-117/canon/00494020.txt, 00496ad0.txt。

/// クリア対象 (フラグを持つ)。
pub struct ClearTarget {
    /// フラグ。
    pub flags: u32,
}

impl ClearTarget {
    /// ビットを落とす。
    pub fn clear(&mut self, bit: u32) {
        self.flags &= !bit;
    }
}

/// クリア処理の全体状態 (正典のグローバル群)。
pub struct ClearState {
    /// 先に 1 が立つフラグ A。
    pub flag_a: u8,
    /// 再入ガード。
    pub guard: u8,
    /// ターゲット全体が存在するか。
    pub has_targets: bool,
    /// グループ列 (各グループはターゲット列)。
    pub groups: Vec<Vec<ClearTarget>>,
}

/// 正典 00494020: 全水ターゲットのクリア。まずフラグ A へ 1 を書く。
/// ガードが立っているかターゲット全体が無ければ false。そうで
/// なければガードを立て、全グループの全ターゲットへ Clear(1) を
/// 適用して true を返す。
pub fn clear_all_water_targets(state: &mut ClearState) -> bool {
    state.flag_a = 1;
    if state.guard != 0 || !state.has_targets {
        return false;
    }
    state.guard = 1;
    for group in state.groups.iter_mut() {
        for target in group.iter_mut() {
            target.clear(1);
        }
    }
    true
}

/// 解放可能なグローバルオブジェクト。
pub struct GlobalObject {
    /// 解放回数。
    pub release_calls: u32,
}

/// 破棄対象の全体状態 (正典のグローバル群とメンバー)。
pub struct WaterCleanupState {
    /// 解放関数 (対象行 00495b90) の呼び出し記録。
    pub release_fn_calls: Vec<(i32, i32)>,
    /// グローバルオブジェクト 5 件 (正典の順序)。
    pub globals: [Option<GlobalObject>; 5],
    /// グローバルリスト 4 件のクリア記録 (正典の順序で添字を記録)。
    pub list_clears: Vec<usize>,
    /// グローバル文字列オブジェクトがあるか。
    pub string_obj: bool,
    /// 文字列の参照カウント減算が行われたか。
    pub string_ref_decremented: bool,
}

/// 正典 00496ad0: 水システムのデストラクタ。解放関数を (1, 1) で
/// 呼び、5 件のグローバルを順に解放して null にし (非 null のもの
/// だけ解放)、4 件のグローバルリストを順にクリアし、グローバル
/// 文字列オブジェクトを delete して null にする (文字列の破棄で
/// 参照カウント減算が伴う)。
pub fn water_system_destroy(state: &mut WaterCleanupState) {
    state.release_fn_calls.push((1, 1));
    for g in state.globals.iter_mut() {
        if let Some(obj) = g.as_mut() {
            obj.release_calls += 1;
        }
        *g = None;
    }
    for i in 0..4 {
        state.list_clears.push(i);
    }
    if state.string_obj {
        state.string_ref_decremented = true;
        state.string_obj = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_targets_guard_and_bits() {
        let mut st = ClearState {
            flag_a: 0,
            guard: 0,
            has_targets: true,
            groups: vec![vec![ClearTarget { flags: 0b111 }, ClearTarget { flags: 0b101 }]],
        };
        assert!(clear_all_water_targets(&mut st));
        assert_eq!(st.flag_a, 1);
        assert_eq!(st.guard, 1);
        assert_eq!(st.groups[0][0].flags, 0b110);
        assert_eq!(st.groups[0][1].flags, 0b100);
        // 2 回目はガードで false
        assert!(!clear_all_water_targets(&mut st));
    }

    #[test]
    fn destroy_sequence() {
        let mut st = WaterCleanupState {
            release_fn_calls: vec![],
            globals: [
                Some(GlobalObject { release_calls: 0 }),
                None,
                Some(GlobalObject { release_calls: 0 }),
                None,
                Some(GlobalObject { release_calls: 0 }),
            ],
            list_clears: vec![],
            string_obj: true,
            string_ref_decremented: false,
        };
        water_system_destroy(&mut st);
        assert_eq!(st.release_fn_calls, vec![(1, 1)]);
        assert!(st.globals.iter().all(|g| g.is_none()));
        assert_eq!(st.list_clears, vec![0, 1, 2, 3]);
        assert!(!st.string_obj);
        assert!(st.string_ref_decremented);
    }
}
