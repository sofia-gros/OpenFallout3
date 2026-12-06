//! シェーダ定数マップの下書き：定数名の解析、名前からのマッピング検索、
//! ライト種別による選択、定数表の初期化。
//!
//! 定数表は初期化時に 136 件のシェーダ定数と 25 件の定数が、重複 ID と
//! 順序の入れ替えを含めてトレースどおりの順序で登録される。

/// 定数マップの項目（ID と名前）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstantMapEntry {
    /// 定数 ID。
    pub id: u32,
    /// 定数名。
    pub name: &'static str,
}

/// シェーダ定数表（136件）。
pub static SHADER_CONSTANT_MAP: &[(u32, &str)] = &[
    (0, "Invalid"), (1, "Proj"), (1, "Projection"), (2, "InvProj"),
    (2, "InvProjection"), (3, "View"), (4, "InvView"), (5, "World"),
    (6, "InvWorld"), (7, "WorldView"), (8, "InvWorldView"), (9, "ViewProj"),
    (9, "ViewProjection"), (10, "InvViewProj"), (10, "InvViewProjection"), (11, "WorldViewProj"),
    (11, "WorldViewProjection"), (12, "InvWorldViewProj"), (12, "InvWorldViewProjection"), (13, "ProjTranspose"),
    (13, "ProjectionTranspose"), (14, "InvProjTranspose"), (14, "InvProjectionTranspose"), (15, "ViewTranspose"),
    (16, "InvViewTranspose"), (17, "WorldTranspose"), (18, "InvWorldTranspose"), (19, "WorldViewTranspose"),
    (20, "InvWorldViewTranspose"), (21, "ViewProjTranspose"), (21, "ViewProjectionTranspose"), (22, "InvViewProjTranspose"),
    (22, "InvViewProjectionTranspose"), (23, "WorldViewProjTranspose"), (23, "WorldViewProjectionTranspose"), (24, "InvWorldViewProjTranspose"),
    (24, "InvWorldViewProjectionTranspose"), (25, "SkinWorldView"), (26, "InvSkinWorldView"), (27, "SkinWorldViewTranspose"),
    (28, "InvSkinWorldViewTranspose"), (29, "SkinWorldViewProj"), (29, "SkinWorldViewProjection"), (30, "InvSkinWorldViewProj"),
    (30, "InvSkinWorldViewProjection"), (31, "SkinWorldViewProjTranspose"), (31, "SkinWorldViewProjectionTranspose"), (32, "InvSkinWorldViewProjTranspose"),
    (32, "InvSkinWorldViewProjectionTranspose"), (33, "BoneMatrix3"), (34, "BoneMatrix4"), (35, "SkinBoneMatrix3"),
    (36, "SkinBoneMatrix4"), (37, "TexTransformBase"), (38, "InvTexTransformBase"), (39, "TexTransformBaseTranspose"),
    (40, "InvTexTransformBaseTranspose"), (41, "TexTransformDark"), (42, "InvTexTransformDark"), (43, "TexTransformDarkTranspose"),
    (44, "InvTexTransformDarkTranspose"), (45, "TexTransformDetail"), (46, "InvTexTransformDetail"), (47, "TexTransformDetailTranspose"),
    (48, "InvTexTransformDetailTranspose"), (49, "TexTransformGloss"), (50, "InvTexTransformGloss"), (51, "TexTransformGlossTranspose"),
    (52, "InvTexTransformGlossTranspose"), (53, "TexTransformGlow"), (54, "InvTexTransformGlow"), (55, "TexTransformGlowTranspose"),
    (56, "InvTexTransformGlowTranspose"), (57, "TexTransformBump"), (58, "InvTexTransformBump"), (59, "TexTransformBumpTranspose"),
    (60, "InvTexTransformBumpTranspose"), (61, "TexTransformDecal"), (62, "InvTexTransformDecal"), (63, "TexTransformDecalTranspose"),
    (64, "InvTexTransformDecalTranspose"), (65, "TexTransformShader"), (66, "InvTexTransformShader"), (67, "TexTransformShaderTranspose"),
    (68, "InvTexTransformShaderTranspose"), (69, "LightPosWS"), (70, "LightDirWS"), (71, "LightPosOS"),
    (72, "LightDirOS"), (73, "MaterialDiffuse"), (73, "Diffuse"), (74, "MaterialAmbient"),
    (74, "Ambient"), (75, "MaterialSpecular"), (75, "Specular"), (76, "MaterialEmissive"),
    (77, "MaterialPower"), (77, "SpecularPower"), (78, "EyePos"), (79, "EyeDir"),
    (80, "TaylorSin"), (81, "TaylorCos"), (82, "time"), (83, "sin_time"),
    (84, "cos_time"), (85, "tan_time"), (86, "time_sin_cos_tan"), (87, "AmbientLight"),
    (92, "TexTransformParallax"), (93, "InvTexTransformParallax"), (94, "TexTransformParallaxTranspose"), (95, "InvTexTransformParallaxTranspose"),
    (88, "TexTransformNormal"), (89, "InvTexTransformNormal"), (90, "TexTransformNormalTranspose"), (91, "InvTexTransformNormalTranspose"),
    (96, "SkinWorld"), (97, "InvSkinWorld"), (98, "SkinWorldTranspose"), (99, "InvSkinWorldTranspose"),
    (100, "FogDensity"), (101, "FogNearFar"), (102, "FogColor"), (103, "BumpMatrix"),
    (104, "BumpLumaAndScale"), (105, "ParallaxOffset"), (106, "TexSizeBase"), (107, "TexSizeDark"),
    (108, "TexSizeDetail"), (109, "TexSizeGloss"), (110, "TexSizeGlow"), (111, "TexSizeBump"),
    (111, "TexSizeNormal"), (111, "TexSizeParallax"), (114, "TexSizeDecal"), (115, "TexSizeShader"),
];

/// 定数表（25件）。
pub static CONSTANT_MAP: &[(u32, &str)] = &[
    (0, "Invalid"), (1, "Dimmer"), (2, "UndimmedAmbient"), (3, "UndimmedDiffuse"),
    (4, "UndimmedSpecular"), (5, "Ambient"), (6, "Diffuse"), (7, "Specular"),
    (8, "WorldPosition"), (9, "ModelPosition"), (10, "WorldDirection"), (11, "ModelDirection"),
    (12, "WorldTransform"), (13, "ModelTransform"), (14, "SpotAttenuation"), (15, "Attenuation"),
    (16, "WorldProjectionMatrix"), (17, "ModelProjectionMatrix"), (18, "WorldProjectionTranslation"), (19, "ModelProjectionTranslation"),
    (20, "WorldClippingPlane"), (21, "ModelClippingPlane"), (22, "TexCoordGen"), (23, "WorldProjectionTransform"),
    (24, "ModelProjectionTransform"),
];

/// 定数名を解析する。出力バッファが入力より小さい場合は偽。
/// 名前に「_数字」（末尾1桁）の接尾辞があれば、接頭辞を名前として切り出し、
/// 数字を追加情報として返す。それ以外は名前をそのままコピーして真。
pub fn parse_constant_name(key: &str, size_limit: usize, extra: &mut u32) -> Option<String> {
    const BUFFER: usize = 260;
    if BUFFER > size_limit + 1 {
        return None;
    }
    let mut name = key.to_string();
    if let Some(pos) = key.find('_') {
        let suffix = &key[pos + 1..];
        if suffix.len() == 1 && suffix.as_bytes()[0].is_ascii_digit() {
            if let Ok(value) = suffix.parse::<u32>() {
                *extra = value;
                name = key[..pos].to_string();
            }
        }
    }
    Some(name)
}

/// シェーダ定数表から名前でマッピングを検索する（大小文字を区別しない）。
/// 名前解析に失敗したら偽、一致する項目があれば ID を書き込んで真。
pub fn find_constant_mapping(key: &str, mapping: &mut u32, extra: &mut u32) -> bool {
    let name = match parse_constant_name(key, 260, extra) {
        Some(n) => n,
        None => return false,
    };
    for (id, entry_name) in SHADER_CONSTANT_MAP {
        if entry_name.eq_ignore_ascii_case(&name) {
            *mapping = *id;
            return true;
        }
    }
    false
}

/// 定数表から名前でマッピングを検索する（大小文字を区別しない）。
pub fn lookup_shader_constant_mapping(name: &str, mapping: &mut u32) -> bool {
    for (id, entry_name) in CONSTANT_MAP {
        if entry_name.eq_ignore_ascii_case(name) {
            *mapping = *id;
            return true;
        }
    }
    false
}

/// シェーダライト。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShaderLight {
    /// ライト種別。
    pub light_type: u32,
    /// 有効か。
    pub enabled: bool,
    /// 識別子（テスト用）。
    pub id: u32,
}

/// ライト集合。
#[derive(Debug, Default)]
pub struct ShaderLights {
    /// 種別分類済みリスト。
    pub classified: Vec<ShaderLight>,
    /// 主ライト。
    pub primary: Option<ShaderLight>,
    /// 環境光リスト。
    pub ambient: Vec<ShaderLight>,
    /// 特殊ライトリスト。
    pub special: Vec<ShaderLight>,
    /// 副ライト。
    pub secondary: Option<ShaderLight>,
}

/// 種別でライトを選ぶ。種別1-4は分類済みリストを順に走査し、
/// 「種別が一致する（ただし種別1のときは自分より大きい種別も一致扱いに
/// なる特殊規則を XOR で反転する）」かつ有効なもののうち wanted 番目を
/// 返す。種別5は主ライト（無効なら無し）、6は環境光リスト、7は特殊
/// リストの wanted 番目の有効なもの、8は副ライト（無効なら無し）。
pub fn get_light_by_type(lights: Option<&ShaderLights>, light_type: u32, wanted: u32) -> Option<ShaderLight> {
    let lights = lights?;
    match light_type {
        1..=4 => {
            let mut count = 0u32;
            for light in &lights.classified {
                let enabled = light.enabled;
                let special = if light.light_type > light_type && light_type == 1 {
                    light_type
                } else {
                    0
                };
                let matched = (light.light_type == light_type) ^ (special != 0);
                if matched && enabled {
                    if count == wanted {
                        return Some(*light);
                    }
                    count += 1;
                }
            }
            None
        }
        5 => match lights.primary {
            Some(l) if l.enabled => Some(l),
            _ => None,
        },
        6 => pick_nth_enabled(&lights.ambient, wanted),
        7 => pick_nth_enabled(&lights.special, wanted),
        8 => match lights.secondary {
            Some(l) if l.enabled => Some(l),
            _ => None,
        },
        _ => None,
    }
}

fn pick_nth_enabled(list: &[ShaderLight], wanted: u32) -> Option<ShaderLight> {
    let mut found = 0u32;
    for light in list {
        if light.enabled {
            if found == wanted {
                return Some(*light);
            }
            found += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_sizes() {
        assert_eq!(SHADER_CONSTANT_MAP.len(), 136);
        assert_eq!(CONSTANT_MAP.len(), 25);
        assert_eq!(SHADER_CONSTANT_MAP[0], (0, "Invalid"));
        assert_eq!(SHADER_CONSTANT_MAP[1], (1, "Proj"));
        assert_eq!(CONSTANT_MAP[24], (24, "ModelProjectionTransform"));
    }

    #[test]
    fn parse_suffix() {
        let mut extra = 0;
        let name = parse_constant_name("World_3", 260, &mut extra).expect("ok");
        assert_eq!(name, "World");
        assert_eq!(extra, 3);
        let mut extra2 = 9;
        let name2 = parse_constant_name("World", 260, &mut extra2).expect("ok");
        assert_eq!(name2, "World");
        assert!(parse_constant_name("World", 100, &mut extra2).is_none());
    }

    #[test]
    fn find_mapping_case_insensitive() {
        let mut mapping = 0;
        let mut extra = 0;
        assert!(find_constant_mapping("projection", &mut mapping, &mut extra));
        assert_eq!(mapping, 1);
        assert!(!find_constant_mapping("NoSuchName", &mut mapping, &mut extra));
        assert!(lookup_shader_constant_mapping("dimmer", &mut mapping));
        assert_eq!(mapping, 1);
    }

    #[test]
    fn light_by_type_rules() {
        let lights = ShaderLights {
            classified: vec![
                ShaderLight { light_type: 2, enabled: true, id: 10 },
                ShaderLight { light_type: 1, enabled: true, id: 11 },
                ShaderLight { light_type: 1, enabled: false, id: 12 },
            ],
            primary: Some(ShaderLight { light_type: 5, enabled: false, id: 13 }),
            ambient: vec![ShaderLight { light_type: 6, enabled: true, id: 14 }],
            special: vec![],
            secondary: None,
        };
        // 種別1: 種別2の項目は特殊規則で一致扱いになるため最初に返る
        assert_eq!(get_light_by_type(Some(&lights), 1, 0).map(|l| l.id), Some(10));
        assert_eq!(get_light_by_type(Some(&lights), 1, 1).map(|l| l.id), Some(11));
        // 種別5: 主ライトが無効なので無し
        assert_eq!(get_light_by_type(Some(&lights), 5, 0), None);
        assert_eq!(get_light_by_type(Some(&lights), 6, 0).map(|l| l.id), Some(14));
        assert_eq!(get_light_by_type(None, 1, 0), None);
    }
}
