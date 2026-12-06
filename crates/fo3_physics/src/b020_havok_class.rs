//! B020: クラス反射情報の下書き（Havok 系）。
//!
//! 計算順序は台帳要素トレース通り。未モデル化の相手先はシームで受ける。

// クラス反射情報
// ---------------------------------------------------------------------------

/// メンバ記述子のモデル。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MemberDescriptor {
    /// ビットオフセット。
    pub bit_offset: i32,
    /// 要素数。
    pub element_count: u16,
}

/// ビットオフセットの初期化。
///
/// クラスから名前で記述子を 2 度引く（2 度目は結果を捨てる原典の
/// 呼び出し順をそのまま写す）。記述子があれば、基準オフセットへ
/// そのビットオフセットを加えたものを自分のオフセットとする。
/// 無ければ 0 のまま。
pub fn init_bit_offset(
    base_offset: i32,
    lookup: &dyn Fn(&str) -> Option<MemberDescriptor>,
    name: &str,
) -> i32 {
    let mut offset = 0;
    let descriptor = lookup(name);
    let _ = lookup(name);
    if let Some(d) = descriptor {
        offset = base_offset + d.bit_offset;
    }
    offset
}

/// 変体（型付き値）のモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct VariantModel {
    /// 型識別トークン。
    pub type_token: u32,
    /// データ実体。
    pub data: Vec<u8>,
}

/// 型情報に基づくデータ設定。
///
/// 型トークンから型情報を 2 度引く（2 度目は捨てる）。要素数が
/// 0x40 以下なら型を設定し、要素数バイト分を複写して 0 を返す。
/// 超過すれば何もせず 1 を返す。
pub fn variant_set_data(
    variant: &mut VariantModel,
    src: &[u8],
    type_token: u32,
    lookup_type: &dyn Fn(u32) -> MemberDescriptor,
) -> i32 {
    let info = lookup_type(type_token);
    let _ = lookup_type(type_token);
    if info.element_count <= 0x40 {
        variant.type_token = type_token;
        let count = info.element_count as usize;
        variant.data = src[..count].to_vec();
        return 0;
    }
    1
}

/// クラス記録のモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct ClassRecord {
    /// インターフェース数。
    pub num_interfaces: i32,
    /// 列挙の識別トークン列。
    pub enums: Vec<u32>,
    /// メンバ列。
    pub members: Vec<MemberRecord>,
    /// 基底クラスの識別トークン。
    pub parent_token: Option<u32>,
}

/// メンバ記録のモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct MemberRecord {
    /// 名前。
    pub name: String,
    /// 型。
    pub member_type: u16,
    /// 副型。
    pub subtype: u16,
    /// 配列サイズ。
    pub array_size: u16,
    /// フラグ。
    pub flags: u16,
    /// 所属クラスの識別トークン（無ければ空）。
    pub class_token: Option<u32>,
    /// クラス列挙の識別トークン（無ければ空）。
    pub class_enum_token: Option<u32>,
    /// 基底クラスチェーン（書き出し順）。
    pub parent_chain: Vec<u32>,
}

/// クラス書き出しのアーカイブシーム。
pub trait ClassArchive {
    /// 整数を 1 つ書く。
    fn write_int(&mut self, value: i32);
    /// 16 ビット値を 1 つ書く。
    fn write_u16(&mut self, value: u16);
    /// 名前文字列を書く。
    fn write_name(&mut self, name: &str);
    /// 列挙またはクラス列挙をトークンで書く。
    fn write_enum(&mut self, token: u32);
    /// 基底クラス記録を再帰的に書く。
    fn write_parent_class(&mut self, token: u32);
    /// 書き出しを終える。
    fn finish(&mut self);
}

/// クラス記録のストリーム書き出し。
///
/// アーカイブ初期化の後、インターフェース数、各列挙、列挙数、
/// 各メンバ、メンバ数の順に書く。メンバごとの処理は:
/// 型が 0x18 か 0x1f なら副型の要素数（2 度引く）×8 をフラグへ
/// xor し副型を 0 へ戻す。フラグ 0x400 があれば落とし、副型を
/// 代替型として退避して型を 0x13 へ替える。所属クラスがあり
/// 型・副型とも 0x14 でなければ基底チェーンを順に書き出す。
/// クラス列挙があれば書く。最後に名前、型、副型、代替型
/// （あれば）、配列サイズ、フラグを書く。
pub fn write_class_to_stream(
    record: &ClassRecord,
    archive: &mut dyn ClassArchive,
    lookup_type: &dyn Fn(u16) -> MemberDescriptor,
) {
    archive.write_int(record.num_interfaces);
    for token in &record.enums {
        archive.write_enum(*token);
    }
    archive.write_int(record.enums.len() as i32);
    for member in &record.members {
        let mut info = member.clone();
        if info.member_type == 0x18 || info.member_type == 0x1f {
            let width = lookup_type(info.subtype).element_count;
            let _ = lookup_type(info.subtype);
            info.flags ^= width * 8;
            info.subtype = 0;
        }
        let mut alt_type = 0u16;
        if info.flags & 0x400 != 0 {
            info.flags ^= 0x400;
            if info.subtype != 0 {
                alt_type = info.subtype;
            }
            info.subtype = info.member_type;
            info.member_type = 0x13;
        }
        if member.class_token.is_some() && member.member_type != 0x14 && member.subtype != 0x14 {
            for parent in &member.parent_chain {
                archive.write_parent_class(*parent);
            }
        }
        if let Some(token) = member.class_enum_token {
            archive.write_enum(token);
        }
        archive.write_name(&info.name);
        archive.write_u16(info.member_type);
        archive.write_u16(info.subtype);
        if alt_type != 0 {
            archive.write_u16(alt_type);
        }
        archive.write_u16(info.array_size);
        archive.write_u16(info.flags);
    }
    archive.write_int(record.members.len() as i32);
    archive.finish();
}

/// 署名計算。
///
/// チェック値オブジェクトへ自クラスを書き出し、ローカル限定
/// フラグが無ければ基底クラスをたどって繰り返す（基底取得は
/// 各回 2 度呼ぶ原典の順序を写す）。最後にチェック値を 2 度
/// 取得し、2 度目の値を返す。
pub fn compute_class_signature(
    classes: &[ClassRecord],
    start: usize,
    signature_flags: u32,
    write_to_crc: &dyn Fn(&ClassRecord, &mut u32),
    parent_of: &dyn Fn(&ClassRecord) -> Option<usize>,
    crc_finish: &dyn Fn(&u32) -> u32,
) -> u32 {
    let mut crc = 0u32;
    let recurse = signature_flags & 1 == 0;
    let mut current = Some(start);
    while let Some(index) = current {
        let class = &classes[index];
        write_to_crc(class, &mut crc);
        if !recurse {
            break;
        }
        let parent = parent_of(class);
        let _ = parent_of(class);
        current = parent;
    }
    let _ = crc_finish(&crc);
    crc_finish(&crc)
}

/// メンバ値の変体取得の結果コード。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberValueOutcome {
    /// 早期成功（解決シームが非 0 を返した）。
    EarlyResult(i32),
    /// クラス参照型（0x14）として出力された。
    ClassReference,
    /// 列挙型（0x18）として出力された。
    EnumValue,
    /// 汎用設定へフォールバックした。
    Fallback(i32),
}

/// メンバ値の変体取得。
///
/// 解決シームを 2 度呼び（2 度目の結果は捨てる）、その値が非 0
/// なら早期に返す。メンバ型が 0x14 なら記述子シーム（2 度呼び）
/// の結果を出力記述子とし、型 0x14・データを出力へ入れる。
/// 0x18 なら記述子と符号付き値読み取り（各 2 度呼び）の結果を
/// 出力へ入れる。それ以外は出力側の設定シームへ型を渡し、
/// その戻りを結果として返す。
#[allow(clippy::too_many_arguments)]
pub fn get_member_value(
    member_type: u8,
    resolve: &dyn Fn() -> i32,
    class_descriptor: &dyn Fn() -> u32,
    enum_descriptor: &dyn Fn() -> u32,
    read_signed: &dyn Fn() -> i64,
    set_data_fallback: &dyn Fn(u8) -> i32,
    out_descriptor: &mut u32,
    out_enum_value: &mut i64,
    out_type: &mut u8,
) -> MemberValueOutcome {
    let result = resolve();
    let _ = resolve();
    if result != 0 {
        return MemberValueOutcome::EarlyResult(result);
    }
    if member_type == 0x14 {
        let descriptor = class_descriptor();
        let _ = class_descriptor();
        *out_type = 0x14;
        *out_descriptor = descriptor;
        return MemberValueOutcome::ClassReference;
    }
    if member_type == 0x18 {
        let descriptor = enum_descriptor();
        let _ = enum_descriptor();
        let value = read_signed();
        let _ = read_signed();
        *out_enum_value = value;
        *out_descriptor = descriptor;
        *out_type = 0x18;
        return MemberValueOutcome::EnumValue;
    }
    MemberValueOutcome::Fallback(set_data_fallback(member_type))
}

// ---------------------------------------------------------------------------