//! VV-103 下書き: FaceGen テクスチャ適用と顔メッシュ組み立て。
//!
//! 根拠: 正典 staging ファイルの 0x00591330 / 0x005923f0 本体トレース。
//! 検索・読み込み・型確認は名前つきシームとして分離し、ループの
//! 継続条件・分岐・呼出順序をイベント列で再現する。ロックは基盤層。

/// 適用操作のイベント。
#[derive(Debug, Clone, PartialEq)]
pub enum ApplyEvent {
    /// パスの初期化 (各反復の先頭)
    ResetPath,
    /// ノードのクリア (対象)
    ClearNode(u32),
    /// ベーステクスチャの更新呼出 (モデル)
    UpdateBase(u32),
    /// テクスチャ読み込み (パス, a, b)
    LoadTexture(String, i32, i32),
    /// マップ設定 (スロット, 対象)
    SetMap(u32, u32),
    /// フラグビット設定 (ビット, 値)
    SetFlagBit(u32, bool),
    /// ベース設定 (スロット, 対象)
    SetBase(u32, u32),
    /// アルファ設定 (値)
    SetAlpha(f32),
    /// 色の設定 (r,g,b,a)
    SetColor(f32, f32, f32, f32),
    /// プロパティ更新
    UpdateProperty,
    /// ノードへの適用 (対象, kind, flag)
    ApplyNode(u32, i32, i32),
    /// テクスチャ設定 (スロット, 対象)
    SetTexture(u32, u32),
    /// 対象への名前設定 (名前)
    SetName(String),
    /// プロパティ 0 の除去 (対象)
    RemoveProperty0(u32),
    /// プロパティ 0 の生成・追加 (対象)
    AddProperty0(u32),
    /// 既存マテリアルへの名前設定 (対象)
    NameMaterial(u32),
    /// マテリアル生成→名前設定→追加 (対象)
    CreateMaterial(u32),
    /// ファイルへの形状登録 (対象)
    RegisterGeometry(u32),
    /// ルートの後処理呼出 1 (末尾)
    RefreshRoot,
    /// ルートの後処理呼出 2 (末尾、状態つき)
    ApplyRootState,
}

/// 原典 0x00591330 のパーツ入力。
pub struct FacePartInput {
    /// モデル要素があるか (第1配列)
    pub has_model_entry: bool,
    /// テクスチャ要素があるか (第2配列)
    pub has_texture_entry: bool,
    /// ノードが見つかるか
    pub node_found: bool,
    /// モデル源があるか
    pub has_source: bool,
    /// モデルが得られるか (0x0058a8b0 相当の結果)
    pub model: Option<u32>,
    /// プロパティ 3 の種別 (無ければ None)
    pub property_type: Option<i32>,
    /// テクスチャ種別 (サブ要素の値)
    pub texture_kind: i32,
    /// マテリアルの既定マップが空か
    pub material_map_empty: bool,
    /// テクスチャパス (項目パス。第3配列のフルネームとは別)
    pub item_path: Option<String>,
    /// フルネーム (詳細パス構築の引数)
    pub full_name: String,
}

/// 原典 0x00591330 の子ノード入力。
pub struct FaceChildInput {
    /// 子の識別子
    pub id: u32,
    /// 子の名前 (インターン済み名前との同一性で比較)
    pub name: String,
    /// プロパティ 3 の種別
    pub property_type: Option<i32>,
}

/// 原典 0x00591330 の全体入力。
pub struct FaceApplyInput {
    /// 対象があるか
    pub has_ref: bool,
    /// データがあるか
    pub has_data: bool,
    /// 年齢パーセント (属性値の floor を char 化したもの)
    pub percent: i8,
    /// モード (詳細パス構築の引数)
    pub mode: i32,
    /// ベーステクスチャ配列があるか (size とポインタの合成条件)
    pub has_base_array: bool,
    /// ベーステクスチャが有効か (unkb4)
    pub base_enabled: bool,
    /// パーツ 8 個
    pub parts: Vec<FacePartInput>,
    /// ベーステクスチャ要素 (パーツごと)
    pub base_textures: Vec<Option<u32>>,
    /// 子ノード列
    pub children: Vec<Option<FaceChildInput>>,
    /// パック色 (0xRRGGBB 相当の並び: 下位バイトから r,g,b)
    pub packed_color: u32,
    /// 名前 1 (インターン済み)
    pub name1: String,
    /// 名前 2 (インターン済み)
    pub name2: String,
    /// 名前 3 (インターン済み)
    pub name3: String,
    /// 名前 4 (接頭辞比較用)
    pub name4: String,
    /// テクスチャ接頭辞 (グローバル文字列)
    pub texture_prefix: String,
    /// 既定テクスチャの識別子
    pub default_texture: u32,
}

/// 原典 0x00591330: FaceGen テクスチャの適用。
/// ref/data が無ければ (ロック解放だけして) 何もしない。
/// パーツ走査 (0..8): パス初期化 → 6/7 は skip → kind は 0/1 で 14、
/// 他は 1 (ループ外で保持され第2走査へ持ち越す) → 両要素・ノード・
/// 源・モデルが無ければ skip → ノードクリア → プロパティ 3 の種別が
/// 7..=11 でなければ skip → 詳細経路 (パーツ0・percent>=0・詳細パス
/// が作れた場合) と通常経路の分岐は本文どおり → テクスチャ有無で
/// マップ 0 とフラグ 0、または既定テクスチャ → base 有効かつ
/// kind==14 なら ベース/マップ 1・フラグ 10・アルファ・追加探索 →
/// クリアしノード適用と更新。子走査は名前 1/2 で flag=0、名前 4
/// 接頭辞 (大小区別なし) または名前 3 で色設定 (種別 7/11) を行う。
/// テクスチャパスはループ外の文字列で反復を跨いで保持され、
/// テクスチャ自体は各反復末尾でクリアされるため初期値は常に無し。
/// マップ 1 の代替値は専用関数の戻り (default_map シーム)。
/// 末尾にルートへの 2 呼出 (RefreshRoot / ApplyRootState) がある。
#[allow(clippy::too_many_arguments)]
pub fn apply_facegen_textures(
    input: &FaceApplyInput,
    detail_path: &mut dyn FnMut(i32, i8, &str) -> Option<String>,
    convert_path: &mut dyn FnMut(&str) -> String,
    find_extra: &mut dyn FnMut(&str) -> Option<String>,
    load_texture: &mut dyn FnMut(&str) -> Option<u32>,
    alpha_of: &mut dyn FnMut(u32) -> Option<f32>,
    default_map: &mut dyn FnMut() -> u32,
    events: &mut Vec<ApplyEvent>,
) {
    if !input.has_ref || !input.has_data {
        return;
    }
    let mut kind: i32 = 0;
    // テクスチャパスはループ外で保持し、項目パスが無い反復では
    // 前回の値で読み込みが行われる (正典のループ外文字列)
    let mut texture_path: Option<String> = None;
    for i in 0..8usize {
        events.push(ApplyEvent::ResetPath);
        if i == 6 || i == 7 {
            continue;
        }
        kind = if i == 0 || i == 1 { 14 } else { 1 };
        let part = &input.parts[i];
        if !part.has_model_entry || !part.has_texture_entry {
            continue;
        }
        if !part.node_found || !part.has_source {
            continue;
        }
        let model = match part.model {
            None => continue,
            Some(m) => m,
        };
        events.push(ApplyEvent::ClearNode(i as u32));
        let prop_type = part.property_type;
        let is_shader = matches!(prop_type, Some(t) if (7..=11).contains(&t));
        if !is_shader {
            continue;
        }
        let base_texture = if input.has_base_array && input.base_enabled {
            input.base_textures.get(i).copied().flatten()
        } else {
            None
        };
        let base_missing = !input.has_base_array || input.base_textures.get(i).copied().flatten().is_none();
        let mut loaded: Option<u32> = None;
        let mut detail_taken = false;
        if i == 0 && input.percent >= 0 {
            if let Some(detail) = detail_path(input.mode, input.percent, &part.full_name) {
                detail_taken = true;
                if base_missing {
                    events.push(ApplyEvent::UpdateBase(model));
                }
                loaded = load_texture(&detail);
                events.push(ApplyEvent::LoadTexture(detail.clone(), 1, 1));
                texture_path = Some(convert_path(&detail));
            }
        }
        if !detail_taken {
            if base_missing {
                events.push(ApplyEvent::UpdateBase(model));
            }
            if let Some(item) = &part.item_path {
                texture_path = Some(format!("{}{}", input.texture_prefix, item));
            }
        }
        // テクスチャの初期値は常に無し (前反復末尾でクリア済み)。
        // 本関数内の読み込みでのみ設定される
        let mut texture: Option<u32> = None;
        if let Some(path) = &texture_path {
            texture = load_texture(path);
            events.push(ApplyEvent::LoadTexture(path.clone(), 1, 1));
        }
        if let Some(tex) = texture {
            events.push(ApplyEvent::SetMap(0, tex));
            let flag = part.texture_kind == 5 || part.texture_kind == 6 || part.texture_kind == 1;
            events.push(ApplyEvent::SetFlagBit(0, flag));
        } else if part.material_map_empty {
            events.push(ApplyEvent::SetMap(0, input.default_texture));
        }
        if input.base_enabled && kind == 14 {
            events.push(ApplyEvent::SetBase(1, base_texture.unwrap_or(0)));
            // loaded が無ければ専用関数の戻りを使う (0 で代替しない)
            events.push(ApplyEvent::SetMap(1, loaded.unwrap_or_else(|| default_map())));
            events.push(ApplyEvent::SetFlagBit(10, true));
            if let Some(alpha) = alpha_of(i as u32) {
                if alpha < 1.0 {
                    events.push(ApplyEvent::SetAlpha(4.0));
                }
            }
            if let Some(path) = &texture_path {
                if let Some(found) = find_extra(path) {
                    let extra = load_texture(&found);
                    events.push(ApplyEvent::LoadTexture(found, 1, 1));
                    // 追加テクスチャ設定は extra が無くても呼ばれる
                    events.push(ApplyEvent::SetTexture(2, extra.unwrap_or(0)));
                }
            }
        }
        events.push(ApplyEvent::ApplyNode(i as u32, kind, 1));
        events.push(ApplyEvent::UpdateProperty);
    }
    for child in input.children.iter().flatten() {
        let mut flag = 1i32;
        if child.name == input.name1 || child.name == input.name2 {
            flag = 0;
            events.push(ApplyEvent::ClearNode(child.id));
        } else if child.name.len() >= input.name4.len()
            && child.name[..input.name4.len()].eq_ignore_ascii_case(&input.name4)
            || child.name == input.name3
        {
            events.push(ApplyEvent::ClearNode(child.id));
            if matches!(child.property_type, Some(7) | Some(11)) {
                let packed = input.packed_color;
                let r = ((packed & 0xff) as i32) as f32 / 255.0;
                let g = ((((packed as u16) >> 8) & 0xff) as i32) as f32 / 255.0;
                let b = (((packed >> 16) & 0xff) as i32) as f32 / 255.0;
                events.push(ApplyEvent::SetColor(r, g, b, 1.0));
                events.push(ApplyEvent::UpdateProperty);
            }
        }
        events.push(ApplyEvent::ApplyNode(child.id, kind, flag));
    }
    // 末尾: ルートへの 2 呼出 (後処理と状態つき適用)
    events.push(ApplyEvent::RefreshRoot);
    events.push(ApplyEvent::ApplyRootState);
}

/// 顔メッシュ組み立て (0x005923f0) は vv104_apply_mesh へ分離し、
/// 従来のパスで再エクスポートする (公開 API 互換)。
pub use crate::vv104_apply_mesh::{build_face_mesh, FaceMeshPart};
