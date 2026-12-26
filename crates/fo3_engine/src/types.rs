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

/// エディタ用配置マーカー（矢印、ボックス）かどうかを判定する。
///
/// 歴史的経緯: 旧実装は光線・グロー等の実在エフェクトも除外していた
/// が、これは「NiTexturingProperty 未パースで白板になる」「ブレンド
/// 係数を消費せず不透明描画になる」描画側の不備への回避策だった。
/// 描画機構側が是正された (SEAMS S-RND-1/2/3 解消) ため、除外対象は
/// 原典でも不可視なエディタマーカーのみに戻す。実測 (Vault101 系
/// 全数走査): 旧フィルタの除外 738 件中 460 件が実在の視覚効果
/// (グロー面、ライトダスト、ライトビーム、電弧、煙、KlaxonGlow 等)
/// で、本来描画されるべきものだった。
/// 注意: "ray" の部分一致は除去済み (2026-12-04 全数調査の実測:
/// ヒットした 28 ベース全てが Ashtray/CafeteriaTray/XrayLightbox 等
/// の実在オブジェクト)。フィルタされた REFR の物理は loader 側で
/// 物理専用アイテムとして別途構築される (原典は bhk データを
/// 名前で例外扱いしない)。
pub fn is_editor_marker_or_effect(edid: &str, model: &str) -> bool {
    let lower_model = model.to_ascii_lowercase();
    let lower_edid = edid.to_ascii_lowercase();

    // エディタ専用マーカー (矢印 MarkerXHeading、不可視ドアマーカー等)
    lower_model.contains("marker") || lower_edid.contains("marker")
}

/// グール種族 (GhoulRace / GhoulGlowingOneRace) であるかを判定する。
/// 参照元: `references/openmw/components/esm4/loadrace.hpp`, Fallout 3 `Race` 定義
pub fn is_ghoul_race(race: fo3_esm::FormId) -> bool {
    race.0 == 0x00003B3E || race.0 == 0x000638EF
}

/// RACE レコードの頭部部位 INDX の意味 (実データ実測: Fallout3.esm 全 RACE)。
///
/// 0=頭、1=耳 (モデル無し、頭メッシュの一部として描画)、2=口、3=下歯、
/// 4=上歯、5=舌、6=左目、7=右目。各部位のモデルは RACE の性別別
/// head_parts リスト (NAM0..NAM1 区間) が MODL で与える。
/// 参照元: `crates/fo3_esm/src/records/race.rs` の実測レイアウト、
/// `knowledge/actor_and_skin_mesh.md` (セクション 4.7)
pub mod head_part_index {
    /// 頭部外皮
    pub const HEAD: u32 = 0;
    /// 口腔
    pub const MOUTH: u32 = 2;
    /// 下歯
    pub const TEETH_LOWER: u32 = 3;
    /// 上歯
    pub const TEETH_UPPER: u32 = 4;
    /// 舌
    pub const TONGUE: u32 = 5;
    /// 左眼球
    pub const EYE_LEFT: u32 = 6;
    /// 右眼球
    pub const EYE_RIGHT: u32 = 7;
}

/// RACE レコードの頭部部位リストから、性別に応じた頭部パーツの
/// VFS パス一覧 (INDX 昇順、モデルを持つ部位のみ) を解決する。
///
/// MODL は `meshes\` 基準の相対パスのため、接頭辞を付けて返す。
/// 原典は TESRace の部位リストからそのまま部位メッシュを組み立てる
/// (Gamebryo 2.6 BSFaceGen 系の頭部合成)。
/// 参照元: 実データ実測 (Caucasian / Ghoul 等の head_parts)、
/// `knowledge/actor_and_skin_mesh.md` (セクション 4.7, 4.8)
pub fn race_head_part_models(race: &fo3_esm::RaceRecord, is_female: bool) -> Vec<String> {
    let list = if is_female {
        &race.head_parts.female
    } else {
        &race.head_parts.male
    };
    let mut entries: Vec<&fo3_esm::RacePartEntry> =
        list.iter().filter(|e| e.model.is_some()).collect();
    entries.sort_by_key(|e| e.index);
    entries
        .iter()
        .map(|e| format!("meshes\\{}", e.model.as_deref().unwrap_or("")))
        .collect()
}

/// RACE レコードの頭部部位リストから頭 (INDX 0) のモデルパスを解決する。
///
/// 頭モデルは FaceGen モーフ (EGM/EGT) の基底名でもある。
/// 参照元: 実データ実測 (Fallout3.esm 全 RACE の head_parts)
pub fn race_head_model(race: &fo3_esm::RaceRecord, is_female: bool) -> Option<String> {
    let list = if is_female {
        &race.head_parts.female
    } else {
        &race.head_parts.male
    };
    list.iter()
        .find(|e| e.index == head_part_index::HEAD)
        .and_then(|e| e.model.as_ref())
        .map(|m| format!("meshes\\{}", m))
}

/// 種族レコードが無い経路のフォールバック頭モデル。
///
/// `get_actor_part_paths` のフォールバック部位列が使う頭 NIF と同一
/// (グールは HeadGhoul、それ以外は HeadHuman。性別で分けないのは
/// フォールバック部位列の既存実測どおり)。
pub fn fallback_head_model(race: fo3_esm::FormId) -> &'static str {
    if is_ghoul_race(race) {
        "meshes\\characters\\head\\headghoul.nif"
    } else {
        "meshes\\characters\\head\\headhuman.nif"
    }
}

/// 頭モデルパスから FaceGen モーフファイル (EGM/EGT) のパスを導出する。
///
/// 原典 FaceGen は頭 NIF と同名 (拡張子のみ .egm / .egt) のモーフを
/// 対で読み込む。旧実装が使っていた `headmale.egm` / `headmale.egt`
/// は出荷データに存在しない (男性の頭は HeadHuman が基底名)。
/// 参照元: 実データ実測 (Fallout3.esm 全 22 種族 × 男女の頭モデルに
/// ついて、導出先が Fallout - Meshes.bsa に全件存在することを確認)
pub fn facegen_morph_paths(head_model_path: &str) -> (String, String) {
    let stem = match head_model_path.rsplit_once('.') {
        Some((stem, _)) => stem,
        None => head_model_path,
    };
    (format!("{}.egm", stem), format!("{}.egt", stem))
}

/// 人型アクターのパーツ NIF 相対パス一覧を取得する。
///
/// 頭部部位 (頭・口・歯・舌・両目) は `head_part_models` (RACE レコード
/// から解決した実データ) を優先し、無い場合のみ実在ファイル名による
/// フォールバック表 (Caucasian 成人パターン、BSA 実測で存在確認済み)
/// を使う。それに頭部装備 (帽子/ヘルメット等)、髪型 (指定時)、
/// 胴体/衣装、手 (手袋または男女別素手)、武器を構成する。
/// 参照元: Gamebryo 2.6 キャラクタパーツ合成, `knowledge/actor_and_skin_mesh.md` (セクション 4.6, 4.7, 4.13)
pub fn get_actor_part_paths(
    is_female: bool,
    race: fo3_esm::FormId,
    head_part_models: Option<&[String]>,
    body_path: &str,
    head_gear_path: Option<&str>,
    left_hand_gear_path: Option<&str>,
    right_hand_gear_path: Option<&str>,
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
    // 頭部部位: RACE 解決済みモデル列があればそれをそのまま使う
    // (頭・口・下歯・上歯・舌・左目・右目の INDX 順)。
    // 無い場合のフォールバックは BSA 実測で存在する実ファイル名
    // (種族レコードを持たないプレビュー経路用)。グールの目・歯・舌は
    // 人間用と共通 (実データ: Ghoul 種族の head_parts も人間用を指定)。
    let mut parts: Vec<String> = match head_part_models {
        Some(models) if !models.is_empty() => models.to_vec(),
        _ => {
            let head_nif = fallback_head_model(race);
            let (eye_left, eye_right) = if is_female {
                (
                    "meshes\\characters\\head\\eyelefthumanfemale.nif",
                    "meshes\\characters\\head\\eyerighthumanfemale.nif",
                )
            } else {
                (
                    "meshes\\characters\\head\\eyelefthuman.nif",
                    "meshes\\characters\\head\\eyerighthuman.nif",
                )
            };
            vec![
                head_nif.to_string(),
                "meshes\\characters\\head\\mouthhuman.nif".to_string(),
                "meshes\\characters\\head\\teethlowerhuman.nif".to_string(),
                "meshes\\characters\\head\\teethupperhuman.nif".to_string(),
                "meshes\\characters\\head\\tonguehuman.nif".to_string(),
                eye_left.to_string(),
                eye_right.to_string(),
            ]
        }
    };
    parts.push(body_path.to_string());

    if let Some(hg) = head_gear_path {
        parts.push(hg.to_string());
    }

    // 手: 原典のバイペッド装備は左右の手が独立スロット (ARMO の BMDT
    // フラグ FO3_LEFT_HAND / FO3_RIGHT_HAND)。装備の無い側は素手を残し、
    // 装備のある側だけをそのモデルで置き換える (例: PipBoyGlove は
    // 左手のみの装備で、右手は素手のまま)。左右同一モデルの両手装備は
    // 1 回だけ追加する。
    let right_hand = right_hand_gear_path.unwrap_or(default_right_hand);
    let left_hand = left_hand_gear_path.unwrap_or(default_left_hand);
    parts.push(right_hand.to_string());
    if left_hand != right_hand {
        parts.push(left_hand.to_string());
    }

    if let Some(wp) = weapon_path {
        parts.push(wp.to_string());
    }

    if !hide_hair {
        if let Some(hair) = hair_path {
            let lower = hair.to_ascii_lowercase();
            let full = if lower.starts_with("meshes\\") || lower.starts_with("meshes/") {
                hair.to_string()
            } else {
                format!("meshes\\{}", hair.replace('/', "\\"))
            };
            parts.push(full);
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
