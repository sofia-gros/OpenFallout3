//! vtable レイアウトの基盤モデル (波D1)。
//!
//! クラスごとの確定レイアウトを定数表として保持し、仮想呼び出しの対象を
//! 「オブジェクトの vtable ワード → クラスのレイアウト → スロット番号」の
//! 順序で確定する。レイアウトは二進データの実読みと RTTI 情報からのみ
//! 確定したものだけを収録し、確定できないスロットは含めない。
//! 根拠の詳細は VTABLE-MODEL.md を参照。
//!
//! モデル要約 (VTABLE-MODEL.md): クラスごとの確定レイアウトを
//! `VtableLayout { address, rtti_name, slots }` の定数表として保持し、
//! ディスパッチは `slot_target` (スロット番号) と `byte_offset_target`
//! (バイトオフセット) の2関数に集約する。レイアウト確定はコンストラクタ／
//! デストラクタの vtable ワード書き込み → RTTI Complete Object Locator →
//! 型名 → スロット列の実読みの順で行い、バイナリ実バイトを台帳より優先する。
//! 本体未移植のスロットは named seam として残し、アドレス未確定のスロットは
//! 表に含めない。
//! 参照: `openfallout3/step2-scratch-reatk-d1/VTABLE-MODEL.md`
//! (ワークスペース相対パス。モデル文書は scratch 側にプロジェクト記録として保持)


/// クラス 1 件分の確定済み vtable レイアウト。
#[derive(Debug, PartialEq)]
pub struct VtableLayout {
    /// vtable 自体のアドレス。
    pub address: usize,
    /// RTTI 型記述子から読んだクラス名 (装飾名)。
    pub rtti_name: &'static str,
    /// スロット番号順の関数アドレス列。長さが確定スロット数。
    pub slots: &'static [usize],
}

/// スロット番号で対象関数アドレスを確定する。範囲外は None。
pub fn slot_target(layout: &VtableLayout, slot: usize) -> Option<usize> {
    layout.slots.get(slot).copied()
}

/// バイトオフセットで対象関数アドレスを確定する。
/// 4 で割り切れないオフセットは None (スロット境界に一致しない)。
pub fn byte_offset_target(layout: &VtableLayout, byte_offset: usize) -> Option<usize> {
    if byte_offset % 4 != 0 {
        return None;
    }
    slot_target(layout, byte_offset / 4)
}

/// オブジェクト先頭の vtable ワードを持つヘッダ (既存の着地流儀に合わせる)。
#[derive(Debug, Clone, Copy, Default)]
pub struct ObjectHeader {
    /// 現在の vtable アドレス。構築・破棄の過程で書き換わる。
    pub vtable: usize,
}

// ---- AI タスクデータ 6 クラス (基底共有の兄弟クラス群) ----
// 各 7 スロット。スロット 1〜3 は全クラス共通 (基底側の関数)、
// スロット 0 はクラスごとの破棄関数、スロット 4〜6 はクラス固有。
// 各 vtable の直後ワードは次クラスの RTTI 参照ワードであり、
// スロットではない (7 スロットであることの直接証拠)。

/// 検出タスクデータのレイアウト。
pub const DETECTION_TASK_DATA: VtableLayout = VtableLayout {
    address: 0x00e1_38cc,
    rtti_name: ".?AVDetectionTaskData@@",
    slots: &[0x0072_5f20, 0x0052_a5e0, 0x0072_4d00, 0x00c2_4b70, 0x0072_5120, 0x0072_5180, 0x0072_5150],
};

/// アニメーションタスクデータのレイアウト。
pub const ANIMATION_TASK_DATA: VtableLayout = VtableLayout {
    address: 0x00e1_38ec,
    rtti_name: ".?AVAnimationTaskData@@",
    slots: &[0x0072_5f60, 0x0052_a5e0, 0x0072_4d00, 0x00c2_4b70, 0x0072_5480, 0x0072_4e50, 0x0072_54a0],
};

/// パッケージ更新タスクデータのレイアウト。
pub const PACKAGE_UPDATE_TASK_DATA: VtableLayout = VtableLayout {
    address: 0x00e1_390c,
    rtti_name: ".?AVPackageUpdateTaskData@@",
    slots: &[0x0072_5fa0, 0x0052_a5e0, 0x0072_4d00, 0x00c2_4b70, 0x0072_54f0, 0x0072_6210, 0x0072_5520],
};

/// アクター更新タスクデータのレイアウト。
pub const ACTOR_UPDATE_TASK_DATA: VtableLayout = VtableLayout {
    address: 0x00e1_392c,
    rtti_name: ".?AVActorUpdateTaskData@@",
    slots: &[0x0072_5fe0, 0x0052_a5e0, 0x0072_4d00, 0x00c2_4b70, 0x0072_54c0, 0x0072_4e90, 0x0072_54e0],
};

/// 移動タスクデータのレイアウト。
pub const MOVEMENT_TASK_DATA: VtableLayout = VtableLayout {
    address: 0x00e1_394c,
    rtti_name: ".?AVMovementTaskData@@",
    slots: &[0x0072_6020, 0x0052_a5e0, 0x0072_4d00, 0x00c2_4b70, 0x0072_55a0, 0x0072_4f10, 0x0072_55c0],
};

/// アクタースクリプトタスクデータのレイアウト。
pub const ACTORS_SCRIPT_TASK_DATA: VtableLayout = VtableLayout {
    address: 0x00e1_396c,
    rtti_name: ".?AVActorsScriptTaskData@@",
    slots: &[0x0072_6060, 0x0052_a5e0, 0x0072_4d00, 0x00c2_4b70, 0x0072_5550, 0x0072_4ed0, 0x0072_5580],
};

/// 6 クラス全てのレイアウト (アドレス昇順)。
pub const TASK_DATA_LAYOUTS: [&VtableLayout; 6] = [
    &DETECTION_TASK_DATA,
    &ANIMATION_TASK_DATA,
    &PACKAGE_UPDATE_TASK_DATA,
    &ACTOR_UPDATE_TASK_DATA,
    &MOVEMENT_TASK_DATA,
    &ACTORS_SCRIPT_TASK_DATA,
];

/// vtable ワードの値からレイアウトを引く。未確定の vtable は None。
pub fn layout_for_vtable_word(word: usize) -> Option<&'static VtableLayout> {
    TASK_DATA_LAYOUTS.iter().copied().find(|l| l.address == word)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 期待値はバイナリ実読み (vtables_raw.json) から実装前に固定した。
    #[test]
    fn every_layout_has_seven_slots() {
        for l in TASK_DATA_LAYOUTS {
            assert_eq!(l.slots.len(), 7, "{}", l.rtti_name);
        }
    }

    #[test]
    fn slot_zero_is_class_specific_and_slots_one_to_three_are_shared() {
        let first = TASK_DATA_LAYOUTS[0];
        for l in &TASK_DATA_LAYOUTS[1..] {
            assert_ne!(l.slots[0], first.slots[0]);
            assert_eq!(l.slots[1..4], first.slots[1..4]);
        }
    }

    #[test]
    fn slot_seven_is_out_of_range() {
        // スロット 7 の位置にあるワードは次クラスの RTTI 参照であり対象ではない。
        for l in TASK_DATA_LAYOUTS {
            assert_eq!(slot_target(l, 7), None);
        }
    }

    #[test]
    fn byte_offset_dispatch_matches_slot_dispatch() {
        assert_eq!(byte_offset_target(&PACKAGE_UPDATE_TASK_DATA, 24), Some(0x0072_5520));
        assert_eq!(byte_offset_target(&PACKAGE_UPDATE_TASK_DATA, 26), None);
        assert_eq!(byte_offset_target(&PACKAGE_UPDATE_TASK_DATA, 28), None);
    }

    #[test]
    fn layout_lookup_by_vtable_word() {
        let l = layout_for_vtable_word(0x00e1_396c).expect("known vtable");
        assert_eq!(l.rtti_name, ".?AVActorsScriptTaskData@@");
        assert!(layout_for_vtable_word(0x00e1_398c).is_none());
    }
}
