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

/// `position_ref_1` (家具マーカー種別) から進入/退出クリップ方向を引く。
///
/// 実データ検証 (`Fallout3.esm` GMST `fFurnitureMarkerXX*` + `Chair_*Enter.kf`
/// の `knee-pelvis` 向き照合):
/// - 11: `HeadingDelta = -PI/2` → `Chair_LeftEnter.kf` (`SitSide::Left`)
/// - 12: `HeadingDelta = +PI/2` → `Chair_RightEnter.kf` (`SitSide::Right`)
/// - 13: `HeadingDelta =  0.0`  → `Chair_BackEnter.kf` (`SitSide::Back`)
/// - 14: `HeadingDelta = +PI`   → `Chair_ForwardEnter.kf` (`SitSide::Front`)
/// - 15 (スツール): `HeadingDelta = 0.0` → `SitSide::Back`
pub(crate) fn side_from_marker_kind(kind: u8) -> Option<SitSide> {
    match kind {
        11 => Some(SitSide::Left),
        12 => Some(SitSide::Right),
        13 | 15 => Some(SitSide::Back),
        14 => Some(SitSide::Front),
        _ => None,
    }
}

fn gmst_float(master: &EsmMasterContext, key: &str) -> f32 {
    let upper = key.to_ascii_uppercase();
    match master.gmst_map.get(&upper).or_else(|| master.gmst_map.get(key)) {
        Some(fo3_esm::GmstValue::Float(v)) => *v,
        _ => 0.0,
    }
}

/// 原典 `FUN_004ae080` (`f3blk_004a0000_o2.cpp:11133`): 家具マーカー進入点から
/// 着席位置へのローカル変位 `(DeltaX, DeltaY, (scale - 1.0) * DeltaZ)` を返す。
pub(crate) fn marker_delta(master: &EsmMasterContext, kind: u8, scale: f32) -> glam::Vec3 {
    if !(1..=0x28).contains(&kind) {
        return glam::Vec3::ZERO;
    }
    let dx = gmst_float(master, &format!("fFurnitureMarker{:02}DeltaX", kind));
    let dy = gmst_float(master, &format!("fFurnitureMarker{:02}DeltaY", kind));
    let dz = gmst_float(master, &format!("fFurnitureMarker{:02}DeltaZ", kind));
    glam::Vec3::new(dx, dy, (scale - 1.0) * dz)
}

/// 原典 `FUN_004ae130` (`f3blk_004a0000_o2.cpp:17103`): 家具マーカー進入向きから
/// 着席向きへの角度差分 `HeadingDelta` (ラジアン) を返す。
pub(crate) fn marker_heading_delta(master: &EsmMasterContext, kind: u8) -> f32 {
    if !(1..=0x28).contains(&kind) {
        return 0.0;
    }
    gmst_float(master, &format!("fFurnitureMarker{:02}HeadingDelta", kind))
}

/// 家具 REFR の NIF から `BSFurnitureMarker` の位置リストを読む。
pub(crate) fn load_furniture_markers(
    game: &mut GameState,
    base_object: FormId,
) -> Option<Vec<fo3_nif::FurniturePosition>> {
    let rel = game
        .master_context
        .model_map
        .get(&base_object)
        .and_then(|info| (!info.model.is_empty()).then_some(info.model.clone()))?;
    let norm = rel.replace('/', "\\");
    let path = if norm.to_ascii_lowercase().starts_with("meshes\\") {
        norm
    } else {
        format!("meshes\\{}", norm)
    };
    let bytes = game.vfs.read(&path).ok()?;
    let mut cursor = std::io::Cursor::new(&bytes);
    let nif = fo3_nif::NifFile::read(&mut cursor).ok()?;
    nif.blocks.iter().find_map(|b| match b {
        fo3_nif::NifBlock::BSFurnitureMarker(m) => Some(m.positions.clone()),
        _ => None,
    })
}

/// `position_ref_1` (家具マーカー種別) が「椅子・ベンチ・スツール等の着席姿勢」か判定する。
///
/// 実測 (`Fallout - Meshes.bsa` の `furniture\` 配下全 NIF センサス):
/// - `1..=6`: ベッド・床就寝 (Sleep)
/// - `11..=14`: 椅子・ベンチ (Left / Right / Back / Front)
/// - `15`: スツール (`dinerstool01.nif`, `stool01.nif`)
/// - `16`: Tranquility Lounger (`tlpodchair01.nif`)
/// - `17`: 床座り (`floorsitmarker.nif`)
/// - `18`: 拘束着席 (`restrainedsitmarker.nif`)
/// - `19`: 壁もたれ (`wallmarker.nif`, `FULL="WallLean"`) — 着席ではない
/// - `20`: ソファ (`subcouchdirty01.nif`)
/// - `22`: 立ち作業 (`barkeep.nif`, `blackboardmarker.nif`, `cookingstove.nif`, `floorworkmarker.nif`)
///
/// `FUN_004add90` (`10..=20`) は壁もたれ `19` を含むため、椅子着席クリップ
/// (`SitDown` / `ChairDynamicIdle` / `StandUp`) を再生してよいのは本関数が true の種別のみ。
pub(crate) fn is_chair_sit_marker(kind: u8) -> bool {
    matches!(kind, 11..=15 | 17 | 18 | 20)
}

/// 原典 `FUN_004add50` + `FUN_004add90` + `FUN_004ec240`:
/// `FURN.MNAM` の有効ビットマスクで絞り込み、占有されていない椅子着席マーカー
/// ([`is_chair_sit_marker`]) のうちアクターに最も近いワールド座標のマーカーを返す。
/// `WallMarker` (`ref1=19`) や立ち作業 (`22`)・ベッド (`1..=6`) は返さない。
pub(crate) fn select_best_marker(
    markers: &[fo3_nif::FurniturePosition],
    marker_flags: u32,
    used_markers: &std::collections::HashSet<usize>,
    detail: &crate::ai::RefrPlacement,
    actor_pos: glam::Vec3,
) -> Option<(usize, fo3_nif::FurniturePosition)> {
    let furn_xform =
        fo3_gamebryo_core::NiTransform::from_euler_xyz(detail.position, detail.rotation, 1.0);
    let base_rot = furn_xform.rotation;

    markers
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            let enabled = marker_flags == 0 || (*i < 32 && (marker_flags & (1u32 << *i)) != 0);
            enabled && is_chair_sit_marker(p.position_ref_1) && !used_markers.contains(i)
        })
        .map(|(i, p)| {
            let off = glam::Vec3::new(p.offset.x, p.offset.y, p.offset.z);
            let world_p = detail.position + base_rot * off;
            let dist_sq = world_p.distance_squared(actor_pos);
            (dist_sq, i, *p)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i, p)| (i, p))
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
