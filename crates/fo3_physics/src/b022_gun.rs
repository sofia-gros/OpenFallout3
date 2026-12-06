//! 一人称ガンまわりの下書き（マスク取得、球リニアキャスト、
//! 仕上げ中コンストラクタ、子破棄、スカラ破棄）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 下位ビットを落とした値を返す（0xfffffffe との AND）。
pub fn masked_id(value: u32) -> u32 {
    value & 0xffff_fffe
}

/// キャスト入力のモデル。
#[derive(Debug, Clone, Copy)]
pub struct CastInput {
    /// 開始点。
    pub from: Vec4,
    /// 球の半径。
    pub radius: f32,
    /// 終了点。
    pub to: Vec4,
    /// 最大めり込み（全体値）。
    pub max_extra_penetration: f32,
    /// 固定物に対する最大めり込み（同じ全体値）。
    pub max_extra_penetration_fixed: f32,
}

/// キャストヒットのモデル。
#[derive(Debug, Clone, Copy)]
pub struct CastHit {
    /// 接触位置。
    pub contact_position: Vec4,
    /// 分離法線。
    pub separating_normal: Vec4,
    /// 根コリダブルの種別（1 で所有者を取る）。
    pub root_type: i32,
    /// 根コリダブルの所有者トークン。
    pub root_owner: Option<usize>,
    /// 形状キー。
    pub shape_key: u32,
}

/// リニアキャスト結果のモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearCastResult {
    /// 接触位置。
    pub contact_position: Vec4,
    /// ヒット法線。
    pub hit_normal: Vec4,
    /// 剛体トークン。
    pub rigid_body: Option<usize>,
    /// 形状キー。
    pub shape_key: u32,
}

/// 結果区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastResult {
    /// 成功。
    Success,
    /// 失敗。
    Failure,
}

/// 球によるリニアキャストを行う。
///
/// 球形状を作り（半径）、単位回転＋開始点の変換でコリダブルを
/// 組み、入力へ終了点と全体値のめり込みを設定してワールド照会
/// シームを呼ぶ。球は照会の直後に解放シームで手放す。ヒットした
/// ら接触位置・法線・（種別 1 のときだけ）所有者・形状キーを
/// 結果へ写して成功。しなければ剛体なし、接触位置は終了点、
/// 法線は既定値、形状キーは 0xffffffff で失敗。
#[allow(clippy::too_many_arguments)]
pub fn sphere_linear_cast<Cast, Release>(
    from: Vec4,
    radius: f32,
    to: Vec4,
    max_penetration_global: f32,
    default_normal: Vec4,
    cast: Cast,
    release: Release,
) -> (CastResult, LinearCastResult)
where
    Cast: FnOnce(&CastInput) -> Option<CastHit>,
    Release: FnOnce(),
{
    let input = CastInput {
        from,
        radius,
        to,
        max_extra_penetration: max_penetration_global,
        max_extra_penetration_fixed: max_penetration_global,
    };
    let hit = cast(&input);
    release();
    match hit {
        Some(hit) => (
            CastResult::Success,
            LinearCastResult {
                contact_position: hit.contact_position,
                hit_normal: hit.separating_normal,
                rigid_body: if hit.root_type == 1 {
                    hit.root_owner
                } else {
                    None
                },
                shape_key: hit.shape_key,
            },
        ),
        None => (
            CastResult::Failure,
            LinearCastResult {
                contact_position: to,
                hit_normal: default_normal,
                rigid_body: None,
                shape_key: 0xffff_ffff,
            },
        ),
    }
}

/// 仕上げ中オブジェクトのモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FinishingObject {
    /// 仕上げ中フラグ（基底へ渡る）。
    pub finishing: bool,
    /// 種別（仕上げ中なら 0）。
    pub object_type: i32,
}

/// 仕上げ中フラグつきで生成する。
///
/// 基底と名前へフラグを渡し、仕上げ中なら種別を 0 にする。
pub fn new_finishing_object(finishing: bool, initial_type: i32) -> FinishingObject {
    FinishingObject {
        finishing,
        object_type: if finishing { 0 } else { initial_type },
    }
}

/// 子を順に参照解放して破棄する。
pub fn destroy_children(children: &[usize], remove_reference: impl FnMut(usize)) {
    let mut remove_reference = remove_reference;
    for child in children {
        remove_reference(*child);
    }
}

/// スカラ破棄を行う。
///
/// 基底破棄シームを呼び、フラグの bit0 が立っていれば音響側の
/// 解放シーム（自分トークンとメモリサイズフラグを渡す）を呼ぶ。
/// 戻り値は自分トークン。
pub fn scalar_destroy<Base, Audio>(
    this_token: usize,
    flag: u8,
    mem_size_and_flags: u16,
    base: Base,
    audio_release: Audio,
) -> usize
where
    Base: FnOnce(),
    Audio: FnOnce(usize, u16),
{
    base();
    if flag & 1 != 0 {
        audio_release(this_token, mem_size_and_flags);
    }
    this_token
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_clears_low_bit() {
        assert_eq!(masked_id(0xffff_ffff), 0xffff_fffe);
        assert_eq!(masked_id(4), 4);
        assert_eq!(masked_id(5), 4);
    }

    #[test]
    fn cast_hit_and_miss() {
        let (r, out) = sphere_linear_cast(
            [0.0; 4],
            1.5,
            [10.0, 0.0, 0.0, 0.0],
            0.25,
            [0.0, 1.0, 0.0, 0.0],
            |input| {
                assert_eq!(input.max_extra_penetration, 0.25);
                Some(CastHit {
                    contact_position: [5.0, 0.0, 0.0, 0.0],
                    separating_normal: [-1.0, 0.0, 0.0, 0.0],
                    root_type: 1,
                    root_owner: Some(77),
                    shape_key: 12,
                })
            },
            || {},
        );
        assert_eq!(r, CastResult::Success);
        assert_eq!(out.rigid_body, Some(77));
        assert_eq!(out.shape_key, 12);
        let (r2, out2) = sphere_linear_cast(
            [0.0; 4],
            1.0,
            [3.0, 0.0, 0.0, 0.0],
            0.0,
            [0.0, 1.0, 0.0, 0.0],
            |_| None,
            || {},
        );
        assert_eq!(r2, CastResult::Failure);
        assert_eq!(out2.contact_position, [3.0, 0.0, 0.0, 0.0]);
        assert_eq!(out2.shape_key, 0xffff_ffff);
    }

    #[test]
    fn finishing_zeroes_type() {
        assert_eq!(new_finishing_object(true, 42).object_type, 0);
        assert_eq!(new_finishing_object(false, 42).object_type, 42);
    }

    #[test]
    fn scalar_destroy_flag() {
        let calls = std::cell::Cell::new(0u32);
        let ret = scalar_destroy(
            9,
            1,
            0x1234,
            || calls.set(calls.get() | 1),
            |_, _| calls.set(calls.get() | 2),
        );
        assert_eq!(ret, 9);
        assert_eq!(calls.get(), 3);
        let calls2 = std::cell::Cell::new(0u32);
        scalar_destroy(
            9,
            0,
            0,
            || calls2.set(calls2.get() | 1),
            |_, _| calls2.set(calls2.get() | 2),
        );
        assert_eq!(calls2.get(), 1);
    }
}
