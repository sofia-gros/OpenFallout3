//! B038 下書き: アニメーションノート群の計算トレース移植。
//!
//! 対象は単一ノートの一致判定、ノート集合のストリーム登録、バイナリ読み書き、
//! 子オブジェクトのリンク、ビューア文字列の生成である。ストリームや確保器など
//! 外部系への呼出は名前つきシーム（クロージャ／トレイト）として明示する。

/// 単一のアニメーションノート。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimNote {
    /// ノート種別。
    pub note_type: i32,
    /// 時刻。
    pub time: f32,
}

impl AnimNote {
    /// 同一オブジェクトであり、種別と時刻が共に一致すれば真。
    pub fn matches(&self, other: &AnimNote, is_same_object: bool) -> bool {
        if is_same_object && self.note_type == other.note_type && self.time == other.time {
            return true;
        }
        false
    }

    /// 時刻付きテキスト項目から時刻を取り込み、常に真を返す。
    pub fn set_from_timed_text(&mut self, entry_time: f32) -> bool {
        self.time = entry_time;
        true
    }

    /// ビューア文字列を生成する。基底分をシームで先に追加し、次に時刻、
    /// 最後に要求種別（1 は掴み IK、それ以外は通常ノート）を追加する。
    pub fn get_viewer_strings(
        &self,
        request_type: i32,
        base: &mut dyn FnMut(&mut Vec<(String, String)>),
        strings: &mut Vec<(String, String)>,
    ) {
        base(strings);
        strings.push(("Time".to_string(), format!("{}", self.time)));
        match request_type {
            1 => strings.push(("Type".to_string(), "GrabIK".to_string())),
            _ => strings.push(("Type".to_string(), "AnimNote".to_string())),
        }
    }
}

/// ストリーム登録が可能な要素のシーム。
pub trait StreamRegisterable {
    /// 登録を行い、成否を返す。
    fn register_streamables(&mut self) -> bool;
}

/// ノート集合。
pub struct AnimNotes {
    /// 基底オブジェクトの登録結果シーム。
    pub base_register_ok: bool,
    /// 子ノート群。
    pub notes: Vec<Box<dyn StreamRegisterable>>,
}

impl AnimNotes {
    /// 基底を登録し、失敗したら即座に偽で打ち切る形で子を順に登録する。
    /// ループ条件に結果が含まれるため、失敗した子で後続は呼ばれない。
    pub fn register_streamables(&mut self) -> bool {
        let mut result = true;
        if !self.base_register_ok {
            result = false;
        }
        let mut i = 0;
        while i < self.notes.len() && result {
            result = self.notes[i].register_streamables();
            i += 1;
        }
        result
    }

    /// 保存: 基底保存シームの後、ノート数を書き、各ノートのリンク ID を順に書く。
    pub fn save_binary(
        &self,
        base_save: &mut dyn FnMut(),
        write_count: &mut dyn FnMut(u16),
        save_link_id: &mut dyn FnMut(usize),
    ) {
        base_save();
        write_count(self.notes.len() as u16);
        for i in 0..self.notes.len() {
            save_link_id(i);
        }
    }
}

/// フェードノードの確保結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeNode {
    /// 初期化済みか。
    pub initialized: bool,
    /// フェード用 vtable が設定されたか。
    pub has_fade_vtable: bool,
}

/// フェードノードを 0x10 バイト確保して生成する。確保に失敗すれば None。
pub fn create_fade_node(mut allocate: impl FnMut(usize) -> Option<FadeNode>) -> Option<FadeNode> {
    let allocated = allocate(0x10);
    match allocated {
        Some(mut node) => {
            node.initialized = true;
            node.has_fade_vtable = true;
            Some(node)
        }
        None => None,
    }
}

/// 参照カウント付きオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefCounted {
    /// 参照カウント。
    pub ref_count: u32,
}

impl RefCounted {
    /// 参照カウントを 1 増やす。
    pub fn inc_ref_count(&mut self) {
        self.ref_count += 1;
    }
}

/// 子オブジェクトのリンク: 基底リンクの後、ストリームから読み込まれた
/// オブジェクトを順に取り、各々の参照カウントを増やす。
pub fn link_objects(
    object_count: u16,
    base_link: &mut dyn FnMut(),
    loaded: &mut [RefCounted],
    get_loaded_object: &mut dyn FnMut() -> usize,
    out_objects: &mut [usize],
) {
    base_link();
    for i in 0..object_count as usize {
        let idx = get_loaded_object();
        out_objects[i] = idx;
        loaded[idx].inc_ref_count();
    }
}

/// バイナリ読み込み用の値ソースシーム。
pub trait BinaryValueSource {
    /// u32 値を 1 つ読む。
    fn read_u32(&mut self) -> u32;
    /// u16 値を 1 つ読む。
    fn read_u16(&mut self) -> u16;
}

/// 2 つの不明フィールドを持つ読み込みオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BinaryFieldsObject {
    /// オフセット 0x08 の値。
    pub field_08: u32,
    /// オフセット 0x0c の値。
    pub field_0c: u32,
}

impl BinaryFieldsObject {
    /// グループ読み込みシームの後、2 フィールドを順に読み込む。
    pub fn read_binary_fields(
        &mut self,
        read_group: &mut dyn FnMut(),
        source: &mut dyn BinaryValueSource,
    ) {
        read_group();
        self.field_08 = source.read_u32();
        self.field_0c = source.read_u32();
    }

    /// 基底読み込みシームの後、2 フィールドを順に読み込む別系統の読み込み。
    pub fn load_binary(&mut self, base_load: &mut dyn FnMut(), source: &mut dyn BinaryValueSource) {
        base_load();
        self.field_08 = source.read_u32();
        self.field_0c = source.read_u32();
    }
}

/// 子を持つノードのバイナリ読み込み。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChildNode {
    /// 子の数。
    pub child_count: u16,
    /// 子配列が確保されたか。
    pub children_allocated: bool,
}

impl ChildNode {
    /// 基底読み込みの後、子数を読み、0 より大きければ子配列を確保し、
    /// 子の数だけストリーム状態リセットシームを呼ぶ。
    pub fn load_binary(
        &mut self,
        base_load: &mut dyn FnMut(),
        source: &mut dyn BinaryValueSource,
        reset_stream_state: &mut dyn FnMut(),
    ) {
        base_load();
        self.child_count = source.read_u16();
        if self.child_count > 0 {
            self.children_allocated = true;
        }
        for _ in 0..self.child_count {
            reset_stream_state();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Reg(bool, std::rc::Rc<std::cell::Cell<u32>>);
    impl StreamRegisterable for Reg {
        fn register_streamables(&mut self) -> bool {
            self.1.set(self.1.get() + 1);
            self.0
        }
    }

    #[test]
    fn matches_requires_same_type_and_time() {
        let a = AnimNote { note_type: 3, time: 1.5 };
        let b = AnimNote { note_type: 3, time: 1.5 };
        assert!(a.matches(&b, true));
        assert!(!a.matches(&b, false));
        assert!(!a.matches(&AnimNote { note_type: 4, time: 1.5 }, true));
        assert!(!a.matches(&AnimNote { note_type: 3, time: 2.5 }, true));
    }

    #[test]
    fn register_stops_at_first_failure() {
        let counter = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let mut notes = AnimNotes {
            base_register_ok: true,
            notes: vec![
                Box::new(Reg(true, counter.clone())),
                Box::new(Reg(false, counter.clone())),
                Box::new(Reg(true, counter.clone())),
            ],
        };
        assert!(!notes.register_streamables());
        assert_eq!(counter.get(), 2);
    }

    #[test]
    fn viewer_strings_grab_ik() {
        let note = AnimNote { note_type: 0, time: 0.25 };
        let mut out = Vec::new();
        note.get_viewer_strings(1, &mut |_| {}, &mut out);
        assert_eq!(
            out,
            vec![
                ("Time".to_string(), "0.25".to_string()),
                ("Type".to_string(), "GrabIK".to_string())
            ]
        );
    }

    #[test]
    fn fade_node_none_on_alloc_failure() {
        assert_eq!(create_fade_node(|_| None), None);
        let n = create_fade_node(|size| {
            assert_eq!(size, 0x10);
            Some(FadeNode { initialized: false, has_fade_vtable: false })
        });
        assert_eq!(n, Some(FadeNode { initialized: true, has_fade_vtable: true }));
    }
}
