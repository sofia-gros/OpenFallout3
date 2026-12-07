//! 空のデストラクタを持つメッシュ補助クラスの着地（バンドル B082）。
//!
//! 正典側で本体が空であることが確認された 2 つのクラスについて、
//! 対応する空/既定の破棄形式を置く。どちらも破棄時に計算・解放・
//! 呼び出しを一切行わない。

/// 単一フィールドを持つメッシュ補助オブジェクト。
///
/// 正典のクラスは仮想関数テーブルポインタの後に 1 つの整数フィールドを
/// 持つだけであり、そのデストラクタ本体は空である。破棄は既定のまま
/// 何もしないことが正典と一致する。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SingleFieldMeshHelper {
    /// 唯一の整数フィールド。
    pub field: i32,
}

impl SingleFieldMeshHelper {
    /// 空の破棄。正典の空デストラクタに対応し、何も行わない。
    pub fn destroy(self) {}
}

/// 固定サイズ（0x60 バイト）のメッシュ補助レコード。
///
/// 正典のクラスは仮想関数テーブルポインタに続いて 23 個の整数
/// フィールドを持ち（合計 0x60 バイト）、デストラクタ本体は空である。
/// 破棄は既定のまま何もしないことが正典と一致する。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SixtyByteMeshHelper {
    /// 23 個の整数フィールド。
    pub fields: [i32; 23],
}

impl SixtyByteMeshHelper {
    /// 空の破棄。正典の空デストラクタに対応し、何も行わない。
    pub fn destroy(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_field_destroy_is_empty() {
        let helper = SingleFieldMeshHelper { field: 42 };
        // 破棄前にフィールドがそのまま保持されることだけを確認する
        assert_eq!(helper.field, 42);
        helper.destroy();
    }

    #[test]
    fn sixty_byte_destroy_is_empty() {
        let mut helper = SixtyByteMeshHelper::default();
        helper.fields[22] = -7;
        assert_eq!(std::mem::size_of::<SixtyByteMeshHelper>(), 92);
        assert_eq!(helper.fields[22], -7);
        helper.destroy();
    }
}
