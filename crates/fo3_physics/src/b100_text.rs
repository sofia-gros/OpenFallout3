//! B100: 型名・値の文字列化と列挙定義の書き出し（反射シリアライズ補助群）。
//! 型名テーブル（元はアドレス束縛の32件表）はシーム引数として受ける。

/// VA 0093df80: 型名文字列から型コードを判定する。判定順序はトレース通り。
/// `table` は32件の基本型名表（シーム）。
pub fn type_code(type_name: &str, table: &[String]) -> i32 {
    if type_name.starts_with("enum ") {
        return 0x18;
    }
    if type_name.starts_with("flags ") {
        return 0x1f;
    }
    if type_name.starts_with("hkArray<") {
        return 0x16;
    }
    if type_name.starts_with("hkSimpleArray<") {
        return 0x1a;
    }
    if type_name.starts_with("char*") {
        return 0x1d;
    }
    if let Some(star) = type_name.find('*') {
        if star == type_name.len() - 1 {
            return 0x14;
        }
    }
    let base = match type_name.find('[') {
        Some(bracket) => &type_name[..bracket],
        None => type_name,
    };
    for i in 0..32usize {
        if i < table.len() && table[i] == base {
            return i as i32;
        }
    }
    0
}

/// VA 0093db80: 型名表から名前を取り、count が非0なら "[count]" を付ける。
pub fn type_name_with_count(type_: i32, count: i32, table: &[String]) -> String {
    if count == 0 {
        table[type_ as usize].clone()
    } else {
        format!("{}[{}]", table[type_ as usize], count)
    }
}

/// VA 0093e650 のメンバー型区分（トレースの CASE ラベル）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberType {
    /// TYPE_BOOL
    Bool,
    /// TYPE_CHAR
    Char,
    /// TYPE_INT8
    Int8,
    /// TYPE_UINT8
    Uint8,
    /// TYPE_INT16
    Int16,
    /// TYPE_UINT16
    Uint16,
    /// TYPE_INT32
    Int32,
    /// TYPE_UINT32
    Uint32,
    /// TYPE_INT64
    Int64,
    /// TYPE_UINT64
    Uint64,
    /// TYPE_ULONG
    Ulong,
    /// TYPE_REAL
    Real,
    /// TYPE_VECTOR4 / TYPE_QUATERNION
    Vector4,
    /// TYPE_MATRIX3 / TYPE_ROTATION / TYPE_QSTRANSFORM
    Matrix3,
    /// TYPE_MATRIX4 / TYPE_TRANSFORM
    Matrix4,
    /// TYPE_ENUM / TYPE_FLAGS
    Enum,
    /// その他（DEFAULT: 何も書かない）
    Other,
}

/// 値の生表現（型ごとに使う要素が決まる）。
#[derive(Clone, Copy, Debug, Default)]
pub struct MemberValue {
    /// 整数値（各整数型はここから幅変換する）。
    pub int: i64,
    /// 浮動小数値。
    pub real: f32,
    /// ベクトル／行列要素（最大16）。
    pub floats: [f32; 16],
}

/// printf の "%ff" 相当（小数6桁＋末尾 f）。
fn fmt_f(v: f32) -> String {
    format!("{}f", format_args!("{:.6}", v))
}

/// VA 0093e650: メンバー値を型に応じて文字列化する。
/// ENUM/FLAGS は subtype を型として再帰する。DEFAULT は空文字列を返す。
pub fn format_member_value(type_: MemberType, subtype: MemberType, value: &MemberValue) -> String {
    match type_ {
        MemberType::Bool => {
            if value.int != 0 {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        MemberType::Char => format!("'{}'", value.int as u8 as char),
        MemberType::Int8 => format!("{}", value.int as i8),
        MemberType::Uint8 => format!("{}", value.int as u8),
        MemberType::Int16 => format!("{}", value.int as i16),
        MemberType::Uint16 => format!("{}", value.int as u16),
        MemberType::Int32 => format!("{}", value.int as i32),
        MemberType::Uint32 => format!("{}", value.int as u32),
        MemberType::Int64 => format!("{}", value.int),
        MemberType::Uint64 => format!("{}", value.int as u64),
        MemberType::Ulong => format!("{}", value.int as u32),
        MemberType::Real => fmt_f(value.real),
        MemberType::Vector4 => format!(
            "{{{}, {}, {}, {}}}",
            fmt_f(value.floats[0]),
            fmt_f(value.floats[1]),
            fmt_f(value.floats[2]),
            fmt_f(value.floats[3])
        ),
        MemberType::Matrix3 => {
            let parts: Vec<String> = value.floats[..12].iter().map(|f| fmt_f(*f)).collect();
            format!("{{{}}}", parts.join(", "))
        }
        MemberType::Matrix4 => {
            let parts: Vec<String> = value.floats.iter().map(|f| fmt_f(*f)).collect();
            format!("{{{}}}", parts.join(", "))
        }
        MemberType::Enum => format_member_value(subtype, MemberType::Other, value),
        MemberType::Other => String::new(),
    }
}

/// VA 0093ec30 の列挙項目。
pub struct EnumItem {
    /// 値。
    pub value: i32,
    /// 名前。
    pub name: String,
}

/// VA 0093ec30: 列挙定義テキストを組み立てる。書き出し順序はトレース通り。
pub fn write_enum_items(name: &str, items: &[EnumItem]) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\tstatic const hkInternalClassEnumItem {}EnumItems[] =\r\n\t{{\r\n",
        name
    ));
    for item in items {
        out.push_str(&format!("\t\t{{{}, \"{}\"}},\r\n", item.value, item.name));
    }
    out.push_str("\t};\r\n");
    out
}

/// hkString 相当の簡易モデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HkStr {
    /// 中身。
    pub text: String,
    /// capacityAndFlags（下位30bitが容量）。
    pub capacity_and_flags: i32,
}

/// VA 0093e980: 型情報から表示名を組み立てる。
/// 型名引き（FUN_0093d880）と容量確保（FUN_00901e90）はシーム。
pub fn build_type_display_name(
    self_: &mut HkStr,
    type_: i32,
    arg2: i32,
    type_name: &dyn Fn(i32) -> Option<String>,
    reserve: &mut dyn FnMut(&mut HkStr, i32),
) {
    let capacity = self_.capacity_and_flags & 0x3fff_ffff;
    if capacity < 1 {
        let mut new_capacity = capacity * 2;
        if 1 >= new_capacity {
            new_capacity = 1;
        }
        reserve(self_, new_capacity);
    }
    // size=1, data[0]=0（空文字列化）
    self_.text = String::new();
    if (1..=0x12).contains(&type_) || type_ == 0x1e {
        if type_ == 1 || (type_ as u32).wrapping_sub(0xc) <= 6 {
            self_.text = "_".to_string();
        }
        if let Some(name) = type_name(type_) {
            self_.text.push_str(&name);
        }
    } else if type_ == 0x18 || type_ == 0x1f {
        let name = type_name(arg2);
        match name {
            Some(n) if !n.is_empty() => {
                self_.text = n;
            }
            _ => {
                self_.text = String::new();
            }
        }
    }
}

/// VA 00938d80 のクラス名→列挙名対応表（トレース記載の8件）。
pub const MOTION_CLASS_TABLE: [(&str, &str); 8] = [
    ("hkSphereMotion", "MOTION_SPHERE_INERTIA"),
    ("hkStabilizedSphereMotion", "MOTION_STABILIZED_SPHERE_INERTIA"),
    ("hkBoxMotion", "MOTION_BOX_INERTIA"),
    ("hkStabilizedBoxMotion", "MOTION_STABILIZED_BOX_INERTIA"),
    ("hkKeyframedRigidMotion", "MOTION_KEYFRAMED"),
    ("hkFixedRigidMotion", "MOTION_FIXED"),
    ("hkThinBoxMotion", "MOTION_THIN_BOX_INERTIA"),
    ("", ""),
];

/// VA 00938d80: クラス名から運動種別列挙値を得る。
/// 対応が無ければ "MOTION_INVALID" を引き、列挙引きはシーム。戻り値は char へ切り詰める。
pub fn motion_type_from_class_name(
    class_name: &str,
    enum_lookup: &mut dyn FnMut(&str) -> i32,
) -> i8 {
    let mut name = "MOTION_INVALID";
    for (key, value) in MOTION_CLASS_TABLE.iter() {
        if key.is_empty() {
            break;
        }
        if *key == class_name {
            name = value;
            break;
        }
    }
    let result = enum_lookup(name);
    result as i8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vec<String> {
        (0..32).map(|i| format!("t{}", i)).collect()
    }

    #[test]
    fn type_code_prefixes() {
        let t = table();
        assert_eq!(type_code("enum Foo", &t), 0x18);
        assert_eq!(type_code("flags Bar", &t), 0x1f);
        assert_eq!(type_code("hkArray<int>", &t), 0x16);
        assert_eq!(type_code("hkSimpleArray<int>", &t), 0x1a);
        assert_eq!(type_code("char*", &t), 0x1d);
        assert_eq!(type_code("int*", &t), 0x14);
        assert_eq!(type_code("t7[4]", &t), 7);
        assert_eq!(type_code("unknown", &t), 0);
    }

    #[test]
    fn name_with_count() {
        let t = table();
        assert_eq!(type_name_with_count(3, 0, &t), "t3");
        assert_eq!(type_name_with_count(3, 5, &t), "t3[5]");
    }

    #[test]
    fn format_values() {
        let mut v = MemberValue::default();
        v.int = -2;
        assert_eq!(format_member_value(MemberType::Int8, MemberType::Other, &v), "-2");
        v.int = 65;
        assert_eq!(format_member_value(MemberType::Char, MemberType::Other, &v), "'A'");
        v.int = 1;
        assert_eq!(format_member_value(MemberType::Bool, MemberType::Other, &v), "true");
        v.real = 1.5;
        assert_eq!(format_member_value(MemberType::Real, MemberType::Other, &v), "1.500000f");
        // enum は subtype で再帰
        v.int = 42;
        assert_eq!(
            format_member_value(MemberType::Enum, MemberType::Int32, &v),
            "42"
        );
        assert_eq!(format_member_value(MemberType::Other, MemberType::Other, &v), "");
    }

    #[test]
    fn enum_items_text() {
        let items = [
            EnumItem { value: 0, name: "A".into() },
            EnumItem { value: 3, name: "B".into() },
        ];
        let out = write_enum_items("Foo", &items);
        assert_eq!(
            out,
            "\tstatic const hkInternalClassEnumItem FooEnumItems[] =\r\n\t{\r\n\t\t{0, \"A\"},\r\n\t\t{3, \"B\"},\r\n\t};\r\n"
        );
    }

    #[test]
    fn display_name() {
        let mut s = HkStr::default();
        let mut reserved = Vec::new();
        build_type_display_name(
            &mut s,
            1,
            0,
            &|t| Some(format!("N{}", t)),
            &mut |_, cap| reserved.push(cap),
        );
        assert_eq!(reserved, vec![1]);
        assert_eq!(s.text, "_N1");
        // enum 型: arg2 の名前が空ならクリア
        build_type_display_name(&mut s, 0x18, 9, &|_| Some(String::new()), &mut |_, _| {});
        assert_eq!(s.text, "");
    }

    #[test]
    fn motion_lookup() {
        let mut seen = String::new();
        let r = motion_type_from_class_name("hkBoxMotion", &mut |n| {
            seen = n.to_string();
            0x103
        });
        assert_eq!(seen, "MOTION_BOX_INERTIA");
        assert_eq!(r, 3); // char へ切り詰め
        let r2 = motion_type_from_class_name("nope", &mut |n| {
            assert_eq!(n, "MOTION_INVALID");
            0
        });
        assert_eq!(r2, 0);
    }
}
