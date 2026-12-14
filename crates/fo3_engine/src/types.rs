//! ゲームデータ側の共有データ構造およびユーティリティ関数。
//!
//! 従来はビューアー側の `types` に、ウィンドウタイトル設定などの提示系と
//! 一緒に置かれていた。Step 8 S8-5 で loader 群を本クレートへ移送するに
//! あたり、ロード対象の指定 (`GameTarget`) とデータ解決用の純粋関数を
//! 本モジュールへ分離した。提示系 (CameraMode・ウィンドウタイトル・
//! 操作ガイド) はゲーム exe 側 (`fo3_game::types`) にある。
//! `GameTarget` は S8-8 で旧称 `ViewerTarget` から改めた。
//!
//! 参照元: Gamebryo 2.6 キャラクタパーツ合成, `references/openmw/components/esm4/loadlvli.cpp`

use std::collections::HashMap;

/// ゲームの起動・ロード対象の指定。
#[derive(Clone, Debug)]
pub enum GameTarget {
    Mesh(String),
    Cell(String),
    World(String, Option<(i32, i32)>),
    WorldGrids(String, Vec<(i32, i32)>),
    /// 単一スキンメッシュ + KF アニメーション再生モード
    Anim {
        nif_path: String,
        kf_path: String,
    },
    /// 人型アクター（全身パーツ合成: 頭部、胴体/衣装、右手、左手）+ KF アニメーション再生モード
    Actor {
        outfit_or_naked: String,
        kf_path: String,
    },
    /// 実機完全準拠のニューゲームモード (CG00: Vault 101 Infirmary 〜 CG04)
    NewGame {
        intro_movie: Option<String>,
        start_quest: u32,
        start_stage: u32,
    },
}

/// エディタ用配置マーカー（矢印、ボックス）や光線エフェクトメッシュ（真っ白な板になる）かどうかを判定。
pub fn is_editor_marker_or_effect(edid: &str, model: &str) -> bool {
    let lower_model = model.to_ascii_lowercase();
    let lower_edid = edid.to_ascii_lowercase();

    // エディタ専用マーカー (矢印 MarkerXHeading、不可視ドアマーカー等)
    if lower_model.contains("marker") || lower_edid.contains("marker") {
        return true;
    }
    // 環境光線・グローエフェクト (不透明ジオメトリ描画では真っ白な板として現れてしまうもの)
    // 注意: "ray" の部分一致は除去した (2026-12-04 全数調査の実測: ヒットした
    // 28 ベース全てが Ashtray/CafeteriaTray/XrayLightbox 等の実在オブジェクトで、
    // 光線プレーンは 1 件も無かった)。フィルタされた REFR の物理は
    // loader 側で物理専用アイテムとして別途構築される (原典は bhk データを
    // 名前で例外扱いしない)。
    if lower_model.contains("lightbeam")
        || lower_model.contains("glow")
        || lower_model.starts_with("effects\\")
        || lower_model.starts_with("effects/")
    {
        return true;
    }

    false
}

/// グール種族 (GhoulRace / GhoulGlowingOneRace) であるかを判定する。
/// 参照元: `references/openmw/components/esm4/loadrace.hpp`, Fallout 3 `Race` 定義
pub fn is_ghoul_race(race: fo3_esm::FormId) -> bool {
    race.0 == 0x00003B3E || race.0 == 0x000638EF
}

/// 人型アクターのパーツ NIF 相対パス一覧を取得する。
///
/// 頭部 (人間/グール別)、目 (左右)、歯 (上下)、舌、頭部装備 (帽子/ヘルメット等)、髪型 (指定時)、胴体/衣装、手 (手袋または男女別素手)、武器を過不足なく構成する。
/// 参照元: Gamebryo 2.6 キャラクタパーツ合成, `knowledge/actor_and_skin_mesh.md` (セクション 4.6, 4.7, 4.13)
pub fn get_actor_part_paths(
    is_female: bool,
    race: fo3_esm::FormId,
    body_path: &str,
    head_gear_path: Option<&str>,
    hand_gear_path: Option<&str>,
    weapon_path: Option<&str>,
    hair_path: Option<&str>,
    hide_hair: bool,
) -> Vec<String> {
    let (default_right_hand, default_left_hand) = if is_female {
        (
            "meshes\\characters\\_male\\femalerighthand.nif",
            "meshes\\characters\\_male\\femalelefthand.nif",
        )
    } else {
        (
            "meshes\\characters\\_male\\righthand.nif",
            "meshes\\characters\\_male\\lefthand.nif",
        )
    };
    let head_nif = if is_ghoul_race(race) {
        "meshes\\characters\\head\\headghoul.nif"
    } else {
        "meshes\\characters\\head\\headhuman.nif"
    };

    let mut parts = vec![
        head_nif.to_string(),
        "meshes\\characters\\head\\eyelright.nif".to_string(),
        "meshes\\characters\\head\\eyelleft.nif".to_string(),
        "meshes\\characters\\head\\teethlower.nif".to_string(),
        "meshes\\characters\\head\\teethupper.nif".to_string(),
        "meshes\\characters\\head\\tongue.nif".to_string(),
        body_path.to_string(),
    ];

    if let Some(hg) = head_gear_path {
        parts.push(hg.to_string());
    }

    if let Some(hg) = hand_gear_path {
        parts.push(hg.to_string());
    } else {
        parts.push(default_right_hand.to_string());
        parts.push(default_left_hand.to_string());
    }

    if let Some(wp) = weapon_path {
        parts.push(wp.to_string());
    }

    if !hide_hair {
        if let Some(hair) = hair_path {
            parts.push(hair.to_string());
        }
    }

    parts
}

/// レベルドアイテム (LVLI) を再帰的に展開し、含まれる具象アイテム FormID リストを収集する。
///
/// 循環参照を防ぐため訪問済みセット (visited) を使用し、キューによる幅優先探索 (BFS) で
/// ネストされたすべてのレベルドリストを末端の具象アイテム（防具、武器、弾薬等）まで完全に展開する。
/// 参照元: `references/openmw/components/esm4/loadlvli.cpp:57`, `inventory.hpp:38`
pub fn resolve_candidate_items(
    initial_items: &[fo3_esm::FormId],
    lvli_map: &HashMap<fo3_esm::FormId, fo3_esm::LvliRecord>,
) -> Vec<fo3_esm::FormId> {
    let mut result = Vec::new();
    let mut visited = std::collections::HashSet::new();
    let mut queue: std::collections::VecDeque<fo3_esm::FormId> =
        initial_items.iter().copied().collect();

    while let Some(item_id) = queue.pop_front() {
        if !visited.insert(item_id) {
            continue;
        }
        if let Some(lvli) = lvli_map.get(&item_id) {
            for entry in &lvli.entries {
                queue.push_back(entry.item);
            }
        } else {
            result.push(item_id);
        }
    }
    result
}
