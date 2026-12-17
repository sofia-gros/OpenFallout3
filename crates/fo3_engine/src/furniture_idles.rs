//! 家具アイドル解決 (S-NPC-4 の解決半分): 出荷 IDLE レコード群
//! から SitDown / StandUp グループと着席アイドルを引き、IDLE の
//! MODL から (KF, クリップ) を読み込む。進入方向の幾何判定も
//! ここに置く。駆動本体は `crate::furniture`。

use fo3_esm::{EsmMasterContext, FormId};
use std::collections::HashMap;
use std::sync::Arc;

use crate::furniture::SitSide;
use crate::GameState;

/// 出荷 IDLE レコード群から解決した家具アイドル集合。
#[derive(Clone, Debug, Default)]
pub struct FurnitureIdleSet {
    /// SitDown グループの子 (進入、方向別)。
    pub enter: HashMap<SitSide, FormId>,
    /// StandUp グループの子 (退出、方向別)。
    pub exit: HashMap<SitSide, FormId>,
    /// 着席中の汎用アイドル (ChairDynamicIdle)。
    pub seated: Option<FormId>,
}

impl FurnitureIdleSet {
    /// マスターの IDLE テーブルから家具アイドル集合を構築する。
    ///
    /// 解決規則は出荷レコードの構造そのもの: EDID が "SitDown" /
    /// "StandUp" のグループの子を進入/退出とし、KF ファイル名
    /// (MODL) の Left / Right / Back / Forward で方向を分ける。
    /// 着席アイドルは MODL 名に "ChairSit" を含むもの
    /// (DynamicIdle_ChairSit.kf、EDID ChairDynamicIdle)。
    ///
    /// 実測 (Fallout3.esm): Sitting 0x00003AF0 と SitDown
    /// 0x00003BCC / StandUp 0x00003BD2 は ANAM ツリーの別枝にあり
    /// (後二者の親は 0x0002797D)、親子関係ではなく EDID で引く。
    pub fn resolve(master: &EsmMasterContext) -> Self {
        let mut set = Self::default();
        let children_of = |parent: FormId| -> Vec<&fo3_esm::IdleRecord> {
            master
                .idle_map
                .values()
                .filter(|i| i.parent_form_id == Some(parent))
                .collect()
        };
        for group in master.idle_map.values() {
            match group.editor_id.as_deref() {
                Some("SitDown") => {
                    for leaf in children_of(group.form_id) {
                        if let Some(side) = side_from_model(leaf.model_path.as_deref()) {
                            set.enter.insert(side, leaf.form_id);
                        }
                    }
                }
                Some("StandUp") => {
                    for leaf in children_of(group.form_id) {
                        if let Some(side) = side_from_model(leaf.model_path.as_deref()) {
                            set.exit.insert(side, leaf.form_id);
                        }
                    }
                }
                _ => {}
            }
        }
        // 着席アイドルは EDID で確定させる (同名 KF を持つ別枝の
        // レコードに譲らない)。
        set.seated = master
            .idle_map
            .values()
            .find(|i| i.editor_id.as_deref() == Some("ChairDynamicIdle"))
            .map(|i| i.form_id);
        set
    }

    /// 集合が使える状態か (進入・退出・着席が全て解決できたか)。
    pub fn is_complete(&self) -> bool {
        !self.enter.is_empty() && !self.exit.is_empty() && self.seated.is_some()
    }
}

/// KF ファイル名から進入/退出方向を判定する
/// (`Chair_LeftEnter.kf` / `Chair_ForwardEnter.kf` 等の出荷命名)。
fn side_from_model(model: Option<&str>) -> Option<SitSide> {
    let m = model?.to_ascii_lowercase();
    if m.contains("left") {
        Some(SitSide::Left)
    } else if m.contains("right") {
        Some(SitSide::Right)
    } else if m.contains("forward") || m.contains("front") {
        Some(SitSide::Front)
    } else if m.contains("back") {
        Some(SitSide::Back)
    } else {
        None
    }
}

/// IDLE レコードの MODL から (KF, クリップ) を読み込む
/// (`action::package` の Idle 適用と同じ解決規則: 小文字化 +
/// `meshes\` プレフィックス + `.kf` 補完)。
pub(crate) fn load_idle_clip(
    game: &mut GameState,
    idle_id: FormId,
) -> Option<(Arc<fo3_nif::NifFile>, Arc<fo3_render::AnimationClip>)> {
    let model = game
        .master_context
        .idle_map
        .get(&idle_id)
        .and_then(|i| i.model_path.clone())?;
    let mut path = model.to_ascii_lowercase().replace('/', "\\");
    if !path.starts_with("meshes\\") {
        path = format!("meshes\\{}", path);
    }
    if !path.ends_with(".kf") {
        path.push_str(".kf");
    }
    let bytes = game.vfs.read(&path).ok()?;
    let mut cursor = std::io::Cursor::new(bytes);
    let kf = fo3_nif::NifFile::read(&mut cursor).ok()?;
    let clip = fo3_render::AnimationClip::from_kf(&kf)?;
    Some((Arc::new(kf), Arc::new(clip)))
}

/// 椅子の heading (REFR Rot.z) に対するアクターの進入方向。
/// 椅子の正面側に立つアクターは後ろ向きに座る (Back)、背側から
/// 来るアクターは前進して座る (Front)、横は Left / Right。
pub(crate) fn approach_side(chair_pos: glam::Vec3, chair_rot_z: f32, actor_pos: glam::Vec3) -> SitSide {
    // heading θ の向きは (sinθ, cosθ) (マーカー配置の原典規約)。
    let facing = glam::Vec3::new(chair_rot_z.sin(), chair_rot_z.cos(), 0.0);
    let to_actor = glam::Vec3::new(
        actor_pos.x - chair_pos.x,
        actor_pos.y - chair_pos.y,
        0.0,
    );
    let len = to_actor.length();
    if len < 1.0 {
        return SitSide::Front;
    }
    let a = to_actor / len;
    let dot = a.dot(facing);
    if dot > 0.5 {
        SitSide::Back
    } else if dot < -0.5 {
        SitSide::Front
    } else {
        // 椅子の左方向は facing を +90° (Z 軸 CCW) 回した向き。
        let left = glam::Vec3::new(-facing.y, facing.x, 0.0);
        if a.dot(left) > 0.0 {
            SitSide::Left
        } else {
            SitSide::Right
        }
    }
}
