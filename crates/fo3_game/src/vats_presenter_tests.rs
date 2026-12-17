//! V.A.T.S. 提示器の実データ検証 (S-GUI-25)。
//!
//! 出荷 BSA (Misc / Textures) から vats_menu.xml を読み、本番の
//! 提示器 (`VatsPresenter::render`) へ中核の選択状態 (対象・
//! 部位・予約列) を渡し:
//! - 部位ブラケット実体が部位数ぶん生成され、供給した投影点へ
//!   矩形が置かれること
//! - 予約列の実体が予約数ぶん生成されること
//! - 描画項目がバッチへ出ること
//! を固定する。実データが無い環境では graceful skip する。

use fo3_combat::{BodyPartTarget, WeaponAttack};
use fo3_engine::vats::{QueuedVatsAction, VatsPartInfo, VatsTargetInfo};
use fo3_esm::FormId;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;
use glam::Vec3;

use crate::vats_presenter::{VatsPresenter, VatsView};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

fn load_vfs() -> Option<VfsManager> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

fn part(name: &str, node: &str, chance: f32) -> VatsPartInfo {
    VatsPartInfo {
        name: name.to_string(),
        target_name: String::new(),
        node_name: node.to_string(),
        target: BodyPartTarget {
            damage_multiplier: 1.0,
            health_percent: 50,
            to_hit_chance: 75,
            actor_value: 25,
            explodable_chance: 0,
        },
        chance,
        condition_percent: 0.8,
    }
}

fn weapon() -> WeaponAttack {
    WeaponAttack {
        base_damage: 4.0,
        weapon_type: 5,
        condition: 1.0,
        skill_av: 41,
        ammo_bonus_field: 0.0,
        has_ammo: true,
        crit_damage: 0.0,
        crit_chance_mult: 0.0,
        projectiles_per_shot: 1,
        vats_ap_cost: 25.0,
        min_spread: 0.0,
        max_spread: 0.0,
        range_base: 0.0,
        range_max: 1000.0,
        reach: 0.0,
        is_fists_form: false,
        rating: 0.0,
        flags: 0,
        is_current_weapon: true,
        effect_scale: None,
    }
}

#[test]
fn vats_presenter_renders_limbs_and_queue() {
    let Some(mut vfs) = load_vfs() else { return };
    let target = VatsTargetInfo {
        ref_id: 0x00F0_0D01,
        base_id: FormId(0x0001_C5B7),
        name: "RadRoach".to_string(),
        position: Vec3::new(300.0, 0.0, 0.0),
        height: 40.0,
        distance: 300.0,
        bound_size: 90.0,
        parts: vec![
            part("Head", "Head", 0.45),
            part("Torso", "Torso", 0.85),
            part("Legs", "Legs", 0.65),
        ],
        parts_unresolved: false,
        health_ratio: 0.7,
    };
    let queue = vec![
        QueuedVatsAction {
            target_ref: target.ref_id,
            target_base: target.base_id,
            part: Some(target.parts[1].target),
            part_name: "Torso".to_string(),
            weapon: weapon(),
            ap_cost: 25.0,
            chance: 0.85,
            label: "RadRoach - Torso".to_string(),
        },
        QueuedVatsAction {
            target_ref: target.ref_id,
            target_base: target.base_id,
            part: Some(target.parts[0].target),
            part_name: "Head".to_string(),
            weapon: weapon(),
            ap_cost: 25.0,
            chance: 0.45,
            label: "RadRoach - Head".to_string(),
        },
    ];
    let anchors = vec![
        Some((640.0, 300.0)),
        Some((640.0, 360.0)),
        Some((640.0, 420.0)),
    ];
    let targets = vec![target];
    let view = VatsView {
        targets: &targets,
        current_target: 0,
        current_part: 1,
        queue: &queue,
        ap_fraction: 25.0 / 75.0,
        hp_fraction: 0.9,
        limb_anchors: &anchors,
        target_head_anchor: Some((640.0, 280.0)),
        playing: false,
    };
    let mut presenter = VatsPresenter::new();
    let mut batch = TextBatch::default();
    assert!(
        presenter.render(&view, &mut batch, &mut vfs, 1280.0, 720.0),
        "VATSMenu のタイル提示が失敗した"
    );
    assert_eq!(presenter.limb_instance_count(), 3, "部位ブラケット実体は 3 件");
    assert_eq!(presenter.queue_instance_count(), 2, "予約列実体は 2 件");
    assert_eq!(presenter.limb_screen_rects.len(), 3);
    // ブラケット矩形は供給した投影点を中心に 256x128 で置かれる。
    assert_eq!(presenter.limb_screen_rects[1], (640.0 - 128.0, 360.0 - 64.0, 256.0, 128.0));
    assert!(
        !batch.vertices.is_empty(),
        "V.A.T.S. メニューの描画項目がバッチへ出ていない"
    );
}
