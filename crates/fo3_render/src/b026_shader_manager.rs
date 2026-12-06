//! B026 ドラフト: シェーダ管理 (矩形中心・FOV・接線計算・テクスチャ
//! 取得・プロパティ値設定・シェーダプロパティ更新・材質複製) の関数群。
//!
//! 大域変数への書き込みは戻り値や引数で表し、ジオメトリやテクスチャの
//! 実体操作は名前つきシームとして明示する。計算順序は台帳トレース通り。

/// 読み込まれた矩形 (左・上・右・下)。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LoadedRect {
    /// 左。
    pub left: i32,
    /// 上。
    pub top: i32,
    /// 右。
    pub right: i32,
    /// 下。
    pub bottom: i32,
}

/// 矩形の中心と半分サイズ (大域へ書かれる 4 値)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectCenterHalfExtents {
    /// 中心 x。
    pub center_x: f32,
    /// 中心 y。
    pub center_y: f32,
    /// 半幅。
    pub half_width: f32,
    /// 半高。
    pub half_height: f32,
}

/// 矩形の中心と半分サイズを求める: 半幅 = (right - left) / 2、
/// 半高 = (top - bottom) / 2 (いずれも整数除算)、中心は
/// (left + 半幅, bottom + 半高) を浮動小数化したもの。
pub fn set_rect_center_and_half_extents(rect: &LoadedRect) -> RectCenterHalfExtents {
    let half_width = (rect.right - rect.left) / 2;
    let half_height = (rect.top - rect.bottom) / 2;
    RectCenterHalfExtents {
        center_x: rect.left as f32 + half_width as f32,
        center_y: rect.bottom as f32 + half_height as f32,
        half_width: half_width as f32,
        half_height: half_height as f32,
    }
}

/// FOV 比率を求める: angle を (angle * 0.5 * 定数) に置き換え、その
/// 正弦/余弦の比を、基準角の正弦/余弦の比で割る。定数と基準角は
/// バイナリ側大域値のため引数で受ける。
pub fn set_fov_ratio(angle: f32, half_angle_constant: f64, reference_angle: f64) -> f32 {
    let angle = (angle as f64 * 0.5 * half_angle_constant) as f32;
    let sine = angle.sin();
    let tangent = sine / angle.cos();
    let reference_sine = reference_angle.sin();
    (tangent as f64 / (reference_sine / reference_angle.cos())) as f32
}


/// テクスチャ取得の入力。
#[derive(Debug, Clone, Default)]
pub struct TextureRequest {
    /// ファイル名があるか。
    pub has_filename: bool,
    /// キャッシュにヒットしたか。
    pub cache_hit: bool,
    /// 読み込みを行うか。
    pub load: bool,
    /// ファイル検索で場所が判明したか。
    pub file_found: bool,
    /// キューブマップか。
    pub cube: bool,
    /// ミップマップ確認を行うか。
    pub check_mipmaps: bool,
    /// レンダラデータの段数 (あれば)。1 以下で警告対象。
    pub renderer_levels: Option<u32>,
    /// ソーステクスチャのファイル名 (あれば)。
    pub source_name: Option<String>,
}

/// テクスチャ取得の結果。
#[derive(Debug, Clone, PartialEq)]
pub enum TextureOutcome {
    /// そのまま保持。
    Kept,
    /// クリアされた。
    Cleared,
    /// 新規作成された (キューブか否か)。
    Created { cube: bool },
    /// 警告メッセージを出してクリアされた。
    WarnedAndCleared(String),
}

/// テクスチャ取得の制御フロー: ファイル名が無ければクリア。キャッシュ
/// 参照の後、load でなければ保持。テクスチャが無くファイルが見つかれ
/// ば (キューブ/通常で分岐して) 作成する。ミップマップ確認が有効で
/// 段数が 1 以下なら警告文を作ってクリアする。
pub fn get_texture(request: &TextureRequest) -> TextureOutcome {
    if !request.has_filename {
        return TextureOutcome::Cleared;
    }
    let mut has_texture = request.cache_hit;
    if !request.load {
        return TextureOutcome::Kept;
    }
    let mut created = None;
    if !has_texture && request.file_found {
        created = Some(request.cube);
        has_texture = true;
    }
    if request.check_mipmaps && has_texture {
        if let Some(levels) = request.renderer_levels {
            if levels <= 1 {
                let name = request
                    .source_name
                    .clone()
                    .unwrap_or_else(|| "NOTASOURCETEXTURE".to_string());
                return TextureOutcome::WarnedAndCleared(format!(
                    "TEXTURES: texture does not contain mipmaps & will not be used : {}",
                    name
                ));
            }
        }
    }
    match created {
        Some(cube) => TextureOutcome::Created { cube },
        None => TextureOutcome::Kept,
    }
}

/// プロパティツリーのノード。
#[derive(Debug, Clone, PartialEq)]
pub struct PropertyTree {
    /// プロパティ種別 (種別 3 のプロパティがある場合)。
    pub property_type: Option<u32>,
    /// プロパティ値。
    pub property_value: f32,
    /// 子ノード列。
    pub children: Vec<PropertyTree>,
}

/// 浮動小数プロパティを再帰的に設定する: 種別 3 のプロパティがあり、
/// その種別が 1..=11 の範囲なら値を書き換え、その後子ノード列を
/// 先頭から順に再帰する。
pub fn set_float_property_recursive(node: &mut PropertyTree, value: f32) {
    if let Some(kind) = node.property_type {
        let valid = matches!(kind, 1..=11);
        if valid {
            node.property_value = value;
        }
    }
    for child in node.children.iter_mut() {
        set_float_property_recursive(child, value);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_center_and_half_extents() {
        let out = set_rect_center_and_half_extents(&LoadedRect {
            left: 10,
            top: 100,
            right: 110,
            bottom: 20,
        });
        assert_eq!(out.half_width, 50.0);
        assert_eq!(out.half_height, 40.0);
        assert_eq!(out.center_x, 60.0);
        assert_eq!(out.center_y, 60.0);
    }

    #[test]
    fn rect_odd_sizes_truncate() {
        let out = set_rect_center_and_half_extents(&LoadedRect {
            left: 0,
            top: 11,
            right: 11,
            bottom: 0,
        });
        assert_eq!(out.half_width, 5.0);
        assert_eq!(out.half_height, 5.0);
    }


    #[test]
    fn texture_outcomes() {
        // ファイル名なし → クリア。
        assert_eq!(get_texture(&TextureRequest::default()), TextureOutcome::Cleared);
        // load でない → 保持。
        let req = TextureRequest { has_filename: true, ..Default::default() };
        assert_eq!(get_texture(&req), TextureOutcome::Kept);
        // 見つかって作成 (通常)。
        let req = TextureRequest {
            has_filename: true,
            load: true,
            file_found: true,
            ..Default::default()
        };
        assert_eq!(get_texture(&req), TextureOutcome::Created { cube: false });
        // ミップマップ不足 → 警告してクリア。
        let req = TextureRequest {
            has_filename: true,
            load: true,
            cache_hit: true,
            check_mipmaps: true,
            renderer_levels: Some(1),
            source_name: Some("a.dds".to_string()),
            ..Default::default()
        };
        match get_texture(&req) {
            TextureOutcome::WarnedAndCleared(msg) => {
                assert!(msg.contains("a.dds"));
            }
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    #[test]
    fn fov_ratio_with_equal_reference() {
        // 基準角 = 変換後 angle (0.8 * 0.5 * 1.0 = 0.4) なら比は 1。
        let v = set_fov_ratio(0.8, 1.0, 0.4);
        assert!((v - 1.0).abs() < 1e-5);
    }

    #[test]
    fn float_property_recursion_respects_type_range() {
        let mut tree = PropertyTree {
            property_type: Some(3),
            property_value: 0.0,
            children: vec![PropertyTree {
                property_type: Some(99),
                property_value: 1.0,
                children: vec![],
            }],
        };
        set_float_property_recursive(&mut tree, 7.0);
        assert_eq!(tree.property_value, 7.0);
        assert_eq!(tree.children[0].property_value, 1.0);
    }

}
