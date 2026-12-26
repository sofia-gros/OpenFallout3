//! # SPECIAL ブック (babybook02.nif) のモデル状態適用
//!
//! `book_presenter` の補助モジュール: 葉ピボットの計算、状態
//! モデル (`SpecialDistribution`) の値のテクスチャ差し替え、
//! ジオメトリ頂点の取得を担う。提示そのもの (オフスクリーン
//! 描画とカメラ) は `book_presenter` 側。

use fo3_engine::chargen_points::SpecialDistribution;
use fo3_nif::{NifBlock, NifFile};
use fo3_render::{RenderContext, RenderScene};
use glam::{Mat4, Vec3};

/// 読み順の葉ピボット名 (cover が最内 = 最初の葉)。
pub const LEAF_PIVOTS: [&str; 8] = ["cover", "S", "P", "E", "C", "I", "A", "L"];

/// Index ページの値メッシュ接頭辞 (SPECIAL 順)。
const INDEX_VALUE_NAMES: [&str; 7] = [
    "Index_StrengthPointVal:0",
    "Index_PerceptionPointVal:0",
    "Index_EndurancePointVal:0",
    "Index_CharismaPointVal:0",
    "Index_IntelligencePointVal:0",
    "Index_AgilityPointVal:0",
    "Index_LuckPointVal:0",
];

/// 葉ピボットの静止ワールド行列と配下メッシュ名集合。
pub struct PivotInfo {
    pub name: String,
    pub world: Mat4,
    pub subtree_meshes: Vec<String>,
}

/// 適用済み状態 (差分適用の判定用)。
#[derive(Clone, PartialEq)]
pub struct AppliedState {
    selected: usize,
    values: [i32; 7],
    remaining: i32,
    only_add: bool,
    base_values: [i32; 7],
}

impl AppliedState {
    pub fn of(dist: &SpecialDistribution) -> Self {
        Self {
            selected: dist.selected,
            values: dist.values,
            remaining: dist.remaining(),
            only_add: dist.only_add,
            base_values: dist.base_values,
        }
    }
}

/// 状態モデルの値をモデルへ写す: 全ページ + Index の値
/// ディジット、現在ページの増減ボタン On/Off、残点数
/// ディジット、ページ送り提示の PC 版テクスチャ差し替え。
#[allow(clippy::too_many_arguments)]
pub fn apply_book_values(
    scene: &mut RenderScene,
    nif: &NifFile,
    dist: &SpecialDistribution,
    page: usize,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    vfs: &mut fo3_vfs::VfsManager,
) {
    // 2) 値ディジットのテクスチャ差し替え (全ページ + Index)。
    for (i, value) in dist.values.iter().enumerate() {
        let tex = format!("textures\\terminals\\BBNumber{value}.dds");
        scene.set_mesh_diffuse(
            device,
            queue,
            context,
            nif,
            vfs,
            &format!("P{}_PointVal:0", i + 1),
            &tex,
        );
        scene.set_mesh_diffuse(
            device,
            queue,
            context,
            nif,
            vfs,
            INDEX_VALUE_NAMES[i],
            &tex,
        );
    }

    // 3) 現在ページの増減ボタンの On/Off と残点数ディジット。
    let can_inc = dist.remaining() > 0 && dist.values[page] < 10;
    let floor = if dist.only_add {
        dist.base_values[page]
    } else {
        1
    };
    let can_dec = dist.values[page] > floor;
    let inc_tex = if can_inc {
        "textures\\terminals\\BBIncreaseOn.dds"
    } else {
        "textures\\terminals\\BBIncreaseOff.dds"
    };
    let dec_tex = if can_dec {
        "textures\\terminals\\BBDecreaseOn.dds"
    } else {
        "textures\\terminals\\BBDecreaseOff.dds"
    };
    scene.set_mesh_diffuse(
        device,
        queue,
        context,
        nif,
        vfs,
        &format!("P{}_Increase_Btn:0", page + 1),
        inc_tex,
    );
    scene.set_mesh_diffuse(
        device,
        queue,
        context,
        nif,
        vfs,
        &format!("P{}_Decrease_Btn:0", page + 1),
        dec_tex,
    );
    let remaining = dist.remaining().clamp(0, 99);
    // 原典 FUN_00675030 (f3blk_00660000_o2.cpp):
    // 残ポイントがある間は BBMessage02.dds（数字スロット付きメッセージ）を使い、
    // 残ポイント 0 の時はディジットを隠して BBMessage01.dds を使うことで
    // "05" と "Assign your points!" の文字重なりを防ぐ。
    let d1_name = format!("P{}_PointsRemainDigit1:0", page + 1);
    let d2_name = format!("P{}_PointsRemainDigit2:0", page + 1);
    let msg_name = format!("P{}_Message:0", page + 1);
    if remaining > 0 {
        scene.set_mesh_visible(&d1_name, remaining >= 10);
        scene.set_mesh_visible(&d2_name, true);
        scene.set_mesh_diffuse(
            device,
            queue,
            context,
            nif,
            vfs,
            &d1_name,
            &format!("textures\\terminals\\BBNumber{}.dds", remaining / 10),
        );
        scene.set_mesh_diffuse(
            device,
            queue,
            context,
            nif,
            vfs,
            &d2_name,
            &format!("textures\\terminals\\BBNumber{}.dds", remaining % 10),
        );
        scene.set_mesh_diffuse(
            device,
            queue,
            context,
            nif,
            vfs,
            &msg_name,
            "textures\\terminals\\english\\BBMessage02.dds",
        );
    } else {
        scene.set_mesh_visible(&d1_name, false);
        scene.set_mesh_visible(&d2_name, false);
        scene.set_mesh_diffuse(
            device,
            queue,
            context,
            nif,
            vfs,
            &msg_name,
            "textures\\terminals\\english\\BBMessage01.dds",
        );
    }
    // ページ送り提示は PC 版テクスチャへ (同梱の pc\ バリアント)。
    scene.set_mesh_diffuse(
        device,
        queue,
        context,
        nif,
        vfs,
        &format!("P{}_LT_Btn:0", page + 1),
        "textures\\terminals\\pc\\bbltoff.dds",
    );
    scene.set_mesh_diffuse(
        device,
        queue,
        context,
        nif,
        vfs,
        &format!("P{}_RT_Btn:0", page + 1),
        "textures\\terminals\\pc\\bbrtoff.dds",
    );
}

/// 名前でジオメトリの頂点列 (ローカル座標) を引く。
pub fn geometry_vertices(nif: &NifFile, name: &str) -> Option<Vec<Vec3>> {
    use fo3_nif::NifBlock as B;
    for block in &nif.blocks {
        let (av, data_idx) = match block {
            B::NiTriStrips(s) => (&s.geom.av, s.geom.data),
            B::NiTriShape(s) => (&s.geom.av, s.geom.data),
            _ => continue,
        };
        if nif.get_string(av.net.name_index as u32) != Some(name) || data_idx < 0 {
            continue;
        }
        let verts: &[fo3_nif::Vector3] = match &nif.blocks[data_idx as usize] {
            B::NiTriStripsData(d) => &d.common.vertices,
            B::NiTriShapeData(d) => &d.common.vertices,
            _ => return None,
        };
        return Some(verts.iter().map(|v| Vec3::new(v.x, v.y, v.z)).collect());
    }
    None
}

/// NIF ツリーから葉ピボットの静止ワールド行列と配下メッシュ名を
/// 計算する。変換合成はシーントラバースと同じ規約
/// (`to_core_transform` の親子合成)。
pub fn compute_pivots(nif: &NifFile) -> Vec<PivotInfo> {
    let mut out = Vec::new();
    if nif.blocks.is_empty() {
        return out;
    }
    fn node_children(block: &NifBlock) -> Option<(&fo3_nif::NiAVObject, &[i32])> {
        match block {
            NifBlock::NiNode(n) => Some((&n.av, &n.children)),
            NifBlock::BSFadeNode(n) => Some((&n.node.av, &n.node.children)),
            _ => None,
        }
    }
    fn walk(
        nif: &NifFile,
        idx: usize,
        parent: Mat4,
        targets: &[&str],
        out: &mut Vec<PivotInfo>,
    ) {
        let Some(block) = nif.blocks.get(idx) else {
            return;
        };
        let Some((av, children)) = node_children(block) else {
            return;
        };
        let world = parent * fo3_render::scene::to_core_transform(av).to_mat4();
        let name = nif
            .get_string(av.net.name_index as u32)
            .unwrap_or("")
            .to_string();
        if targets.contains(&name.as_str()) {
            let mut meshes = Vec::new();
            collect_subtree_meshes(nif, idx, &mut meshes);
            out.push(PivotInfo {
                name: name.clone(),
                world,
                subtree_meshes: meshes,
            });
        }
        for &child in children {
            if child >= 0 {
                walk(nif, child as usize, world, targets, out);
            }
        }
    }
    fn collect_subtree_meshes(nif: &NifFile, idx: usize, out: &mut Vec<String>) {
        let Some(block) = nif.blocks.get(idx) else {
            return;
        };
        match block {
            NifBlock::NiTriStrips(s) => {
                if let Some(n) = nif.get_string(s.geom.av.net.name_index as u32) {
                    out.push(n.to_string());
                }
            }
            NifBlock::NiTriShape(s) => {
                if let Some(n) = nif.get_string(s.geom.av.net.name_index as u32) {
                    out.push(n.to_string());
                }
            }
            _ => {}
        }
        if let Some((_, children)) = node_children(block) {
            for &child in children {
                if child >= 0 {
                    collect_subtree_meshes(nif, child as usize, out);
                }
            }
        }
    }
    walk(nif, 0, Mat4::IDENTITY, &LEAF_PIVOTS, &mut out);
    out
}
