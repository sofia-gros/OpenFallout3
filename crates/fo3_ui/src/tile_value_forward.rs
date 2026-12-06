//! ブロックから所有者への浮動小数値の転送本体 (37 バイト)。
//!
//! 原典ファイル f3blk_00be0000 系、分類 ui_menus。
//! 本体トレース (バイナリでも照合済み):
//! 1. 所有者探索シーム (0x00bee080 系) にブロックを渡す。
//! 2. 所有者が見つからなければ何もしない。
//! 3. 見つかれば所有者の値適用シーム (0x00beb200 系) へ
//!    (float, int) をその順で 1 回だけ渡す。
//! 戻り値はない (stdcall、引数 3 つ、ret 0x0c)。
//!
//! 依存は named seam:
//! - S-owner-lookup: ブロック -> 所有者 (0x00bee080 系、未同定)
//! - S-owner-apply: 所有者への (float, int) 適用 (0x00beb200 系。
//!   なお値オブジェクト側の同アドレス帯の別本体では
//!   (float, bool) として使われる記録があり、ここでは本本体の
//!   バイナリが渡す第 2 引数を int のまま保持する)

/// 所有者探索シームの型。
pub type OwnerLookupFn = fn(*mut u8) -> *mut u8;
/// 所有者への値適用シームの型 (所有者, float, int)。
pub type OwnerApplyFn = fn(*mut u8, f32, i32);

/// ブロックの所有者へ値を転送する本体。
pub fn forward_block_value(
    block: *mut u8,
    value: f32,
    arg: i32,
    owner_lookup: OwnerLookupFn,
    owner_apply: OwnerApplyFn,
) {
    let owner = owner_lookup(block);
    if !owner.is_null() {
        owner_apply(owner, value, arg);
    }
}
