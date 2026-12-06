//! B091 バンドル下書き（Gamebryo 系ランタイム補助関数群）。
//! 各関数は台帳トレースの計算順序・分岐・定数に一致させ、未モデル化の
//! 呼び出し先や値は名前つきシーム（クロージャ引数・定数引数）として分離する。


/// 参照カウント対象のモデル。dec/inc と削除通知回数を保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefObjCore {
    /// 現在の参照カウント。
    pub ref_count: i32,
    /// DeleteThis / Destroy / Release が呼ばれた回数。
    pub delete_calls: i32,
    /// スタブ同一性キー（ポインタ値比較のモデル）。
    pub key_value: usize,
}

impl RefObjCore {
    /// 参照カウントを 1 増やす。
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }
    /// 参照カウントを 1 減らし、新しい値を返す。0 になったら削除通知を行う。
    pub fn dec_ref_maybe_delete(&mut self) -> i32 {
        self.ref_count -= 1;
        if self.ref_count == 0 {
            self.delete_calls += 1;
        }
        self.ref_count
    }
}

/// スロット（オブジェクトへの参照）を差し替える共通手順:
/// 旧値が新値と異なれば旧値を dec（0 で削除）、新値を格納し、非 null なら inc。
pub fn replace_ref_slot(
    arena: &mut [RefObjCore],
    slot: &mut Option<usize>,
    new_value: Option<usize>,
) {
    let old = *slot;
    if old != new_value {
        if let Some(old_id) = old {
            arena[old_id].dec_ref_maybe_delete();
        }
        *slot = new_value;
        if let Some(new_id) = new_value {
            arena[new_id].inc_ref();
        }
    }
}

/// 保持している参照を解放する共通手順: 非 null なら dec（0 で削除）。
/// 格納先をクリアするかどうかは呼び出し側のトレースに従う。
pub fn release_ref(arena: &mut [RefObjCore], id: Option<usize>) {
    if let Some(i) = id {
        arena[i].dec_ref_maybe_delete();
    }
}
