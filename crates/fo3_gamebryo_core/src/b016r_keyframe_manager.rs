//! # キーフレームマネージャの読み込み処理
//!
//! シーケンスデータの読み込み（旧版形式と新版形式）、保持オブジェクトの
//! 破棄、名前付きオブジェクトの生成・登録、シーケンスコントローラの
//! バイナリ読み込みを扱う。ストリームとオブジェクト生成は名前つき
//! シームとして分離し、版分岐と繰り返しの順序を再現する。

/// 旧版判定に使うバージョン境界。
pub const LEGACY_VERSION_BOUNDARY: u32 = 0x0401_0003;

/// キーフレーム読み込みのストリームシーム。
pub trait KeyframeStream {
    /// ストリームのバージョン。
    fn version(&self) -> u32;
    /// 基底部分の読み込みを行う。
    fn load_base(&mut self);
    /// 保留中データの件数を返す（旧版形式の前段で設定される）。
    fn pending_counts(&self) -> Vec<u32>;
    /// 保留中の名前列を返す。
    fn pending_names(&self) -> Vec<String>;
    /// 保留中の値列を返す。
    fn pending_values(&self) -> Vec<u32>;
    /// 保留中のリンク名列を返す。
    fn pending_link_names(&self) -> Vec<String>;
    /// 保留中データを破棄する。
    fn clear_pending(&mut self);
    /// オブジェクトを1件読み取る。
    fn read_object(&mut self) -> u32;
    /// 件数を読み取る。
    fn read_count(&mut self) -> u32;
    /// 真偽値を読み取る。
    fn read_flag(&mut self) -> bool;
    /// 文字列を読み取る。
    fn read_string(&mut self) -> String;
    /// 32ビット値を読み取る。
    fn read_u32(&mut self) -> u32;
    /// ストリーム状態をリセットする。
    fn reset_state(&mut self);
    /// リンク総数を設定する。
    fn set_num_links(&mut self, count: u32);
}

/// 読み込まれたシーケンス項目のモデル。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SequenceItem {
    /// 項目の識別子。
    pub id: u32,
    /// 追加フィールド（旧版形式で設定される値）。
    pub field_value: u32,
    /// 紐付けられた（名前、オブジェクト）列。
    pub sequences: Vec<(String, u32)>,
}

/// 項目生成のシーム。
pub trait ItemFactory {
    /// 名前と2つのサイズ指定から項目を生成する。
    fn create_item(&mut self, name: &str) -> SequenceItem;
    /// 識別子をキーに項目を登録する。
    fn register_item(&mut self, id: u32, item: SequenceItem);
}

/// マネージャ本体の読み込み処理。
///
/// 基底読み込みの後、バージョンが境界未満なら保留データから項目を
/// 組み立て、そうでなければストリームから直接項目を読み取って登録する。
pub fn load_keyframe_manager(
    stream: &mut dyn KeyframeStream,
    factory: &mut dyn ItemFactory,
) {
    stream.load_base();
    if stream.version() < LEGACY_VERSION_BOUNDARY {
        let counts = stream.pending_counts();
        let names = stream.pending_names();
        let values = stream.pending_values();
        let link_names = stream.pending_link_names();
        let mut link_index = 0usize;
        for (i, &count) in counts.iter().enumerate() {
            let mut item = factory.create_item(&names[i]);
            item.field_value = values[i];
            item.id = stream.read_object();
            let mut entries = count;
            while entries > 0 {
                entries -= 1;
                let link_name = link_names[link_index].clone();
                link_index += 1;
                let object = stream.read_object();
                item.sequences.push((link_name, object));
            }
            let id = item.id;
            factory.register_item(id, item);
        }
        stream.clear_pending();
    } else {
        let item_count = stream.read_count();
        for _ in 0..item_count {
            let mut item = SequenceItem::default();
            item.id = stream.read_object();
            let id = item.id;
            factory.register_item(id, item);
        }
    }
}

/// 保持オブジェクトの破棄シーム。
pub trait HolderDestroySeams {
    /// 内部マップの破棄処理。
    fn destroy_map(&mut self);
    /// 基底部分の破棄処理。
    fn base_destroy(&mut self);
    /// メモリ解放（サイズ指定）。
    fn delete_memory(&mut self, size: usize);
}

/// 保持オブジェクトを破棄する。
///
/// マップ破棄と基底破棄を行い、削除フラグ（ビット0）が立っていれば
/// 0x48 バイトとしてメモリを解放する。
pub fn destroy_holder(seams: &mut dyn HolderDestroySeams, flags: u32) {
    seams.destroy_map();
    seams.base_destroy();
    if flags & 1 != 0 {
        seams.delete_memory(0x48);
    }
}

/// 参照オブジェクト生成のシーム。
pub trait NamedObjectSeams {
    /// 参照オブジェクトを生成または解放し、成功したら識別子を返す。
    fn create_or_release_ref(&mut self, a: i32, b: i32, name: Option<&str>) -> Option<u32>;
    /// オブジェクトへ文字列を設定する。
    fn set_object_string(&mut self, object: u32, name: &str);
    /// オブジェクトの名前キーを取得する。
    fn object_key(&self, object: u32) -> u32;
    /// キーでオブジェクトを登録する。
    fn register_object(&mut self, key: u32, object: u32);
    /// オブジェクトの参照カウントを減らす。
    fn dec_ref_count(&mut self, object: u32);
}

/// 名前付きオブジェクトを生成して登録する。
///
/// 生成に失敗したら偽を返す。名前があれば文字列を設定し、名前キーを
/// キーとして登録し、参照カウントを減らしてから真を返す。
pub fn create_named_object(
    seams: &mut dyn NamedObjectSeams,
    a: i32,
    name: Option<&str>,
    b: i32,
) -> bool {
    let Some(object) = seams.create_or_release_ref(a, b, name) else {
        return false;
    };
    if let Some(name) = name {
        seams.set_object_string(object, name);
    }
    let key = seams.object_key(object);
    seams.register_object(key, object);
    seams.dec_ref_count(object);
    true
}

/// 保留中のシーケンスデータ（新版でない経路で蓄積される）。
#[derive(Default)]
pub struct PendingSequenceData {
    /// 名前列。
    pub names: Vec<String>,
    /// 値列。
    pub values: Vec<u32>,
    /// 要素数列。
    pub counts: Vec<u32>,
    /// リンク名列。
    pub link_names: Vec<String>,
}

/// シーケンスコントローラのバイナリ読み込み。
///
/// 基底読み込みの後、旧版形式では項目ごとに真偽値と名前を読み、
/// 真なら生成・登録経路へ、偽なら保留データへ蓄積する。新版形式では
/// リンク数を数えながら真の項目だけ生成・登録経路へ回す。
/// 生成・登録経路は `register_named` シームとして分離する。
pub fn load_sequence_controller(
    stream: &mut dyn KeyframeStream,
    pending: &mut PendingSequenceData,
    register_named: &mut dyn FnMut(&str, &str, u32),
) {
    stream.load_base();
    if stream.version() < LEGACY_VERSION_BOUNDARY {
        let mut remaining = stream.read_count();
        while remaining > 0 {
            remaining -= 1;
            let flag = stream.read_flag();
            let name = stream.read_string();
            if flag {
                let name2 = stream.read_string();
                let value = stream.read_u32();
                register_named(&name2, &name, value);
            } else {
                pending.names.push(name);
                let value = stream.read_u32();
                pending.values.push(value);
                stream.reset_state();
                let element_count = stream.read_count();
                pending.counts.push(element_count);
                for _ in 0..element_count {
                    let link = stream.read_string();
                    pending.link_names.push(link);
                }
                stream.reset_state();
            }
        }
    } else {
        let mut links = 0u32;
        let mut count = stream.read_count();
        while count > 0 {
            count -= 1;
            let flag = stream.read_flag();
            if flag {
                let name = stream.read_string();
                let name2 = stream.read_string();
                let value = stream.read_u32();
                register_named(&name2, &name, value);
            } else {
                stream.reset_state();
                links += 1;
            }
        }
        stream.set_num_links(links);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Default)]
    struct FakeStream {
        version: u32,
        counts: Vec<u32>,
        names: Vec<String>,
        values: Vec<u32>,
        links: Vec<String>,
        objects: VecDeque<u32>,
        reads: VecDeque<u32>,
        flags: VecDeque<bool>,
        strings: VecDeque<String>,
        links_set: Option<u32>,
        cleared: bool,
    }

    impl KeyframeStream for FakeStream {
        fn version(&self) -> u32 { self.version }
        fn load_base(&mut self) {}
        fn pending_counts(&self) -> Vec<u32> { self.counts.clone() }
        fn pending_names(&self) -> Vec<String> { self.names.clone() }
        fn pending_values(&self) -> Vec<u32> { self.values.clone() }
        fn pending_link_names(&self) -> Vec<String> { self.links.clone() }
        fn clear_pending(&mut self) { self.cleared = true; }
        fn read_object(&mut self) -> u32 { self.objects.pop_front().unwrap_or(0) }
        fn read_count(&mut self) -> u32 { self.reads.pop_front().unwrap_or(0) }
        fn read_flag(&mut self) -> bool { self.flags.pop_front().unwrap_or(false) }
        fn read_string(&mut self) -> String { self.strings.pop_front().unwrap_or_default() }
        fn read_u32(&mut self) -> u32 { self.reads.pop_front().unwrap_or(0) }
        fn reset_state(&mut self) {}
        fn set_num_links(&mut self, count: u32) { self.links_set = Some(count); }
    }

    #[derive(Default)]
    struct FakeFactory {
        items: Vec<(u32, SequenceItem)>,
    }

    impl ItemFactory for FakeFactory {
        fn create_item(&mut self, _name: &str) -> SequenceItem { SequenceItem::default() }
        fn register_item(&mut self, id: u32, item: SequenceItem) { self.items.push((id, item)); }
    }

    #[test]
    fn legacy_load_builds_items_from_pending() {
        let mut stream = FakeStream {
            version: 0x0400_0000,
            counts: vec![2],
            names: vec!["seq".into()],
            values: vec![77],
            links: vec!["l0".into(), "l1".into()],
            objects: [5, 6, 7].into_iter().collect(),
            ..Default::default()
        };
        let mut factory = FakeFactory::default();
        load_keyframe_manager(&mut stream, &mut factory);
        assert_eq!(factory.items.len(), 1);
        let (id, item) = &factory.items[0];
        assert_eq!(*id, 5);
        assert_eq!(item.field_value, 77);
        assert_eq!(item.sequences, vec![("l0".into(), 6), ("l1".into(), 7)]);
        assert!(stream.cleared);
    }

    #[test]
    fn modern_load_reads_items_directly() {
        let mut stream = FakeStream {
            version: 0x0401_0003,
            reads: [2].into_iter().collect(),
            objects: [11, 12].into_iter().collect(),
            ..Default::default()
        };
        let mut factory = FakeFactory::default();
        load_keyframe_manager(&mut stream, &mut factory);
        assert_eq!(factory.items.len(), 2);
        assert_eq!(factory.items[1].0, 12);
    }

    #[test]
    fn controller_legacy_pending_and_named() {
        let mut stream = FakeStream {
            version: 0x0400_0000,
            reads: [2, 100, 555, 1].into_iter().collect(),
            flags: [true, false].into_iter().collect(),
            strings: ["n1".into(), "n2".into(), "solo".into(), "ln".into()].into_iter().collect(),
            ..Default::default()
        };
        let mut pending = PendingSequenceData::default();
        let mut named: Vec<(String, String, u32)> = Vec::new();
        {
            let mut reg = |a: &str, b: &str, v: u32| named.push((a.into(), b.into(), v));
            load_sequence_controller(&mut stream, &mut pending, &mut reg);
        }
        assert_eq!(named, vec![("n2".into(), "n1".into(), 100)]);
        assert_eq!(pending.names, vec!["solo".to_string()]);
        assert_eq!(pending.link_names, vec!["ln".to_string()]);
    }
}
