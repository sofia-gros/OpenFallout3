//! HUD 分岐 (Compass / Info / EnemyHealth / SneakMeter) の状態供給。
//!
//! S-HUD-1 (b)(d)(e)(m) の中核側配線。提示 (タイル駆動) は
//! 殻側 `fo3_game::hud_presenter` の分岐サブモジュールが担い、
//! 本モジュールは「状態は実在するが殻へ届いていない」値の
//! 受け渡しだけを持つ。
//!
//! 参照元:
//! - `menus/main/hud_main_menu.xml` / `menus/prefabs/hudtemplates.xml`
//!   / `menus/prefabs/CompassIcon.xml` / `menus/prefabs/text_box.xml`
//!   (いずれも Fallout - Misc.bsa 実測): 分岐寸法・テンプレート・
//!   トレイト契約 (_Heading はコンパスピクセル、_Distance、
//!   _PCButtonText、_SneakVisible / _SneakLevel)。
//! - アクティベート動詞: GMST `sTargetType*`。出荷 Fallout3.esm に
//!   sTargetType* レコードは存在しない (全 GMST 実測で確認) ため、
//!   原典 exe の GameSetting 登録既定値 (f3_decomp
//!   `f3blk_00cc0000_o2.cpp` の FUN_00403100 登録列) がそのまま
//!   実効値になる。ESM 側にレコードがあればそちらを優先する。
//! - 体力割合: SCDA fn 431 GetHealthPercentage の規約
//!   (fo3_script::scda: AV ストア未記録 = 満タン、記録時は
//!   現在値 / 既定最大 100)。プレイヤー供給 ([`super::player_vitals`])
//!   と同じ二重ストア読み取り規約を任意参照へ一般化する。
//! - 方位: 北 (+Y) 基準・時計回り (スクリプト VM の heading
//!   規約、`script_pos_sync` の atan2(dx, dy) と同一)。

use fo3_esm::{FormId, GmstValue};
use glam::Vec3;

use crate::interact::InteractableKind;
use crate::GameState;

/// 任意参照の AV を読む ([`super::player_av`] の一般化)。
/// `actor_values_by_index` を優先し、無ければ locals ミラー
/// (`{ref}.av.<名前小文字>`) を引く。どちらにも無ければ None。
fn actor_av(game: &GameState, id: FormId, index: u32, name: &str) -> Option<f32> {
    if let Some(v) = game
        .vm
        .actor_values_by_index
        .get(&id)
        .and_then(|m| m.get(&(index as u16)))
    {
        return Some(*v as f32);
    }
    let key = format!("{:08X}.av.{}", id.0, name);
    game.vm.locals.get(&key).map(|v| *v as f32)
}

/// GMST 文字列を読む。キーは大文字化した EDID (read_gmst_map の
/// 格納規約)。文字列でない・無い場合は None。
fn gmst_string(game: &GameState, edid: &str) -> Option<String> {
    match game.master_context.gmst_map.get(edid) {
        Some(GmstValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

/// アクティベート動詞を解決する。ESM の GMST レコードを優先し、
/// 無ければ原典 exe の登録既定値 (モジュール冒頭参照) を使う。
fn target_type_verb(game: &GameState, edid: &str, exe_default: &str) -> String {
    gmst_string(game, edid).unwrap_or_else(|| exe_default.to_string())
}

// ---------------------------------------------------------------------------
// Info 分岐 (b): クロスヘア対象の操作プロンプト
// ---------------------------------------------------------------------------

/// Info 分岐へ供給するプロンプト (動詞 + 対象名)。
///
/// 原典の Info 分岐 (hud_main_menu.xml の justify_center_hotrect、
/// prefabs/text_box.xml の実体) は、キー名 (PCShortcutLabel =
/// `_PCButtonText`、殻の入力管理が供給) と本文 (button_text =
/// hotrect の `string`) の 2 要素で構成される。本構造体は本文側:
/// `sTargetType*` 動詞と対象の表示名 (FULL、無ければ EDID) の
/// 合成。対象が無いフレームでは提示側が分岐ごと隠す。
#[derive(Debug, Clone, PartialEq)]
pub struct HudInfoPrompt {
    /// プロンプト本文 ("{動詞} {対象名}")。
    pub label: String,
    /// 施錠中（赤色表示 `&hudalt;`）かどうか。
    pub is_locked: bool,
}

/// クロスヘアが捉えている対象から Info プロンプトを組む。
///
/// 動詞の対応 (sTargetType* テーブルが根拠。テーブルに無い動詞は
/// 原典にも存在しない):
/// - ドア (施錠・開閉・遷移を問わない): sTargetTypeOpenDoor
/// - コンテナ: sTargetTypeOpen
/// - アクター生存: sTargetTypeTalk / 死体: sTargetTypeOpen
///   (死体の中身を開く操作。テーブルに探索系の動詞は無い)
/// - アイテム: sTargetTypeTake
/// - アクティベーター / ターミナル: sTargetTypeActivate
///   (家具の Sit / Sleep 等への細分はベースレコード種別が要り、
///   現行の対象種別には含まれない — SEAMS.md S-HUD-1 (b) 残件)
pub fn hud_info_prompt(game: &GameState) -> Option<HudInfoPrompt> {
    let obj = game.focused_interactable.as_ref()?;
    let verb = match &obj.kind {
        InteractableKind::Door { .. } => target_type_verb(game, "STARGETTYPEOPENDOOR", "Open"),
        InteractableKind::Container { .. } => target_type_verb(game, "STARGETTYPEOPEN", "Open"),
        InteractableKind::Actor {
            base_form_id,
            is_dead,
            ..
        } => {
            if *is_dead {
                target_type_verb(game, "STARGETTYPEOPEN", "Open")
            } else if game
                .master_context
                .creature_map
                .contains_key(&FormId(*base_form_id))
            {
                return None;
            } else {
                target_type_verb(game, "STARGETTYPETALK", "Talk")
            }
        }
        InteractableKind::Item { .. } => target_type_verb(game, "STARGETTYPETAKE", "Take"),
        InteractableKind::Activator { .. } | InteractableKind::Terminal { .. } => {
            target_type_verb(game, "STARGETTYPEACTIVATE", "Activate")
        }
        InteractableKind::Furniture { .. } => target_type_verb(game, "STARGETTYPESIT", "Sit"),
    };
    let name = if !obj.name.is_empty() {
        obj.name.clone()
    } else {
        obj.edid.clone()
    };
    let is_locked = matches!(
        &obj.kind,
        InteractableKind::Door { lock: Some(_), .. }
            | InteractableKind::Container { lock: Some(_), .. }
            | InteractableKind::Terminal { lock: Some(_), .. }
    );
    Some(HudInfoPrompt {
        label: format!("{verb} {name}"),
        is_locked,
    })
}

// ---------------------------------------------------------------------------
// EnemyHealth 分岐 (d): クロスヘア対象アクターの体力
// ---------------------------------------------------------------------------

/// EnemyHealth 分岐へ供給する対象アクターの体力。
#[derive(Debug, Clone, PartialEq)]
pub struct HudEnemyHealth {
    /// 対象の表示名 (FULL、無ければ EDID)。
    pub name: String,
    /// 体力の割合 (0.0..=1.0)。fn 431 規約 (未記録 = 満タン)。
    pub fraction: f32,
}

/// クロスヘアが生存アクターを捉えている間だけ EnemyHealth を組む。
///
/// 体力は AV ストア (Health = AV 16) を fn 431 と同じ規約で読む。
/// 戦闘側の体力コピー (`combat::ActorCombatState`) と AV ストアの
/// 同期は既存シーム (S16 系) のままで、本関数はストアの現在値を
/// そのまま供給する ([`super::player_vitals`] と同じ立場)。
pub fn hud_enemy_health(game: &GameState) -> Option<HudEnemyHealth> {
    let obj = game.focused_interactable.as_ref()?;
    let InteractableKind::Actor {
        form_id, is_dead, ..
    } = &obj.kind
    else {
        return None;
    };
    if *is_dead {
        return None;
    }
    let current = actor_av(game, FormId(*form_id), 16, "health").unwrap_or(100.0);
    let fraction = if current <= 0.0 {
        0.0
    } else {
        (current / 100.0).clamp(0.0, 1.0)
    };
    let name = if !obj.name.is_empty() {
        obj.name.clone()
    } else {
        obj.edid.clone()
    };
    Some(HudEnemyHealth { name, fraction })
}

// ---------------------------------------------------------------------------
// Compass 分岐 (m): 方位帯とアイコン群
// ---------------------------------------------------------------------------

/// コンパス帯の全幅 (ピクセル)。CompassIcon.xml の _Heading 契約
/// (「コンパス幅ピクセル基準」) の幅そのもの: 出荷帯テクスチャ
/// `Interface\HUD\glow_hud_comp_direction_strip.dds` の実測幅
/// (帯 1 枚 = 360° 全周)。
pub const COMPASS_WIDTH_PX: f32 = 1024.0;

/// コンパスアイコンの種別 (hudtemplates.xml のテンプレート対応)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompassMarkKind {
    /// 発見 / 表示中のマップマーカー
    /// (template_compass_icon_marker)。
    MapMarker,
    /// 近傍のアクター (template_compass_npc_icon_group /
    /// compass_npc_icon)。
    Npc,
}

/// コンパスアイコン 1 件分の供給値。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompassMark {
    /// プレイヤー方位を中心とした相対方位 (コンパスピクセル)。
    /// CompassIcon.xml の _Heading へそのまま供給する値で、
    /// 帯の可視窓 (345px) の外は提示側が隠す (原典は clips)。
    pub heading_px: f32,
    /// 対象までの距離 (ゲーム単位)。_Distance へ供給する。
    pub distance: f32,
    /// アイコン種別。
    pub kind: CompassMarkKind,
}

/// Compass 分岐へ供給する方位とアイコン列。
#[derive(Debug, Clone, PartialEq)]
pub struct HudCompass {
    /// プレイヤーの絶対方位 (度、北 = 0・時計回り)。
    pub heading_deg: f32,
    /// アイコン列 (マップマーカー → NPC の順)。
    pub marks: Vec<CompassMark>,
}

/// 方向ベクトルから方位角 (度、北 = 0・時計回り、0..360) を得る。
/// スクリプト VM の heading 規約 (atan2(dx, dy)) と同一。
fn heading_deg_of(dir: Vec3) -> f32 {
    dir.x.atan2(dir.y).to_degrees().rem_euclid(360.0)
}

/// 相対方位 (度) を -180..180 へ畳む。
fn wrap_relative_deg(deg: f32) -> f32 {
    let d = deg.rem_euclid(360.0);
    if d > 180.0 {
        d - 360.0
    } else {
        d
    }
}

/// コンパス供給値を組む。`actor_positions` は殻がシーンから渡す
/// 実位置列 (配置参照 FormID とワールド座標) で、NPC アイコンは
/// AI 管理下のアクターに限る (シーンに居る = 現在セル周辺のみが
/// 渡るため、表示範囲はロード済み範囲で自ずと限られる)。
///
/// マップマーカーの抽出規則は `ScriptVm::visible_map_markers`
/// (表示中または発見済み、無効化されていない) と同じで、文脈の
/// 絞り込みだけ分岐側で行う: 屋内では同一セルのマーカーのみ、
/// 屋外では屋外マーカーのみ (マーカーの所属セル / 屋内外は
/// VmMapMarker の記録値)。
///
/// クエスト目標アイコン (template_compass_icon_quest) は供給元が
/// 無い: クエスト目標 (QOBJ) の目標参照は fo3_esm 側で未解析
/// (SEAMS.md S-HUD-1 (m) 残件)。
pub fn hud_compass(game: &GameState, actor_positions: &[(u32, Vec3)]) -> HudCompass {
    let player_pos = game.player.character_controller.feet_position();
    let heading_deg = heading_deg_of(game.player.player_camera.forward_vector());
    let px_per_deg = COMPASS_WIDTH_PX / 360.0;
    let mut marks = Vec::new();
    let mut push = |target: Vec3, kind: CompassMarkKind| {
        let delta = target - player_pos;
        let distance = delta.length();
        let rel = wrap_relative_deg(heading_deg_of(delta) - heading_deg);
        marks.push(CompassMark {
            heading_px: rel * px_per_deg,
            distance,
            kind,
        });
    };

    // マップマーカー (visible_map_markers と同じ可視規則)。
    let vm = &game.vm;
    let interior = game
        .current_cell
        .as_ref()
        .filter(|c| c.is_interior())
        .map(|c| c.form_id);
    for (id, marker) in &vm.map_markers {
        if vm.disabled_objects.contains(id)
            || !(vm.all_map_markers_shown
                || vm.shown_map_markers.contains(id)
                || vm.discovered_map_markers.contains(id))
        {
            continue;
        }
        match interior {
            Some(cell) => {
                if marker.cell_id != cell {
                    continue;
                }
            }
            None => {
                if marker.is_interior {
                    continue;
                }
            }
        }
        push(
            Vec3::from_array(marker.position),
            CompassMarkKind::MapMarker,
        );
    }

    // NPC アイコン: AI 管理下かつシーンに実位置がある生存
    // アクター (死亡状態は AiManager が保持する)。
    for (fid, pos) in actor_positions {
        let id = FormId(*fid);
        if game.ai.actors.contains_key(&id) && !game.ai.is_dead(id) {
            push(*pos, CompassMarkKind::Npc);
        }
    }

    HudCompass { heading_deg, marks }
}

// ---------------------------------------------------------------------------
// SneakMeter 分岐 (e): 隠密状態
// ---------------------------------------------------------------------------

/// SneakMeter 分岐へ供給する隠密状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudSneak {
    /// プレイヤーがしゃがんでいるか (PlayerCamera の保持状態)。
    /// 分岐の表示条件そのもの (原典はコードが _SneakVisible を
    /// 駆動する)。
    pub sneaking: bool,
    /// 検知レベル (原典の _SneakLevel、0.0 = 未検知)。
    ///
    /// 検知モデル (視覚・聴覚・隠密の相互作用) は未実装
    /// (SEAMS.md S-npc-detection) のため、現状は検知者が存在
    /// しえず常に未検知 = 0.0 を供給する。検知モデルの実装時に
    /// 本関数の供給へ差し替える。
    pub level: f32,
}

/// 隠密状態を組む (02節 M4 是正: `detection` モジュール算出の検知レベルを供給)。
pub fn hud_sneak(game: &GameState) -> HudSneak {
    HudSneak {
        sneaking: game.player.player_camera.is_sneaking,
        level: game.ai.player_detection_level.clamp(0.0, 1.0),
    }
}
