//! GSK フィルタ付きエージェントの下書き: 後片付け順序、識別子による除去、
//! 候補追加、スロット消去、仮想テーブル初期化、受信処理の組立て、
//! エージェント生成分岐、ディスパッチャ登録。

/// 後片付けの順序: 全エントリ解放（シーム）の後に自分の破棄（フラグ 1）。
pub fn cleanup_order() -> [&'static str; 2] {
    ["release_all_entries", "destroy_self_1"]
}

/// 識別子による除去: 先頭から件数分、8バイト間隔のエントリ列を走査し、
/// 識別子が一致した位置で除去（シーム）を呼んで即座に戻る。
/// 戻り値は除去した位置、無ければ None。
pub fn remove_entry_by_id(ids: &[u16], id: u16, mut remove_at: impl FnMut(usize)) -> Option<usize> {
    for (i, &v) in ids.iter().enumerate() {
        if v == id {
            remove_at(i);
            return Some(i);
        }
    }
    None
}

/// 空きスロットの値。
pub const EMPTY_POTENTIAL: u16 = 0xffff;

/// 候補追加: 先頭から探して、値が空きマーカーのスロットへ値を入れ戻る。
/// 空きが無ければ何もしない。戻り値は入れた位置。
pub fn add_potential(slots: &mut [u16], value: u16) -> Option<usize> {
    for (i, s) in slots.iter_mut().enumerate() {
        if *s == EMPTY_POTENTIAL {
            *s = value;
            return Some(i);
        }
    }
    None
}

/// スロット表現: (所有者オフセット, バイト0, バイト1)。
pub type Slot = (i16, u8, u8);

/// 識別子によるスロット消去: 所有者オフセットが一致したスロットの
/// 2バイトを 0 にして戻る。戻り値は消去した位置。
pub fn clear_slot_by_id(slots: &mut [Slot], id: i16) -> Option<usize> {
    for (i, s) in slots.iter_mut().enumerate() {
        if s.0 == id {
            s.1 = 0;
            s.2 = 0;
            return Some(i);
        }
    }
    None
}

/// 仮想テーブルの内容: 4つの関数スロット名と2つのゼロバイト。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentVtable {
    /// スロット0: エージェント生成
    pub slot0: &'static str,
    /// スロット1: 最近接判定
    pub slot1: &'static str,
    /// スロット2: 侵入取得
    pub slot2: &'static str,
    /// スロット3: 線形キャスト
    pub slot3: &'static str,
    /// バイト0（0）
    pub b0: u8,
    /// バイト1（0）
    pub b1: u8,
}

/// 仮想テーブル初期化: 4スロットを順に設定し、2バイトを 0 にする。
pub fn init_agent_vtable() -> AgentVtable {
    AgentVtable {
        slot0: "create_agent",
        slot1: "test_gsk",
        slot2: "get_penetrations",
        slot3: "linear_cast",
        b0: 0,
        b1: 0,
    }
}

/// エージェント生成分岐の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentCreation {
    /// 確保サイズ（バイト）
    pub alloc_size: usize,
    /// 詳細初期化かどうか（真なら拡張生成、偽なら基底生成で第3引数 0）
    pub detailed_init: bool,
}

/// エージェント生成の中核: 第4引数が真なら 0x80 バイト確保＋詳細初期化、
/// 偽なら 0x30 バイト確保＋基底初期化（第3引数は 0）。
pub fn create_agent_plan(flag: i32) -> AgentCreation {
    if flag != 0 {
        AgentCreation { alloc_size: 0x80, detailed_init: true }
    } else {
        AgentCreation { alloc_size: 0x30, detailed_init: false }
    }
}

/// ディスパッチャ登録: 仮想テーブルを初期化してから、
/// 形状種別ペア (0x12, 0x12) で登録する。
pub fn registration_pair() -> (u32, u32) {
    (0x12, 0x12)
}

/// 受信処理の組立て順序（部分着地）: タスク記録へ
/// (対象A, 対象B, 自分のスカラー, 対象C) を順に置き、相対変換（シーム）を
/// 計算してから処理本体（シーム）へ渡す、という中核の順序を返す。
/// 実際の変換・処理は名前つきシームとして後段で接続する。
pub fn receive_task_field_order() -> [&'static str; 4] {
    ["body_a", "body_b", "own_scalar", "body_c"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_by_id() {
        let mut removed = Vec::new();
        let r = remove_entry_by_id(&[5, 9, 9, 2], 9, |i| removed.push(i));
        assert_eq!(r, Some(1));
        assert_eq!(removed, [1]);
        assert_eq!(remove_entry_by_id(&[5], 9, |_| panic!("呼ばれない")), None);
    }

    #[test]
    fn potentials_and_slots() {
        let mut slots = [1, 0xffff, 0xffff];
        assert_eq!(add_potential(&mut slots, 77), Some(1));
        assert_eq!(slots, [1, 77, 0xffff]);
        let mut full = [1, 2];
        assert_eq!(add_potential(&mut full, 3), None);
        let mut s = [(3i16, 9u8, 8u8), (4, 7, 6)];
        assert_eq!(clear_slot_by_id(&mut s, 4), Some(1));
        assert_eq!(s[1], (4, 0, 0));
        assert_eq!(clear_slot_by_id(&mut s, 99), None);
    }

    #[test]
    fn vtable_and_creation() {
        let vt = init_agent_vtable();
        assert_eq!(vt.slot0, "create_agent");
        assert_eq!(vt.slot1, "test_gsk");
        assert_eq!((vt.b0, vt.b1), (0, 0));
        assert_eq!(create_agent_plan(1), AgentCreation { alloc_size: 0x80, detailed_init: true });
        assert_eq!(create_agent_plan(0), AgentCreation { alloc_size: 0x30, detailed_init: false });
        assert_eq!(registration_pair(), (0x12, 0x12));
        assert_eq!(cleanup_order(), ["release_all_entries", "destroy_self_1"]);
    }
}
