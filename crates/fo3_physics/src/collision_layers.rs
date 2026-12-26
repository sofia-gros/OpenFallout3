//! # コリジョンレイヤーおよびグループフィルタリング
//!
//! Fallout 3 (Gamebryo 2.6 / Havok) のコリジョンレイヤーを物理エンジンの接触フィルタにマッピングします。
//!
//! 参照元: `references/nifxml/nif.xml:L2287` (`Fallout3Layer`), `knowledge/havok_collision_blocks.md`
//!
//! シーム (未同定): 原典の衝突可否判定は hkpGroupFilter の仕組み
//! (フィルタ情報 = グループ/サブグループ/レイヤの合成値と 32 レイヤ分の
//! 許可マスク表、転写層 `b050_group_filter.rs` 参照) で行われ、ゲーム側が
//! そのマスク表へ書き込む初期値の表は 2026-12-14 の再調査でも同定
//! できなかった。以下の 5 グループへの圧縮とペア表は移植側の近似であり
//! 原典の表ではない。`NonCollidable` を全無効とする点だけはレイヤ名の
//! 意味 (nif.xml の列挙) と整合する。

use crate::b050_group_filter::GroupCollisionFilter;
use fo3_nif::Fallout3Layer;
use rapier3d::geometry::{Group, InteractionGroups};
use rapier3d::pipeline::{PairFilterContext, PhysicsHooks};
use rapier3d::prelude::SolverFlags;

/// 32 レイヤ `hkpGroupFilter` (`b050_group_filter::GroupCollisionFilter`) の初期マスク表を構築する。
/// `Fallout3Layer::NonCollidable` (15) は全ビット 0、それ以外の物理レイヤは相互衝突を許可する。
pub fn default_group_collision_filter() -> GroupCollisionFilter {
    let mut filter = GroupCollisionFilter::default();
    const LAYER_NON_COLLIDABLE: u32 = 15;
    let non_collidable = LAYER_NON_COLLIDABLE;
    let all_collidable = !(1u32 << (non_collidable & 0x1f));
    for layer in 0..32u32 {
        if layer == (non_collidable & 0x1f) {
            filter.masks[layer as usize] = 0;
        } else {
            filter.masks[layer as usize] = all_collidable;
        }
    }
    filter
}

/// Rapier `PhysicsHooks` から原典転写 `GroupCollisionFilter::should_collide` を呼び出す本番フック。
/// 各コライダーの `user_data` 上位 32 ビットに格納された Havok filter_info (未設定時は 0 = Static) を評価する。
pub struct GroupFilterHooks<'a>(pub &'a GroupCollisionFilter);

impl<'a> PhysicsHooks for GroupFilterHooks<'a> {
    fn filter_contact_pair(&self, context: &PairFilterContext) -> Option<SolverFlags> {
        let info_a = context
            .colliders
            .get(context.collider1)
            .map(|c| (c.user_data >> 96) as u32)
            .unwrap_or(0);
        let info_b = context
            .colliders
            .get(context.collider2)
            .map(|c| (c.user_data >> 96) as u32)
            .unwrap_or(0);
        if self.0.should_collide(info_a, info_b) {
            Some(SolverFlags::COMPUTE_IMPULSES)
        } else {
            None
        }
    }

    fn filter_intersection_pair(&self, context: &PairFilterContext) -> bool {
        let info_a = context
            .colliders
            .get(context.collider1)
            .map(|c| (c.user_data >> 96) as u32)
            .unwrap_or(0);
        let info_b = context
            .colliders
            .get(context.collider2)
            .map(|c| (c.user_data >> 96) as u32)
            .unwrap_or(0);
        self.0.should_collide(info_a, info_b)
    }
}

/// Fallout 3 レイヤーを物理エンジンの InteractionGroups に変換する。
///
/// レイヤーごとに衝突すべき相手のマスクグループを設定する。
/// - `GROUP_1`: Static / AnimStatic / Transparent / Terrain (静的環境)
/// - `GROUP_2`: CharController (プレイヤー・NPC カプセル)
/// - `GROUP_3`: Biped / DeadBip (ラグドール・生体ボーン)
/// - `GROUP_4`: Clutter / Props / DebrisSmall / DebrisLarge (動的物理小物・破片)
/// - `GROUP_5`: Trigger / AcousticSpace / CloudTrap (センサー領域)
/// - `GROUP_6`: Weapon / Projectile (武器・弾丸)
/// - `GROUP_7`: Water (水面)
pub fn layer_to_interaction_groups(layer: Fallout3Layer) -> InteractionGroups {
    let solid_all = Group::GROUP_1
        | Group::GROUP_2
        | Group::GROUP_3
        | Group::GROUP_4
        | Group::GROUP_6;
    let (membership, filter) = match layer {
        Fallout3Layer::Static
        | Fallout3Layer::AnimStatic
        | Fallout3Layer::Transparent
        | Fallout3Layer::Terrain => (
            Group::GROUP_1,
            Group::GROUP_2 | Group::GROUP_3 | Group::GROUP_4 | Group::GROUP_5 | Group::GROUP_6,
        ),
        Fallout3Layer::CharController => (
            Group::GROUP_2,
            Group::GROUP_1
                | Group::GROUP_3
                | Group::GROUP_4
                | Group::GROUP_5
                | Group::GROUP_6
                | Group::GROUP_7,
        ),
        Fallout3Layer::Biped | Fallout3Layer::DeadBip => (
            Group::GROUP_3,
            Group::GROUP_1 | Group::GROUP_2 | Group::GROUP_3 | Group::GROUP_4 | Group::GROUP_6,
        ),
        Fallout3Layer::Clutter
        | Fallout3Layer::Props
        | Fallout3Layer::DebrisSmall
        | Fallout3Layer::DebrisLarge => (
            Group::GROUP_4,
            Group::GROUP_1 | Group::GROUP_2 | Group::GROUP_3 | Group::GROUP_4 | Group::GROUP_6,
        ),
        Fallout3Layer::Trigger | Fallout3Layer::AcousticSpace | Fallout3Layer::CloudTrap => {
            (Group::GROUP_5, Group::GROUP_2 | Group::GROUP_6)
        }
        Fallout3Layer::Weapon | Fallout3Layer::Projectile => (Group::GROUP_6, solid_all),
        Fallout3Layer::Water => (Group::GROUP_7, Group::GROUP_2 | Group::GROUP_4 | Group::GROUP_6),
        Fallout3Layer::NonCollidable => (Group::NONE, Group::NONE),
        _ => (
            Group::GROUP_1,
            Group::GROUP_2 | Group::GROUP_3 | Group::GROUP_4 | Group::GROUP_5 | Group::GROUP_6,
        ),
    };

    InteractionGroups::new(membership, filter)
}
