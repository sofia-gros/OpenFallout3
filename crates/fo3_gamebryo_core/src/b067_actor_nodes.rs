//! 俳優ノード走査・ラグドール停止・配列整理の下書き。
//!
//! 中核の条件評価・代入順序は台帳トレース通り。

/// 深さ優先で最初に見つかる子孫参照を探す（再帰走査の中核）。
pub fn find_first_descendant_ref<'a, T>(
    own_ref: Option<&'a T>,
    is_pred: bool,
    children: &[Option<&'a T>],
    recurse: &dyn Fn(&'a T) -> Option<&'a T>,
) -> Option<&'a T> {
    let mut result = own_ref;
    if result.is_none() && is_pred {
        for child in children.iter() {
            if result.is_some() {
                break;
            }
            if let Some(c) = child {
                result = recurse(c);
            }
        }
    }
    result
}

/// 衝突効果の適用条件：ノードであり要素数が正の子・孫をたどる。
pub fn collision_chain_reaches_target(
    is_node: bool,
    count: usize,
    child: Option<(bool, usize)>,
    grand_present: bool,
    cast_ok: bool,
    inner_present: bool,
) -> bool {
    if !(is_node && count > 0) {
        return false;
    }
    match child {
        Some((c_node, c_count)) if c_node && c_count > 0 => {}
        _ => return false,
    }
    grand_present && cast_ok && inner_present
}

/// 参照値の取得：実体側を優先し、なければ幻影側、最後に内側呼び出しを使う。
pub fn resolve_reference_value(
    entity: Option<Option<i32>>,
    phantom: Option<(Option<i32>, Option<i32>)>,
) -> i32 {
    let mut result = 0;
    if let Some(v) = entity {
        if let Some(x) = v {
            result = x;
        }
    } else if let Some((v, inner)) = phantom {
        if let Some(x) = v {
            result = x;
        } else if let Some(x) = inner {
            result = x;
        }
    }
    result
}

/// オブジェクト木の再帰：コントローラがあれば外し、子へ再帰する。
pub fn detach_controllers_recursive(
    present: bool,
    controller_present: bool,
    child_count: usize,
    mut on_detach: impl FnMut(),
    mut recurse_child: impl FnMut(usize),
) {
    if present {
        if controller_present {
            on_detach();
        }
        for i in 0..child_count {
            recurse_child(i);
        }
    }
}

/// ラグドール停止時の状態リセット値群。
#[derive(Debug, Clone, PartialEq)]
pub struct RagdollStopState {
    /// 速度係数（1.0 へ）。
    pub speed_factor: f32,
    /// 汎用カウンタ（0 へ）。
    pub counter: i32,
    /// 浮動値ペア（両方 0.0 へ）。
    pub pair: (f32, f32),
}

/// 停止時の数値フィールドのリセット値を返す。
pub fn ragdoll_stop_values() -> RagdollStopState {
    RagdollStopState {
        speed_factor: 1.0,
        counter: 0,
        pair: (0.0, 0.0),
    }
}

/// フィールド 0x294 のビット 0x8000 を落とす。
pub fn clear_field_bit_294(value: u32) -> u32 {
    value & 0xffff_7fff
}

/// 非有限チェック：指数ビットが全 1 の要素があれば先頭へ 0 を書いて即終了。
pub fn scan_floats_finite(out: &mut u8, src: &[f32]) -> usize {
    let mut i = 0;
    if !src.is_empty() {
        loop {
            let bits = src[i].to_bits();
            if bits & 0x7f80_0000 == 0x7f80_0000 {
                *out = 0;
                return i;
            }
            i += 1;
            if i >= src.len() {
                break;
            }
        }
    }
    *out = 1;
    i
}

/// スコープガード：所有ポインタを保持するだけの薄いラッパ。
#[derive(Debug, Clone, Copy)]
pub struct ScopeGuardRef<T> {
    /// 所有対象。
    pub owner: T,
}

/// 配列要素の参照外し後に要素数を 0 にし、解放条件を返す。
pub fn drain_references(count: i32) -> i32 {
    let _ = count;
    0
}


/// 配列の全要素へ破棄処理を行い、数を 0 にして解放フラグを立てる。
pub fn clear_element_array(count: i32, flags: u32) -> (i32, u32) {
    let _ = count;
    let new_flags = if flags & 0x8000_0000 == 0 { 0x8000_0000 } else { flags };
    (0, new_flags)
}

/// スカラー削除デストラクタ：破棄後にフラグ 1 があれば解放する。
pub fn scalar_deleting_dtor(flags: u32) -> bool {
    flags & 1 != 0
}

/// 空のデストラクタ（何もしない）。
pub fn empty_dtor() {}

