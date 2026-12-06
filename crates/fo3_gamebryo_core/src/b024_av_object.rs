//! # シーングラフオブジェクト（AV オブジェクト）
//!
//! リスト走査・子への一括適用・深い等値比較・リンク保存・
//! ビューア文字列生成と、1 バイトフィールドの設定を実装する。
//! 基底クラスの処理や文字列整形は名前つきシームとして明示する。

/// 1 バイトフィールドの設定（設定して自身を返す）。
pub fn set_byte_field(field: &mut u8, value: u8) -> &mut u8 {
    *field = value;
    field
}

/// リスト項目への走査適用。
///
/// 各項目について保持者の判定（シーム）が偽の場合だけ、
/// 項目側の処理（シーム）を呼ぶ。
pub fn apply_to_list_items(
    items: &[usize],
    holder_accepts: &dyn Fn(usize) -> bool,
    visit: &mut dyn FnMut(usize),
) {
    for &item in items {
        if !holder_accepts(item) {
            visit(item);
        }
    }
}

/// 子オブジェクト列への一括適用。
///
/// 事前チェック（シーム引数）が偽なら即座に false。そうでなければ
/// 子列の各要素（無い要素は飛ばす）へ適用し、最後に末尾オブジェクトへ
/// 適用して true を返す。
pub fn visit_children(
    precheck_ok: bool,
    children: &[Option<usize>],
    last: Option<usize>,
    apply: &mut dyn FnMut(usize),
) -> bool {
    if !precheck_ok {
        return false;
    }
    for child in children.iter().flatten() {
        apply(*child);
    }
    if let Some(last) = last {
        apply(last);
    }
    true
}

/// 深い等値比較が可能なオブジェクトのシーム。
pub trait AvComparable {
    /// 基底部分の等値判定。
    fn base_equal_to(&self, other: &dyn AvComparable) -> bool;
    /// フラグ群。
    fn flags(&self) -> u32;
    /// 変換が相手と異なるかどうか（真なら不一致）。
    fn transform_differs(&self, other: &dyn AvComparable) -> bool;
    /// プロパティ列（要素が無い場合もある）。
    fn properties(&self) -> Vec<Option<&dyn AvComparable>>;
    /// 衝突オブジェクト。
    fn collision(&self) -> Option<&dyn AvComparable>;
}

/// AV オブジェクトの深い等値比較。
///
/// 順序: 基底判定 → フラグ第 0 ビットの排他 OR があれば不一致 →
/// 変換が異なれば不一致 → プロパティ数が違えば不一致 →
/// プロパティ列を対に辿り、有無の食い違いや再帰比較の失敗で不一致 →
/// 衝突オブジェクトは両方あれば再帰比較、片方だけなら不一致。
pub fn av_object_is_equal(a: &dyn AvComparable, b: &dyn AvComparable) -> bool {
    if !a.base_equal_to(b) {
        return false;
    }
    if (a.flags() ^ b.flags()) & 1 != 0 {
        return false;
    }
    if a.transform_differs(b) {
        return false;
    }
    let props_a = a.properties();
    let props_b = b.properties();
    if props_a.len() != props_b.len() {
        return false;
    }
    if !props_a.is_empty() {
        for (pa, pb) in props_a.iter().zip(props_b.iter()) {
            match (pa, pb) {
                (Some(_), None) | (None, Some(_)) => return false,
                (Some(x), Some(y)) => {
                    if !av_object_is_equal(*x, *y) {
                        return false;
                    }
                }
                (None, None) => {}
            }
        }
    }
    match (a.collision(), b.collision()) {
        (Some(x), Some(y)) => {
            if !av_object_is_equal(x, y) {
                return false;
            }
        }
        (None, None) => {}
        _ => return false,
    }
    true
}

/// リンク保存のシーム。
pub trait AvSaveStream {
    /// 基底のリンク保存。
    fn save_base_links(&mut self);
    /// 32 ビット値の直列化。
    fn serialize_u32(&mut self, value: u32);
    /// 付帯フィールド（行列前）の保存。
    fn save_field58(&mut self);
    /// 行列の保存。
    fn save_matrix(&mut self);
    /// リンク ID の保存。
    fn save_link_id(&mut self, id: usize);
}

/// 保存対象の AV オブジェクト側フィールド。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AvSaveSource {
    /// フィールド 30 の値。
    pub field_30: u32,
    /// フィールド 64 の値。
    pub field_64: u32,
    /// リスト要素（順序つき）。
    pub elements: Vec<usize>,
    /// 衝突オブジェクトのリンク ID。
    pub collision_link: usize,
}

/// AV オブジェクトのバイナリ保存。
///
/// 順序: 基底リンク保存 → フィールド 30 → 付帯フィールド → 行列 →
/// フィールド 64 → 要素数の直列化 → 要素がある場合はリンク ID を
/// 逆順に保存 → 衝突オブジェクトのリンク ID 保存。
pub fn save_av_object(source: &AvSaveSource, stream: &mut dyn AvSaveStream) {
    stream.save_base_links();
    stream.serialize_u32(source.field_30);
    stream.save_field58();
    stream.save_matrix();
    stream.serialize_u32(source.field_64);
    let count = source.elements.len() as i32;
    stream.serialize_u32(count as u32);
    if count > 0 {
        for i in (0..count).rev() {
            stream.save_link_id(source.elements[i as usize]);
        }
    }
    stream.save_link_id(source.collision_link);
}

/// ビューア文字列の受け口シーム。
pub trait AvStringSink {
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: String);
}

/// ビューア文字列の材料（整形済み文字列はシームとして受ける）。
pub struct AvViewerMaterial<'a> {
    /// クラス名エントリ。
    pub class_entry: &'a str,
    /// 付帯フィールドのエントリ群（順序固定で 6 件）。
    pub field_entries: [&'a str; 6],
    /// テキストソースのエントリ。
    pub text_entry: &'a str,
    /// 要素エントリ列（要素がある場合のみ使う）。
    pub element_entries: &'a [String],
    /// プロパティオブジェクトのエントリ（ある場合のみ）。
    pub property_entry: Option<&'a str>,
}

/// AV オブジェクトのビューア文字列生成（部分着地: 整形はシーム、
/// フラグのビット抽出と追加順序はここで実装する）。
///
/// 順序: 基底（シーム）→ クラス名 → ビット 0 → ビット 11（立っている場合）
/// → フィールドエントリ 6 件 → テキスト → ビット 1・2・4・3 →
/// 要素エントリ（要素がある場合）→ プロパティ（ある場合）→
/// ビット 10（立っている場合）→ ビット 13（立っている場合）。
/// フラグエントリの整形は `format_flag` シームへ委ねる。
pub fn append_av_viewer_strings(
    sink: &mut dyn AvStringSink,
    flags: u32,
    material: &AvViewerMaterial<'_>,
    base_strings: &dyn Fn(&mut dyn AvStringSink),
    format_flag: &dyn Fn(&str, bool) -> String,
) {
    base_strings(sink);
    sink.add(material.class_entry.to_string());
    let bit = |shift: u32| ((flags >> shift) & 1) != 0;
    sink.add(format_flag("bit0", bit(0)));
    if bit(11) {
        sink.add(format_flag("bit11", true));
    }
    for entry in material.field_entries {
        sink.add(entry.to_string());
    }
    sink.add(material.text_entry.to_string());
    sink.add(format_flag("bit1", bit(1)));
    sink.add(format_flag("bit2", bit(2)));
    sink.add(format_flag("bit4", bit(4)));
    sink.add(format_flag("bit3", bit(3)));
    if !material.element_entries.is_empty() {
        for entry in material.element_entries {
            sink.add(entry.clone());
        }
    }
    if let Some(entry) = material.property_entry {
        sink.add(entry.to_string());
    }
    if bit(10) {
        sink.add(format_flag("bit10", true));
    }
    if bit(13) {
        sink.add(format_flag("bit13", true));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_field_setter() {
        let mut field = 0u8;
        set_byte_field(&mut field, 0xAB);
        assert_eq!(field, 0xAB);
    }

    #[test]
    fn list_items_visit_only_rejected() {
        let mut visited = Vec::new();
        apply_to_list_items(&[1, 2, 3], &|id| id == 2, &mut |id| visited.push(id));
        assert_eq!(visited, [1, 3]);
    }

    #[test]
    fn visit_children_order_and_precheck() {
        let mut seen = Vec::new();
        assert!(visit_children(true, &[Some(1), None, Some(2)], Some(9), &mut |id| {
            seen.push(id)
        }));
        assert_eq!(seen, [1, 2, 9]);
        let mut seen2 = Vec::new();
        assert!(!visit_children(false, &[Some(1)], None, &mut |id| seen2.push(id)));
        assert!(seen2.is_empty());
    }

    struct Node {
        flags: u32,
        transform_diff: bool,
        props: Vec<Option<Node>>,
        collision: Option<Box<Node>>,
    }

    impl AvComparable for Node {
        fn base_equal_to(&self, _other: &dyn AvComparable) -> bool {
            true
        }
        fn flags(&self) -> u32 {
            self.flags
        }
        fn transform_differs(&self, _other: &dyn AvComparable) -> bool {
            self.transform_diff
        }
        fn properties(&self) -> Vec<Option<&dyn AvComparable>> {
            self.props
                .iter()
                .map(|p| p.as_ref().map(|n| n as &dyn AvComparable))
                .collect()
        }
        fn collision(&self) -> Option<&dyn AvComparable> {
            self.collision
                .as_deref()
                .map(|n| n as &dyn AvComparable)
        }
    }

    fn node(flags: u32) -> Node {
        Node {
            flags,
            transform_diff: false,
            props: Vec::new(),
            collision: None,
        }
    }

    #[test]
    fn deep_equality_cases() {
        assert!(av_object_is_equal(&node(0), &node(2)));
        assert!(!av_object_is_equal(&node(0), &node(1)));
        let mut with_prop = node(0);
        with_prop.props = vec![Some(node(0))];
        assert!(!av_object_is_equal(&with_prop, &node(0)));
        let mut with_prop2 = node(0);
        with_prop2.props = vec![Some(node(0))];
        assert!(av_object_is_equal(&with_prop, &with_prop2));
        let mut diff = node(0);
        diff.transform_diff = true;
        assert!(!av_object_is_equal(&diff, &node(0)));
    }

    struct SaveRecorder {
        events: Vec<String>,
    }

    impl AvSaveStream for SaveRecorder {
        fn save_base_links(&mut self) {
            self.events.push("base".into());
        }
        fn serialize_u32(&mut self, value: u32) {
            self.events.push(format!("u32:{value}"));
        }
        fn save_field58(&mut self) {
            self.events.push("f58".into());
        }
        fn save_matrix(&mut self) {
            self.events.push("mtx".into());
        }
        fn save_link_id(&mut self, id: usize) {
            self.events.push(format!("link:{id}"));
        }
    }

    #[test]
    fn save_order_and_reverse_links() {
        let source = AvSaveSource {
            field_30: 10,
            field_64: 20,
            elements: vec![5, 6, 7],
            collision_link: 99,
        };
        let mut recorder = SaveRecorder { events: Vec::new() };
        save_av_object(&source, &mut recorder);
        assert_eq!(
            recorder.events,
            [
                "base", "u32:10", "f58", "mtx", "u32:20", "u32:3", "link:7", "link:6", "link:5",
                "link:99"
            ]
        );
    }
}
