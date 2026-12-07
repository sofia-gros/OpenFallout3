//! ステージング領域の生成・破棄手順の記録群。
//!
//! 参照カウンタ付きオブジェクトの生成と破棄、所有者の解放、
//! 仮想表差し替え型の後片付けなどを、手順要素の記録として記述する。

/// 参照カウンタ付きオブジェクトの生成手順の記録。
/// 手順は正典どおりの順序: 基底の仮想表を設定 → 参照数 0 →
/// 大域カウンタ加算 → 派生の仮想表へ差し替え → 部材の構築。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefCountedConstructRecord {
    /// 基底の仮想表を設定したか。
    pub vtable_base_set: bool,
    /// 参照数を 0 にしたか。
    pub ref_count_zeroed: bool,
    /// 大域カウンタ操作。
    pub counter_op: Option<GlobalCounterOp>,
    /// 派生の仮想表へ差し替えたか。
    pub vtable_derived_set: bool,
    /// 部材を構築したか。
    pub member_constructed: bool,
}

/// 参照カウンタ付きオブジェクトの生成手順。
pub fn construct_refcounted_record() -> RefCountedConstructRecord {
    RefCountedConstructRecord {
        vtable_base_set: true,
        ref_count_zeroed: true,
        counter_op: Some(GlobalCounterOp::Increment),
        vtable_derived_set: true,
        member_constructed: true,
    }
}

/// 参照カウンタ付きオブジェクトの生成・破棄で増減する大域カウンタ操作。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlobalCounterOp {
    /// 生成時の加算。
    Increment,
    /// 破棄時の減算。
    Decrement,
}

/// 破棄手順の記録。手順は正典どおりの順序: 派生の仮想表を設定 →
/// 保存ポインタがあれば解放 → 保存ポインタを 0 に → 部材の破棄 →
/// 基底の仮想表へ戻す → 大域カウンタを減らす。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanupRecord {
    /// 派生の仮想表を設定したか。
    pub vtable_derived_set: bool,
    /// 保存ポインタがあったか。
    pub had_saved_pointer: bool,
    /// 保存ポインタを解放したか（あった場合のみ）。
    pub saved_pointer_freed: bool,
    /// 保存ポインタを 0 にしたか。
    pub saved_pointer_cleared: bool,
    /// 部材を破棄したか。
    pub member_torn_down: bool,
    /// 基底の仮想表へ戻したか。
    pub vtable_base_set: bool,
    /// 大域カウンタ操作。
    pub counter_op: Option<GlobalCounterOp>,
}

/// 保存ポインタ付き破棄の中核手順。
pub fn cleanup_record(had_saved_pointer: bool) -> CleanupRecord {
    CleanupRecord {
        vtable_derived_set: true,
        had_saved_pointer,
        saved_pointer_freed: had_saved_pointer,
        saved_pointer_cleared: true,
        member_torn_down: true,
        vtable_base_set: true,
        counter_op: Some(GlobalCounterOp::Decrement),
    }
}

/// 所有者の解放手順の記録。手順は正典どおりの順序: 仮想表を設定 →
/// 一覧があれば解放 → 共有相手があればその後片付けと解放 →
/// 末尾の解放 → 基底の後片付け。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerReleaseRecord {
    /// 仮想表を設定したか。
    pub table_set: bool,
    /// 一覧があったか。
    pub had_list: bool,
    /// 一覧を解放したか（あった場合のみ）。
    pub list_freed: bool,
    /// 共有相手があったか。
    pub had_owned: bool,
    /// 共有相手の後片付けを行ったか（あった場合のみ）。
    pub owned_torn_down: bool,
    /// 共有相手を解放したか（あった場合のみ）。
    pub owned_freed: bool,
    /// 末尾を解放したか。
    pub tail_freed: bool,
    /// 基底の後片付けを行ったか。
    pub base_cleanup_called: bool,
}

/// 所有者の解放手順。
pub fn owner_release_record(had_list: bool, had_owned: bool) -> OwnerReleaseRecord {
    OwnerReleaseRecord {
        table_set: true,
        had_list,
        list_freed: had_list,
        had_owned,
        owned_torn_down: had_owned,
        owned_freed: had_owned,
        tail_freed: true,
        base_cleanup_called: true,
    }
}

/// 仮想表を差し替えてから基底の破棄を行うデストラクタの記録。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DtorSwapRecord {
    /// 仮想表を差し替えたか。
    pub vtable_assigned: bool,
    /// 基底の破棄を行ったか。
    pub base_dtor_called: bool,
}

/// 仮想表差し替え型デストラクタの手順。
pub fn dtor_swap_record() -> DtorSwapRecord {
    DtorSwapRecord { vtable_assigned: true, base_dtor_called: true }
}

/// 後片付けオブジェクトの記録。仮想表の差し替えの後に基底処理を行う。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CleanupObjectRecord {
    /// 仮想表を差し替えたか。
    pub table_assigned: bool,
    /// 基底の後片付けを行ったか。
    pub base_cleanup_called: bool,
}

/// 後片付けオブジェクトの手順。
pub fn cleanup_object_record() -> CleanupObjectRecord {
    CleanupObjectRecord { table_assigned: true, base_cleanup_called: true }
}

/// 2 つの短整数フィールドを 0 で初期化する新規生成の記録。
/// 確保と基底構築（シーム）の後に 2 フィールドを 0 にする。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoWordInit {
    /// 第 1 の短整数（常に 0）。
    pub first_word: u16,
    /// 第 2 の短整数（常に 0）。
    pub second_word: u16,
}

/// 2 短整数保持体の新規生成。
pub fn new_two_word_init() -> TwoWordInit {
    TwoWordInit { first_word: 0, second_word: 0 }
}
