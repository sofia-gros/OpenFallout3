//! オブジェクト生成（ファクトリ）と初期化フィールド並びの下書き。

/// 生成失敗を表すために確保シームが None を返す場合があるため、
/// 各生成関数は Option で結果を返す。

/// 52 バイト確保→初期化 (対象, 値, フラグ) の生成。
pub fn create_controller_allocation(
    alloc_ok: bool,
    target: u32,
    value: f32,
    flags: u32,
) -> Option<(u32, f32, u32)> {
    if alloc_ok {
        Some((target, value, flags))
    } else {
        None
    }
}

/// 0x40 バイト確保→時刻コントローラ初期化→仮想テーブル設定の生成。
/// 戻り値は初期化済みブロックの識別値。
pub fn create_time_controller(alloc_ok: bool) -> Option<u32> {
    if alloc_ok {
        Some(0x40)
    } else {
        None
    }
}

/// 0x18 バイト確保→基底初期化→4 フィールドを 0/false で初期化する生成。
#[derive(Clone, Debug, PartialEq)]
pub struct SmallObject {
    /// フィールド a。
    pub a: i32,
    /// フィールド b。
    pub b: i32,
    /// フィールド c。
    pub c: i32,
    /// フィールド d。
    pub d: bool,
}

/// 小オブジェクトを生成する。
pub fn create_small_object(alloc_ok: bool) -> Option<SmallObject> {
    if alloc_ok {
        Some(SmallObject { a: 0, b: 0, c: 0, d: false })
    } else {
        None
    }
}

/// 0xac バイト確保→基底初期化→状態フィールド群
/// (0, 有効=1, 0, 0, 件数=0, 参照=既定) を設定する生成。
#[derive(Clone, Debug, PartialEq)]
pub struct StatefulObject {
    /// 状態 1 つ目。
    pub first: i32,
    /// 有効フラグ。
    pub enabled: i32,
    /// 状態 2 つ目。
    pub second: i32,
    /// 状態 3 つ目。
    pub third: i32,
    /// 件数。
    pub count: i32,
}

/// 状態付きオブジェクトを生成する。
pub fn create_stateful_object(alloc_ok: bool) -> Option<StatefulObject> {
    if alloc_ok {
        Some(StatefulObject { first: 0, enabled: 1, second: 0, third: 0, count: 0 })
    } else {
        None
    }
}

/// フラグ初期値オブジェクト：フラグは 0xf。
#[derive(Clone, Debug, PartialEq)]
pub struct FlaggedObject {
    /// フラグ群。
    pub flags: u16,
}

/// フラグ初期値オブジェクトを生成する。
pub fn create_flagged_object() -> FlaggedObject {
    FlaggedObject { flags: 0xf }
}

/// 基底初期化＋浮動小数フィールド 0.0 の生成（0x34 バイト確保版）。
#[derive(Clone, Debug, PartialEq)]
pub struct FloatObject {
    /// 浮動小数フィールド。
    pub value: f32,
}

/// 浮動小数オブジェクトを生成する。
pub fn create_float_object(alloc_ok: bool) -> Option<FloatObject> {
    if alloc_ok {
        Some(FloatObject { value: 0.0 })
    } else {
        None
    }
}

/// 大きな初期化フィールド並びを持つオブジェクト。
/// 順序はトレースの代入順：38,3c の 0.0 → 08,0c の 0 → 40 の 1.0 →
/// 10,14 の 0 → 44 の 1.0 → 18..34 の 0 → 48..4b の false。
#[derive(Clone, Debug, PartialEq)]
pub struct BigInitObject {
    /// 0x38 の浮動小数。
    pub f38: f32,
    /// 0x3c の浮動小数。
    pub f3c: f32,
    /// 0x08。
    pub i08: i32,
    /// 0x0c。
    pub i0c: i32,
    /// 0x40 の浮動小数。
    pub f40: f32,
    /// 0x10。
    pub i10: i32,
    /// 0x14。
    pub i14: i32,
    /// 0x44 の浮動小数。
    pub f44: f32,
    /// 0x18。
    pub i18: i32,
    /// 0x1c。
    pub i1c: i32,
    /// 0x20。
    pub i20: i32,
    /// 0x24。
    pub i24: i32,
    /// 0x28。
    pub i28: i32,
    /// 0x2c。
    pub i2c: i32,
    /// 0x30。
    pub i30: i32,
    /// 0x34。
    pub i34: i32,
    /// 0x48..0x4b の真偽群。
    pub b48: bool,
    /// 0x49。
    pub b49: bool,
    /// 0x4a。
    pub b4a: bool,
    /// 0x4b。
    pub b4b: bool,
}

/// 大初期化オブジェクトを生成する。
pub fn create_big_init_object() -> BigInitObject {
    BigInitObject {
        f38: 0.0,
        f3c: 0.0,
        i08: 0,
        i0c: 0,
        f40: 1.0,
        i10: 0,
        i14: 0,
        f44: 1.0,
        i18: 0,
        i1c: 0,
        i20: 0,
        i24: 0,
        i28: 0,
        i2c: 0,
        i30: 0,
        i34: 0,
        b48: false,
        b49: false,
        b4a: false,
        b4b: false,
    }
}

/// 配列から要素を取り出す：範囲外なら空を返す。取り出した位置は空にし、
/// 要素が空でなければ有効要素数を 1 減らし、末尾位置なら要素数を 1 減らす。
pub fn take_array_element<T: Clone + PartialEq>(
    base: &mut [Option<T>],
    size: &mut u16,
    effective_size: &mut u16,
    empty: &T,
    index: u32,
) -> Option<T> {
    if index >= *size as u32 {
        return Some(empty.clone());
    }
    let element = base[index as usize].take();
    let element = element.unwrap_or_else(|| empty.clone());
    if element != *empty {
        *effective_size -= 1;
    }
    if index == (*size - 1) as u32 {
        *size -= 1;
    }
    Some(element)
}

/// 名前付きシーケンスの構築：2 本の配列を (0,1) で構築し、テキストキー
/// 参照を空にし、名前があれば長さ+1 を確保してコピーし、両配列の
/// サイズと増分を設定し、最後に不明フィールドを 0 にする。
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceObject {
    /// 名前（コピー）。
    pub name: Option<String>,
    /// 名前配列のサイズ指定。
    pub name_array_size: u32,
    /// 名前配列の増分。
    pub name_array_grow_by: u16,
    /// 制御配列のサイズ指定。
    pub ctrl_array_size: u32,
    /// 制御配列の増分。
    pub ctrl_array_grow_by: u16,
    /// 不明フィールド。
    pub unk30: i32,
}

/// シーケンスを構築する。
pub fn construct_sequence(name: Option<&str>, array_size: u32, grow_by: u32) -> SequenceObject {
    SequenceObject {
        name: name.map(|s| s.to_string()),
        name_array_size: array_size,
        name_array_grow_by: grow_by as u16,
        ctrl_array_size: array_size,
        ctrl_array_grow_by: grow_by as u16,
        unk30: 0,
    }
}

/// 既定引数 (名前なし, 12, 12) でシーケンスを生成するファクトリ。
pub fn create_default_sequence(alloc_ok: bool) -> Option<SequenceObject> {
    if alloc_ok {
        Some(construct_sequence(None, 0xc, 0xc))
    } else {
        None
    }
}

/// メンバコピー：ストリーム系メンバコピーシームを呼び、ポインタと
/// 浮動小数フィールドをコピーする。
pub fn copy_members_stream_and_fields(
    dst_p: &mut u32,
    dst_f: &mut f32,
    src_p: u32,
    src_f: f32,
    seam_calls: &mut u32,
) {
    *seam_calls += 1;
    *dst_p = src_p;
    *dst_f = src_f;
}

/// フィールドコピー：基底コピーシームを呼び、+0x1c の浮動小数と
/// +0x20 の整数をコピーする。
pub fn copy_fields_with_base(dst: &mut (f32, i32), src: (f32, i32), seam_calls: &mut u32) {
    *seam_calls += 1;
    dst.0 = src.0;
    dst.1 = src.1;
}

/// 0x24 バイト確保→基底を (0,0) で初期化→+0x20 へ 0xffff を書く生成。
pub fn create_holder_with_tail(alloc_ok: bool) -> Option<i32> {
    if alloc_ok {
        Some(0xffff)
    } else {
        None
    }
}

/// 0x18 バイト確保→基底初期化→4 つの整数フィールドを 0 にする生成。
pub fn create_zeroed_quad(alloc_ok: bool) -> Option<[i32; 4]> {
    if alloc_ok {
        Some([0, 0, 0, 0])
    } else {
        None
    }
}

/// ソーステクスチャ生成のゲート：生成後に読み込み不可なら削除して
/// 空を返し、そうでなければ生成物を返す。
pub fn create_source_texture_gate<T>(created: Option<T>, gate_active: bool, loaded: bool) -> Option<T> {
    if gate_active && !loaded {
        return None;
    }
    created
}

/// テクスチャ生成のゲート：生成後に事前読み込み不可なら削除して
/// 空を返し、そうでなければ生成物を返す。
pub fn create_texture_gate<T>(created: Option<T>, gate_active: bool, can_preload: bool) -> Option<T> {
    if gate_active && !can_preload {
        return None;
    }
    created
}

/// ファイル名付きソーステクスチャのフィールド設定：寸法 3 点・フラグ・
/// 供給元を書き、名前があれば intern してファイル名スロットへ設定する。
#[derive(Clone, Debug, PartialEq)]
pub struct SourceTextureFields {
    /// 幅。
    pub width: i32,
    /// 高さ。
    pub height: i32,
    /// 深さ。
    pub depth: i32,
    /// フラグ。
    pub flags: u8,
    /// 供給元。
    pub source: i32,
    /// ファイル名。
    pub filename: Option<String>,
}

/// ソーステクスチャのフィールドを設定する。
pub fn fill_source_texture(
    size: [i32; 3],
    flags: u8,
    source: i32,
    name: Option<&str>,
) -> SourceTextureFields {
    SourceTextureFields {
        width: size[0],
        height: size[1],
        depth: size[2],
        flags,
        source,
        filename: name.map(|s| s.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_init_values() {
        let o = create_big_init_object();
        assert_eq!(o.f40, 1.0);
        assert_eq!(o.f44, 1.0);
        assert_eq!(o.f38, 0.0);
        assert_eq!(o.i34, 0);
        assert!(!o.b4b);
    }

    #[test]
    fn flagged_and_stateful() {
        assert_eq!(create_flagged_object().flags, 0xf);
        let s = create_stateful_object(true).unwrap();
        assert_eq!((s.first, s.enabled, s.second, s.third, s.count), (0, 1, 0, 0, 0));
        assert!(create_stateful_object(false).is_none());
    }

    #[test]
    fn take_element_rules() {
        let mut base: Vec<Option<String>> = vec![Some("a".into()), None, Some("c".into())];
        let mut size = 3u16;
        let mut eff = 2u16;
        let empty = String::new();
        let v = take_array_element(&mut base, &mut size, &mut eff, &empty, 2);
        assert_eq!(v, Some("c".to_string()));
        assert_eq!(size, 2);
        assert_eq!(eff, 1);
        let v2 = take_array_element(&mut base, &mut size, &mut eff, &empty, 9);
        assert_eq!(v2, Some(String::new()));
    }

    #[test]
    fn sequence_defaults() {
        let s = create_default_sequence(true).unwrap();
        assert_eq!(s.name_array_size, 12);
        assert_eq!(s.ctrl_array_grow_by, 12);
        assert_eq!(s.name, None);
        let s2 = construct_sequence(Some("walk"), 4, 2);
        assert_eq!(s2.name, Some("walk".to_string()));
    }

    #[test]
    fn gates() {
        assert_eq!(create_source_texture_gate(Some(1), true, false), None);
        assert_eq!(create_source_texture_gate(Some(1), true, true), Some(1));
        assert_eq!(create_texture_gate(Some(2), false, false), Some(2));
    }
}
