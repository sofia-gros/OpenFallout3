//! VV-104 分離: 顔メッシュ組み立て (0x005923f0)。
//!
//! 根拠: 正典 staging ファイルの 0x005923f0 本体トレース。
//! イベント型は vv103_apply の ApplyEvent を共有する。

use crate::vv103_apply::ApplyEvent;

/// 原典 0x005923f0 のパーツ入力。
pub struct FaceMeshPart {
    /// メッシュファイル名 (長さ 0 は不可)
    pub mesh_name: Option<String>,
    /// テクスチャファイル名 (長さ 0 は不可)
    pub texture_name: Option<String>,
    pub part_name: String,
    pub geometry: Option<u32>,
    /// テクスチャ読み込みの結果 (得られた場合のみテクスチャ設定)
    pub tex_ref: Option<u32>,
    pub geometry_has_child: bool,
    /// プロパティ 3 の種別
    pub property3_type: Option<i32>,
    /// プロパティ 0 があるか
    pub has_property0: bool,
    /// プロパティ 2 (マテリアル) があるか
    pub has_material: bool,
    /// フラグ対象プロパティのフラグ値
    pub flagged_flags: u32,
    /// フラグ対象プロパティがあるか
    pub has_flagged: bool,
}

/// 原典 0x005923f0: 顔メッシュの組み立て。常時 true を返す。
/// 回転行列 (-1.5707964f) を作り、パーツ 0..8 を走査:
/// メッシュ/テクスチャのどちらかが無ければ skip。パス書式
/// (シーム) でメッシュパスを作る。パーツ 0 かつ全体フラグ
/// unkC0==0 なら低詳細名の二段確認 (0x0058cc20 相当)。
/// face_model はループ外変数: switch の 0 は全体条件で egt を
/// 作る/作らない、1 は常に作る、2..5 は無し、6/7 は case が無く
/// 前回値が残る。リセットは反復末尾の成功経路でのみ行われ、
/// モデル無し・形状取得失敗の skip では前回値が保持される。
/// 形状へパーツ名を設定 (SetName) し、パーツ 0/1 の形状を控える。
/// テクスチャは読み込み結果 (tex_ref) が得られた場合のみ、
/// 種別 7..=11 のプロパティへ SetTexture(0, tex_ref) する。
/// パーツ 3/4 はプロパティ 0 があれば除去し、無条件で新規追加。
/// パーツ 0/1 はマテリアルがあれば名前設定、無ければ生成→
/// 名前設定→追加。子要素があれば attachFirst で親分岐、無ければ
/// 回転設定後に第1親へ取付。種別 7..=11 のプロパティがあれば
/// 後処理。走査後: 全体があれば合成呼出、unk60 / unkB8&&unkBC で
/// 各組み立て呼出。追加パーツ列は要素が無い時点で終了し、
/// 各要素で読み込み (末尾引数 true) → 回転→第1親取付→ファイル
/// への形状登録→名前設定 (グローバル文字列) を行う。
/// load_model の第3引数はその末尾引数 (本体ループは false)。
#[allow(clippy::too_many_arguments)]
pub fn build_face_mesh(
    parts: &[FaceMeshPart],
    attach_first: bool,
    unk_c0_zero: bool,
    unk_b5: bool,
    global_flag: bool,
    has_global_pair: bool,
    call_variants: bool,
    call_extra_build: bool,
    extra_parts: &[Option<String>],
    extra_part_name: &str,
    format_mesh_path: &dyn Fn(&str) -> String,
    format_texture_path: &dyn Fn(&str) -> String,
    derive_lod: &mut dyn FnMut(&str) -> String,
    path_exists: &mut dyn FnMut(&str) -> bool,
    derive_egt: &mut dyn FnMut(&str) -> Option<String>,
    load_model: &mut dyn FnMut(&str, Option<&str>, bool) -> Option<u32>,
    events: &mut Vec<ApplyEvent>,
) -> bool {
    let mut first_geometry: Option<u32> = None;
    let mut second_geometry: Option<u32> = None;
    let mut face_model: Option<u32> = None;
    for i in 0..8usize {
        let part = &parts[i];
        let mesh_name = match &part.mesh_name {
            None => continue,
            Some(v) => v.clone(),
        };
        if part.texture_name.is_none() {
            continue;
        }
        let mut nif_path = format_mesh_path(&mesh_name);
        if unk_c0_zero && i == 0 {
            let low = derive_lod(&nif_path);
            if path_exists(&low) {
                nif_path = derive_lod(&nif_path);
            }
        }
        match i {
            0 => {
                let egt = if unk_b5 || global_flag { derive_egt(&nif_path) } else { None };
                face_model = load_model(&nif_path, egt.as_deref(), false);
            }
            1 => {
                let egt = derive_egt(&nif_path);
                face_model = load_model(&nif_path, egt.as_deref(), false);
            }
            2 | 3 | 4 | 5 => {
                face_model = load_model(&nif_path, None, false);
            }
            _ => {}
        }
        if face_model.is_none() {
            continue;
        }
        let geometry = match part.geometry {
            None => continue,
            Some(g) => g,
        };
        events.push(ApplyEvent::SetName(part.part_name.clone()));
        if i == 0 {
            first_geometry = Some(geometry);
        }
        if i == 1 {
            second_geometry = Some(geometry);
        }
        let texture_path = format_texture_path(part.texture_name.as_deref().unwrap_or(""));
        events.push(ApplyEvent::LoadTexture(texture_path, 0, 0));
        if let Some(tex_ref) = part.tex_ref {
            if matches!(part.property3_type, Some(t) if (7..=11).contains(&t)) {
                events.push(ApplyEvent::SetTexture(0, tex_ref));
            }
        }
        if i == 4 || i == 3 {
            if part.has_property0 {
                events.push(ApplyEvent::RemoveProperty0(geometry));
            }
            events.push(ApplyEvent::AddProperty0(geometry));
        }
        if i == 0 || i == 1 {
            if part.has_material {
                events.push(ApplyEvent::NameMaterial(geometry));
            } else {
                events.push(ApplyEvent::CreateMaterial(geometry));
            }
        }
        if part.geometry_has_child {
            if attach_first {
                events.push(ApplyEvent::ApplyNode(geometry, 0, 1));
                if part.has_flagged {
                    let mut flags = part.flagged_flags;
                    if flags & 2 != 0 {
                        events.push(ApplyEvent::SetFlagBit(38, false));
                    }
                    flags &= !2;
                    let _ = flags;
                }
            } else {
                events.push(ApplyEvent::ApplyNode(geometry, 1, 1));
            }
        } else {
            events.push(ApplyEvent::ApplyNode(geometry, 0, 1));
        }
        if matches!(part.property3_type, Some(t) if (7..=11).contains(&t)) {
            events.push(ApplyEvent::UpdateProperty);
        }
        // 成功経路の末尾でのみモデル/テクスチャ/形状をクリアする
        face_model = None;
    }
    if has_global_pair && first_geometry.is_some() && second_geometry.is_some() {
        events.push(ApplyEvent::SetBase(9, first_geometry.unwrap_or(0)));
    }
    if call_variants {
        events.push(ApplyEvent::SetBase(10, 0));
    }
    if call_extra_build {
        events.push(ApplyEvent::SetBase(11, 0));
    }
    for extra in extra_parts {
        // 要素が無い時点で列は終了 (後続は処理しない)
        let extra = match extra {
            None => break,
            Some(v) => v,
        };
        let nif_path = format_mesh_path(extra);
        if let Some(model) = load_model(&nif_path, None, true) {
            events.push(ApplyEvent::ApplyNode(model, 0, 1));
            events.push(ApplyEvent::RegisterGeometry(model));
            events.push(ApplyEvent::SetName(extra_part_name.to_string()));
        }
    }
    true
}
