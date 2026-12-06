//! B106: アクターセーブの読み込みと後処理 (台帳 G018)。
//! 読み込みは (オフセット, サイズ) の列として再現し、値は
//! リーダシームから受ける。テストの期待値はトレースから先に決めた。

/// 読み込みシーム。
pub trait LoadIo {
    /// フィールド読み込み。戻り値は読み取った値 (最大 4 バイト)。
    fn read_field(&mut self, size: u32) -> u32;
    /// 参照読み込み (原典 FUN_006e06d0)。解決済み ID を返す。
    fn read_ref(&mut self) -> u32;
    /// バッファバージョン。
    fn buffer_version(&self) -> u32;
    /// 変更フラグ (原典 HasChange)。
    fn has_change(&self, flag: u32) -> bool;
    /// 件数読み込み (原典 FUN_006e08a0)。
    fn read_count(&mut self) -> u32;
}

/// VA 00709a40 の読み込み列 (基本部)。
/// 戻り値は読み込み順の (オフセット, サイズ) 列。
pub fn actor_load_sequence(buffer_version: u32) -> Vec<(usize, u32)> {
    let mut seq: Vec<(usize, u32)> = vec![
        (0x108, 4), (0x118, 1), (0x119, 1), (0xb4, 1), (0xbc, 1), (0xc0, 4),
        (0x75, 1), (0x104, 4), (0x10c, 1), (0x11a, 1), (0x139, 1), (0x13a, 1),
        (0x140, 1), (0x141, 1), (0x144, 4), (0x148, 4), (0x14c, 4), (0x168, 1),
        (0x169, 1), (0x181, 1), (0x194, 4), (0x198, 4), (0xe4, 1), (0xe5, 1),
    ];
    if buffer_version >= 8 {
        seq.push((0x1a0, 4)); // iCriticalStage (配置はモデルの末尾領域)
    }
    if buffer_version >= 9 {
        seq.extend([(0x128, 1), (0x12c, 4), (0x138, 1), (0x130, 4), (0x134, 4)]);
    }
    if buffer_version >= 13 {
        seq.push((0x114, 4));
    }
    seq
}

/// VA 00709a40 本体 (部分着地): 基本列を読み、時刻フィールドを
/// 現在時刻との差へ変換し、変更フラグ分岐を処理する。
/// life_state は基本読み込み (シーム) の前後で保存・復元される。
pub struct ActorLoadState {
    pub life_state: i32,
    pub critical_stage: i32,
    pub time108: f32,
}

pub fn actor_load(
    io: &mut dyn LoadIo,
    state: &mut ActorLoadState,
    now: f32,
    base_load: &mut dyn FnMut(&mut ActorLoadState),
    ops: &mut Vec<&'static str>,
) {
    let old_state = state.life_state;
    base_load(state);
    state.life_state = old_state;
    ops.push("clear_process_flags");
    let seq = actor_load_sequence(io.buffer_version());
    for (off, size) in &seq {
        let v = io.read_field(*size);
        if *off == 0x108 {
            state.time108 = now - f32::from_bits(v);
        }
        if *off == 0x1a0 {
            state.critical_stage = v as i32;
        }
    }
    let _ = io.read_ref();
    let _ = io.read_ref();
    if io.has_change(10) {
        let v = io.read_field(1);
        state.life_state = v as i32;
    }
    if io.has_change(19) {
        let count = io.read_count();
        for _ in 0..count {
            let _ = io.read_ref();
            let _ = io.read_field(4);
            ops.push("add_modifier");
        }
    }
    if io.has_change(23) {
        ops.push("load_modifiers_a");
    }
    if io.has_change(22) {
        ops.push("load_modifiers_b");
    }
    ops.push("mover_load");
    // 死亡しておらず critical_stage が残っていれば 0 に戻す。
    if state.life_state != 2 && state.critical_stage != 0 {
        state.critical_stage = 0;
    }
}

/// VA 0070f4c0 の読み込み列 (バージョンゲート部)。
/// 戻り値は (必要バージョン, オフセット, サイズ) の列。
pub fn actor_load2_sequence() -> Vec<(u32, usize, u32)> {
    vec![
        (0, 0x108, 4), (0, 0x118, 1), (0, 0x119, 1), (0x25, 0xb4, 1),
        (0x32, 0xb8, 4), (0x3c, 0x13c, 4), (0x45, 0xbc, 1), (0x61, 0x68, 4),
        (0x65, 0xc0, 4), (0x71, 0x11a, 1), (0x71, 0x140, 1), (0x71, 0x14c, 4),
        (0x71, 0x6c, 4), (0x73, 0x168, 1), (0x7b, 0x10c, 1),
    ]
}

/// VA 0070fd50 のリスト要素。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolveItem {
    /// 解決前の ID。
    pub id: u32,
    /// 解決後の ID (None は解決失敗 = 除去対象)。
    pub resolved: Option<u32>,
}

/// VA 0070fd50 のリスト後処理: 解決に失敗した要素を除去する。
/// 原典は sentinel リストの先頭除去で「次の要素を先頭へ写す」
/// 挙動をするが、観測できる結果は「失敗要素が消え、順序が保たれる」
/// ことと等価なため、本モデルでは順序保持の除去として表す。
/// 除去された要素は deleted シームへ順に渡される。
pub fn resolve_list(items: &[ResolveItem], deleted: &mut dyn FnMut(u32)) -> Vec<ResolveItem> {
    let mut out = Vec::new();
    for item in items {
        match item.resolved {
            Some(new_id) => out.push(ResolveItem { id: new_id, resolved: Some(new_id) }),
            None => deleted(item.id),
        }
    }
    out
}

/// VA 0070fb50: クリア処理の骨格 (部分着地)。
/// フラグ 0x80000 でリスト解放、ビット 23 で修飾子クリアを行い、
/// save_load フラグが無い場合は 3D 停止と状態リセットを行う。
pub fn actor_clear(
    flags: u32,
    save_load_active: bool,
    is_player: bool,
    ops: &mut Vec<&'static str>,
    state: &mut ActorClearState,
) {
    if !save_load_active {
        ops.push(if is_player { "stop_3d_player" } else { "stop_3d" });
        ops.push("delete_f84");
    }
    ops.push("base_clear");
    if flags & 0x80000 != 0 {
        ops.push("free_list_f0");
    }
    if flags & (1 << 23) != 0 {
        ops.push("clear_modifiers");
    }
    if !save_load_active {
        ops.push("reset_process");
        ops.push("clear_7233c0");
        state.fbc = false;
        state.f110 = 0;
        state.f150 = true;
        state.f168 = false;
        state.f140 = false;
        state.f10c = false;
    }
}

/// VA 0070fb50 でリセットされる状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct ActorClearState {
    pub fbc: bool,
    pub f110: u32,
    pub f150: bool,
    pub f168: bool,
    pub f140: bool,
    pub f10c: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_sequence_version_gates() {
        // トレースの基本読みは 24 件 (0x108..0x0e5)。
        assert_eq!(actor_load_sequence(0).len(), 24);
        assert_eq!(actor_load_sequence(8).len(), 25);
        assert_eq!(actor_load_sequence(9).len(), 30);
        assert_eq!(actor_load_sequence(13).len(), 31);
        let seq = actor_load_sequence(0);
        assert_eq!(seq[0], (0x108, 4));
        assert_eq!(seq[1], (0x118, 1));
    }

    struct RecLoad {
        version: u32,
        changes: Vec<u32>,
        reads: Vec<u32>,
        count: u32,
    }
    impl LoadIo for RecLoad {
        fn read_field(&mut self, size: u32) -> u32 {
            self.reads.push(size);
            0
        }
        fn read_ref(&mut self) -> u32 {
            0
        }
        fn buffer_version(&self) -> u32 {
            self.version
        }
        fn has_change(&self, flag: u32) -> bool {
            self.changes.contains(&flag)
        }
        fn read_count(&mut self) -> u32 {
            self.count
        }
    }

    #[test]
    fn load_restores_life_state_and_clears_critical() {
        let mut io = RecLoad { version: 8, changes: vec![], reads: vec![], count: 0 };
        let mut st = ActorLoadState { life_state: 5, critical_stage: 0, time108: 0.0 };
        let mut ops = vec![];
        actor_load(&mut io, &mut st, 100.0, &mut |s| {
            s.life_state = 9;
            s.critical_stage = 3;
        }, &mut ops);
        // 基本読み込みで書き換わった life_state は復元される。
        assert_eq!(st.life_state, 5);
        // 死亡状態 (2) でないので critical_stage は 0 へ。
        assert_eq!(st.critical_stage, 0);
        assert_eq!(ops[0], "clear_process_flags");
    }

    #[test]
    fn load_change19_adds_modifiers() {
        let mut io = RecLoad { version: 0, changes: vec![19], reads: vec![], count: 3 };
        let mut st = ActorLoadState { life_state: 0, critical_stage: 0, time108: 0.0 };
        let mut ops = vec![];
        actor_load(&mut io, &mut st, 0.0, &mut |_| {}, &mut ops);
        assert_eq!(ops.iter().filter(|o| **o == "add_modifier").count(), 3);
    }

    #[test]
    fn resolve_list_removes_failures_in_order() {
        let items = [
            ResolveItem { id: 1, resolved: Some(11) },
            ResolveItem { id: 2, resolved: None },
            ResolveItem { id: 3, resolved: Some(33) },
            ResolveItem { id: 4, resolved: None },
        ];
        let mut deleted = vec![];
        let out = resolve_list(&items, &mut |id| deleted.push(id));
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].id, 11);
        assert_eq!(out[1].id, 33);
        assert_eq!(deleted, vec![2, 4]);
    }

    #[test]
    fn clear_paths() {
        let mut ops = vec![];
        let mut st = ActorClearState { fbc: true, f110: 9, f150: false, f168: true, f140: true, f10c: true };
        actor_clear(0x80000 | (1 << 23), false, false, &mut ops, &mut st);
        assert_eq!(ops, vec!["stop_3d", "delete_f84", "base_clear", "free_list_f0", "clear_modifiers", "reset_process", "clear_7233c0"]);
        assert!(!st.fbc && st.f150 && !st.f168);
        let mut ops2 = vec![];
        actor_clear(0, true, false, &mut ops2, &mut st);
        assert_eq!(ops2, vec!["base_clear"]);
    }

    #[test]
    fn load2_sequence_gates() {
        let seq = actor_load2_sequence();
        assert_eq!(seq.len(), 15);
        assert_eq!(seq[3], (0x25, 0xb4, 1));
        assert_eq!(seq[13], (0x73, 0x168, 1));
    }
}
