/// 抽出済み定数表に基づく名前解決と回復率の選択。
/// 値はバイナリ抽出器の出力から生成器が機械生成したもので、手入力ではない。

/// 索引表: 形式種別 (4..=102) から主表への索引。無い種別は主表を使わない。
pub const FORM_TYPE_INDEX: [(u8, usize); 66] = [
    (4, 36),
    (5, 38),
    (7, 52),
    (8, 56),
    (9, 55),
    (11, 54),
    (12, 53),
    (13, 24),
    (14, 67),
    (16, 70),
    (18, 25),
    (19, 17),
    (20, 16),
    (21, 0),
    (22, 34),
    (23, 44),
    (24, 1),
    (25, 2),
    (27, 3),
    (28, 4),
    (29, 5),
    (30, 6),
    (31, 7),
    (32, 8),
    (33, 72),
    (34, 43),
    (35, 45),
    (36, 9),
    (37, 10),
    (38, 22),
    (39, 23),
    (40, 11),
    (41, 21),
    (42, 12),
    (43, 13),
    (44, 14),
    (45, 15),
    (46, 20),
    (47, 18),
    (48, 31),
    (49, 57),
    (50, 66),
    (51, 33),
    (52, 19),
    (53, 58),
    (54, 59),
    (71, 49),
    (73, 50),
    (74, 26),
    (75, 27),
    (76, 28),
    (77, 29),
    (78, 30),
    (79, 32),
    (81, 35),
    (82, 37),
    (85, 39),
    (86, 40),
    (87, 41),
    (88, 42),
    (91, 46),
    (93, 51),
    (94, 47),
    (95, 48),
    (97, 64),
    (102, 71),
];

/// 主表: 索引から表示名への対応 (73件)。
pub const FORM_TYPE_MAIN_NAMES: [&str; 73] = [
    "Activator",
    "Armor",
    "Book",
    "Container",
    "Door",
    "Ingredient",
    "Light",
    "Misc Item",
    "Static",
    "Grass",
    "Tree",
    "Weapon",
    "NPC",
    "Creature",
    "Leveled Creature",
    "LeveledCharacter",
    "Actor Effect",
    "Object Effect",
    "Ingestible",
    "Leveled Item",
    "Key",
    "Ammo",
    "Flora",
    "Furniture",
    "Sound",
    "Land Texture",
    "Combat Style",
    "Load Screen",
    "Leveled Spell",
    "Anim Object",
    "Water Type",
    "Idle Marker",
    "Effect Shader",
    "Projectile",
    "Talking Activator",
    "Explosion",
    "Texture Set",
    "Debris",
    "Menu Icon",
    "Form List",
    "Perk",
    "Body Part Data",
    "AddOn Node",
    "Movable Static",
    "Terminal",
    "Placeable Water",
    "Camera Shot",
    "Impact Data",
    "Impact Data Set",
    "Quest",
    "Package",
    "Voice Type",
    "Class",
    "Race",
    "Eyes",
    "Head Part",
    "Faction",
    "Note",
    "Weather",
    "Climate",
    "Armor Addon",
    "Global",
    "Imagespace",
    "Imagespace Modifier",
    "Encounter Zone",
    "Message",
    "Constructible Object",
    "Acoustic Space",
    "Ragdoll",
    "Script",
    "Base Effect",
    "Music Type",
    "Static Collection",
];

/// 予備表: 索引が無い種別のうち、個別の表示名を持つもの (26件)。
pub const FORM_TYPE_FALLBACK_NAMES: [(u8, &str); 27] = [
    (3, "Game Setting"),
    (6, "Global"),
    (7, "Class"),
    (8, "Faction"),
    (9, "Head Part"),
    (10, "Hair"),
    (11, "Eyes"),
    (12, "Race"),
    (13, "Sound"),
    (14, "AcousticSpace"),
    (15, "Skill"),
    (16, "Effect Setting"),
    (17, "Script"),
    (49, "Notes"),
    (53, "Weather"),
    (54, "Climate"),
    (55, "Region"),
    (57, "Cell"),
    (58, "Reference"),
    (65, "World Space"),
    (69, "Dialogue Topic"),
    (71, "Quest"),
    (72, "Idle Animation"),
    (73, "AI Package"),
    (83, "ImageSpace"),
    (84, "ImageSpaceModifier"),
    (102, "Music Type"),
];

/// 四文字コード表 (102件)。予備表にも無い種別の表示と、範囲外種別の既定表示に使う。
pub const FORM_TYPE_CODE_NAMES: [&str; 102] = [
    "NONE",
    "TES4",
    "GRUP",
    "GMST",
    "TXST",
    "MICN",
    "GLOB",
    "CLAS",
    "FACT",
    "HDPT",
    "HAIR",
    "EYES",
    "RACE",
    "SOUN",
    "ASPC",
    "SKIL",
    "MGEF",
    "SCPT",
    "LTEX",
    "ENCH",
    "SPEL",
    "ACTI",
    "TACT",
    "TERM",
    "ARMO",
    "BOOK",
    "CLOT",
    "CONT",
    "DOOR",
    "INGR",
    "LIGH",
    "MISC",
    "STAT",
    "SCOL",
    "MSTT",
    "PWAT",
    "GRAS",
    "TREE",
    "FLOR",
    "FURN",
    "WEAP",
    "AMMO",
    "NPC_",
    "CREA",
    "LVLC",
    "LVLN",
    "KEYM",
    "ALCH",
    "IDLM",
    "NOTE",
    "COBJ",
    "PROJ",
    "LVLI",
    "WTHR",
    "CLMT",
    "REGN",
    "NAVI",
    "CELL",
    "REFR",
    "ACHR",
    "ACRE",
    "PMIS",
    "PGRE",
    "PBEA",
    "PFLA",
    "WRLD",
    "LAND",
    "NAVM",
    "TLOD",
    "DIAL",
    "INFO",
    "QUST",
    "IDLE",
    "PACK",
    "CSTY",
    "LSCR",
    "LVSP",
    "ANIO",
    "WATR",
    "EFSH",
    "TOFT",
    "EXPL",
    "DEBR",
    "IMGS",
    "IMAD",
    "FLST",
    "PERK",
    "BPTD",
    "ADDN",
    "AVIF",
    "RADS",
    "CAMS",
    "CPTH",
    "VTYP",
    "IPCT",
    "IPDS",
    "ARMA",
    "ECZN",
    "MESG",
    "RGDL",
    "DOBJ",
    "LGTM",
];

/// 名前解決の結果。範囲外の種別では不正報告フラグが立つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormTypeName {
    /// 表示名。
    pub name: &'static str,
    /// 種別が範囲外で、呼出側が不正を報告すべき場合に真。
    pub report_invalid: bool,
}

/// 形式種別から表示名を引く。
/// 順序: 索引があれば主表、無ければ予備表、それも無ければ四文字コード表。
/// 種別が 103 以上の場合は不正報告フラグを立て、コード表の先頭要素を返す。
/// (範囲外種別に対するエラー呼出の引数は表外読みであり、未定義動作として一致対象外。)
pub fn lookup_form_type_name(form_type: u8) -> FormTypeName {
    if let Some(&(_, idx)) = FORM_TYPE_INDEX.iter().find(|&&(t, _)| t == form_type) {
        return FormTypeName { name: FORM_TYPE_MAIN_NAMES[idx], report_invalid: false };
    }
    if let Some(&(_, name)) = FORM_TYPE_FALLBACK_NAMES.iter().find(|&&(t, _)| t == form_type) {
        return FormTypeName { name, report_invalid: false };
    }
    if form_type >= 103 {
        return FormTypeName { name: FORM_TYPE_CODE_NAMES[0], report_invalid: true };
    }
    FormTypeName { name: FORM_TYPE_CODE_NAMES[form_type as usize], report_invalid: false }
}

/// 回復率の選択表: 選択子の結果 6..=10 に対応する倍率。
pub const HEAL_RATE_BY_SELECTOR: [f32; 5] = [1.0f32, 1.0f32, 1.0f32, 2.0f32, 2.0f32];

/// 選択子の結果から回復率を引く。表の範囲外は 0.0。
pub fn heal_rate_for_selector(selector_result: i32) -> f32 {
    match selector_result {
        6..=10 => HEAL_RATE_BY_SELECTOR[(selector_result - 6) as usize],
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_type_names_match_extracted_literals() {
        // 抽出ダンプから独立に転記したリテラルで照合する。
        assert_eq!(lookup_form_type_name(21).name, "Activator");
        assert_eq!(lookup_form_type_name(48).name, "Idle Marker");
        assert_eq!(lookup_form_type_name(79).name, "Effect Shader");
        assert_eq!(lookup_form_type_name(33).name, "Static Collection");
        assert_eq!(lookup_form_type_name(102).name, "Music Type");
        assert_eq!(lookup_form_type_name(12).name, "Race");
        assert_eq!(lookup_form_type_name(3).name, "Game Setting");
        assert_eq!(lookup_form_type_name(0).name, "NONE");
        assert_eq!(lookup_form_type_name(57).name, "Cell");
        assert_eq!(lookup_form_type_name(59).name, "ACHR");
        let invalid = lookup_form_type_name(200);
        assert_eq!(invalid.name, "NONE");
        assert!(invalid.report_invalid);
        assert_eq!(FORM_TYPE_MAIN_NAMES.len(), 73);
        assert_eq!(FORM_TYPE_CODE_NAMES.len(), 102);
        assert_eq!(FORM_TYPE_CODE_NAMES[101], "LGTM");
    }

    #[test]
    fn heal_rate_match_extracted_literals() {
        assert_eq!(heal_rate_for_selector(6).to_bits(), 0x3f80_0000);
        assert_eq!(heal_rate_for_selector(8).to_bits(), 0x3f80_0000);
        assert_eq!(heal_rate_for_selector(9).to_bits(), 0x4000_0000);
        assert_eq!(heal_rate_for_selector(10).to_bits(), 0x4000_0000);
        assert_eq!(heal_rate_for_selector(5), 0.0);
        assert_eq!(heal_rate_for_selector(11), 0.0);
    }
}

