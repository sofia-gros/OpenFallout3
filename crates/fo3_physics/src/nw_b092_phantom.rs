//! B092 ドラフト (ファントム / 形状コレクション / シミュレーション系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。
//! モニタストリーム等の計測副作用はシーム (monitor クロージャ)。

use crate::nw_b092_mass_a::Aabb;
use crate::nw_b092_types::*;

/// レイキャスト対象のコライダブル (抜粋)。
#[derive(Clone, Copy, Debug, Default)]
pub struct PhantomCollidable {
    pub has_shape: bool,
    pub transform: QsTransform,
    pub id: usize,
}

/// VA 009787c0 / 009789b0 共通のファントム。
#[derive(Clone, Debug, Default)]
pub struct AabbPhantom {
    pub collidables: Vec<PhantomCollidable>,
    pub enable_filter: bool,
    pub has_collision_filter: bool,
    /// フィルタ参照の有無 (offset 0x10 の参照相当)。
    pub filter_ref: bool,
}

/// VA 009787c0: 重なりコライダブルを後ろから走査し、形状があるものに
/// ついて入力レイを局所化してコレクタ付きキャストシームを呼ぶ。
/// 開始/終了のモニタはシーム (名前文字列で通知)。
pub fn phantom_cast_ray_collector(
    phantom: &AabbPhantom,
    from: V4,
    to: V4,
    filter_info: u32,
    mut monitor: impl FnMut(&str),
    mut cast: impl FnMut(usize, V4, V4, u32, bool),
) {
    monitor("TtrcPhantom");
    let use_filter = phantom.enable_filter && phantom.has_collision_filter;
    let mut idx = phantom.collidables.len();
    while idx > 0 {
        idx -= 1;
        let col = phantom.collidables[idx];
        if col.has_shape {
            let local_from = col.transform.transformed_inverse_pos(from);
            let local_to = col.transform.transformed_inverse_pos(to);
            cast(col.id, local_from, local_to, filter_info, use_filter);
        }
    }
    monitor("Et");
}

/// VA 009789b0 のレイ出力。
#[derive(Clone, Copy, Debug, Default)]
pub struct PhantomRayOutput {
    pub root_collidable: Option<usize>,
    pub normal: V4,
}

/// VA 009789b0: 後ろから走査し、形状のレイキャストシームが当たれば
/// ルートコライダブルを記録する。最後にルートがあれば法線をその
/// 回転で回す。モニタはシーム。
pub fn phantom_cast_ray(
    phantom: &AabbPhantom,
    from: V4,
    to: V4,
    output: &mut PhantomRayOutput,
    mut monitor: impl FnMut(&str),
    mut cast: impl FnMut(usize, V4, V4) -> bool,
) {
    monitor("TtrcPhantom");
    let mut idx = phantom.collidables.len();
    while idx > 0 {
        idx -= 1;
        let col = phantom.collidables[idx];
        if col.has_shape {
            let local_from = col.transform.transformed_inverse_pos(from);
            let local_to = col.transform.transformed_inverse_pos(to);
            if cast(col.id, local_from, local_to) {
                output.root_collidable = Some(col.id);
            }
        }
    }
    if let Some(root) = output.root_collidable {
        if let Some(col) = phantom.collidables.iter().find(|c| c.id == root) {
            output.normal = rot_from_quat(col.transform.rotation).rotate_dir(output.normal);
        }
    }
    monitor("Et");
}

/// VA 00978f10: AABB ファントムの構築。AABB とフィルタ情報を保持し、
/// 重なり列の容量が 0 かデータ配置が 16 バイト境界でなければ
/// max(cap + 1, 4) へ予約する (予約はシーム: 戻り値で要求容量を返す)。
pub fn aabb_phantom_new(aabb: Aabb, collision_filter_info: u32, capacity: u32, data_aligned16: bool) -> (Aabb, u32, Option<u32>) {
    let cap = capacity & 0x3fff_ffff;
    let reserve = if cap == 0 || !data_aligned16 {
        let mut n = cap + 1;
        if n < 4 {
            n = 4;
        }
        Some(n)
    } else {
        None
    };
    (aabb, collision_filter_info, reserve)
}

/// VA 00979060: クローン生成。生成シームが複製を作り、2 つの配列
/// フィールドをコピーし、後処理シームを呼んで複製を返す。
pub fn aabb_phantom_clone(
    arr80: &[u32],
    arr8c: &[u32],
    mut construct: impl FnMut() -> (Vec<u32>, Vec<u32>),
    mut post: impl FnMut(),
) -> (Vec<u32>, Vec<u32>) {
    let mut copy = construct();
    copy.0 = arr80.to_vec();
    copy.1 = arr8c.to_vec();
    post();
    copy
}

/// VA 009791f0: 配列が空で所有フラグが立っていなければ解放シームを
/// 呼び、データ/サイズ/容量フラグをリセットして後処理シームを呼ぶ。
pub struct ArrayOwner {
    pub size: usize,
    pub capacity_and_flags: u32,
    pub data: usize,
}

pub fn array_owner_release(
    owner: &mut ArrayOwner,
    mut free: impl FnMut(usize, usize),
    mut post: impl FnMut(),
) {
    if owner.size == 0 {
        if (owner.capacity_and_flags & 0x8000_0000) == 0 {
            let cap = owner.capacity_and_flags & 0x3fff_ffff;
            free(owner.data, (cap * 4) as usize);
        }
        owner.data = 0;
        owner.size = 0;
        owner.capacity_and_flags = (owner.capacity_and_flags & 0xc000_0000) | 0x8000_0000;
    }
    post();
}

/// VA 00979df0: アクションの対象エンティティ差し替え。現エンティティが
/// あればワールド有無で解除シーム群を呼びクリアし、新エンティティを
/// 設定して参照シームを取り、ワールドがあれば登録シームを呼ぶ。
pub fn action_set_entity(
    entity: &mut Option<usize>,
    next: Option<usize>,
    has_world: bool,
    mut detach: impl FnMut(),
    mut release_ref: impl FnMut(),
    mut add_ref: impl FnMut(),
    mut attach: impl FnMut(),
) {
    if entity.is_some() {
        if has_world {
            detach();
        }
        release_ref();
        *entity = None;
    }
    *entity = next;
    add_ref();
    if has_world {
        attach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn phantom_ray_hit_sets_root_and_rotates_normal() {
        let phantom = AabbPhantom {
            collidables: vec![PhantomCollidable {
                has_shape: true,
                transform: QsTransform::identity(),
                id: 42,
            }],
            ..Default::default()
        };
        let mut out = PhantomRayOutput {
            normal: V4::new(0.0, 0.0, 1.0, 0.0),
            ..Default::default()
        };
        let names = Cell::new(0);
        phantom_cast_ray(
            &phantom,
            V4::new(0.0, 0.0, -5.0, 0.0),
            V4::new(0.0, 0.0, 5.0, 0.0),
            &mut out,
            |_| names.set(names.get() + 1),
            |_id, _f, _t| true,
        );
        assert_eq!(out.root_collidable, Some(42));
        assert_eq!(out.normal, V4::new(0.0, 0.0, 1.0, 0.0));
        assert_eq!(names.get(), 2);
    }

    #[test]
    fn aabb_phantom_reserve_rule() {
        let aabb = Aabb::default();
        let (_, _, reserve) = aabb_phantom_new(aabb, 7, 0, true);
        assert_eq!(reserve, Some(4));
        let (_, _, reserve2) = aabb_phantom_new(aabb, 7, 8, true);
        assert_eq!(reserve2, None);
        let (_, _, reserve3) = aabb_phantom_new(aabb, 7, 8, false);
        assert_eq!(reserve3, Some(9));
    }

}
