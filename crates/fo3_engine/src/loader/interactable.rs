//! セル内配置参照 (REFR) からインタラクト可能オブジェクト (`InteractableObject`) を抽出・判定するモジュール。
//!
//! 参照元: Fallout 3 インタラクション仕様, `references/nifskope/`

use fo3_esm::{BaseObjectInfo, RefrRecord};

use crate::interact::{InteractableKind, InteractableObject};

/// 配置参照とベースオブジェクト情報から、インタラクト可能な 3D オブジェクトを解決する。
pub fn try_resolve_interactable(
    refr: &RefrRecord,
    obj_info: &BaseObjectInfo,
    pos: glam::Vec3,
    cell_id: u32,
) -> Option<InteractableObject> {
    // XPRM トリガーボリューム（CG01DadTrigger 等）は歩行侵入（OnTriggerEnter）
    // 専用であり、クロスヘア / E キー作動の対象ではない。ここを登録すると
    // プレイペン内の SPECIAL 本等の手前で E キー入力を吸い取ってしまう。
    if refr.primitive.is_some() {
        return None;
    }

    let kind_opt = if refr.teleport.is_some() || obj_info.record_type == fo3_esm::types::REC_DOOR {
        Some((
            InteractableKind::Door {
                teleport: refr.teleport.clone(),
                lock: refr.lock,
                is_open: false,
            },
            140.0,
            50.0,
        ))
    } else if obj_info.record_type == fo3_esm::types::REC_CONT {
        Some((
            InteractableKind::Container {
                form_id: refr.base_object.0,
                lock: refr.lock,
                is_open: false,
            },
            60.0,
            45.0,
        ))
    } else if obj_info.record_type == fo3_esm::types::REC_ALCH
        || obj_info.record_type == fo3_esm::types::REC_WEAP
        || obj_info.record_type == fo3_esm::types::REC_ARMO
        || obj_info.record_type == fo3_esm::types::REC_BOOK
        || obj_info.record_type == fo3_esm::types::REC_MISC
        || obj_info.record_type == fo3_esm::types::REC_AMMO
        || obj_info.record_type == fo3_esm::types::REC_KEYM
        || obj_info.record_type == fo3_esm::types::REC_NOTE
    {
        Some((
            InteractableKind::Item {
                form_id: refr.base_object.0,
            },
            20.0,
            35.0,
        ))
    } else if obj_info.record_type == fo3_esm::types::REC_FURN {
        Some((
            InteractableKind::Furniture {
                form_id: refr.base_object.0,
            },
            60.0,
            45.0,
        ))
    } else if obj_info.record_type == fo3_esm::types::REC_TERM {
        Some((
            InteractableKind::Terminal {
                form_id: refr.base_object.0,
                lock: refr.lock,
            },
            80.0,
            40.0,
        ))
    } else if obj_info.record_type == fo3_esm::types::REC_ACTI
        || obj_info.record_type == fo3_esm::types::REC_TACT
    {
        // 表示名も 3D モデルも持たない不可視スクリプト用 ACTI は
        // クロスヘア作動対象にしない（SPECIAL 本などの手前で遮蔽するのを防止）。
        if obj_info.full_name.is_empty() && obj_info.model.is_empty() {
            return None;
        }
        // TACT (会話アクティベーター) も作動対象。会話の開始は
        // perform_interact 側が talking activator actor を見て
        // 行う (インターコム等)。
        Some((
            InteractableKind::Activator {
                form_id: refr.base_object.0,
            },
            100.0,
            45.0,
        ))
    } else {
        None
    };

    let (kind, height, radius) = kind_opt?;
    // 表示名はベースフォームの FULL が正典 (原典の作動プロンプトは
    // FULL を表示する。例: プレイペンゲートのベース DOOR
    // `CG01PlayPenGateNew` の FULL は "Gate Door")。FULL が無い
    // レコードだけ、従来どおり EDID (配置側 → ベース側) へ落とす。
    // 旧実装は FULL を一切読まず、常に配置 EDID を表示名へ入れていた
    // ため、実機で "[E] 開く - CG01PlaypenGateREF" と編集用 ID が
    // そのまま表示されるバグだった。
    let name = if !obj_info.full_name.is_empty() {
        obj_info.full_name.clone()
    } else if !refr.edid.is_empty() {
        refr.edid.clone()
    } else {
        obj_info.edid.clone()
    };

    Some(InteractableObject {
        cell_id: Some(cell_id),
        form_id: refr.form_id.0,
        base_id: refr.base_object.0,
        edid: refr.edid.clone(),
        name,
        position: pos,
        height,
        radius,
        kind,
    })
}
