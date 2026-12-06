//! # スキンインスタンス
//!
//! スキンインスタンスのリンク・保存・リンク訪問・複製と、
//! 旧形式向けのリンク付け替え、ビューア文字列生成を実装する。
//! ストリームや複製マップは名前つきシームとして明示する。

/// リンク境界バージョン（この値以上でパーティションが別途リンクされる）。
const PARTITION_LINK_VERSION: u32 = 0x0A01_0065;

/// スキンインスタンス。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinInstance {
    /// スキンデータへのハンドル（0 は無し）。
    pub skin_data: usize,
    /// スキンパーティションへのハンドル（0 は無し）。
    pub skin_partition: usize,
    /// ルート親へのハンドル（0 は無し）。
    pub root_parent: usize,
    /// ボーン列へのハンドル列。
    pub bones: Vec<usize>,
    /// スキンデータ側のボーン数（データ側フィールドの写し）。
    pub skin_data_bone_count: u32,
    /// スキンデータが持つパーティションリンク（付け替え用）。
    pub skin_data_link: usize,
    /// ルート親の名前（ビューア表示用、無い場合もある）。
    pub root_parent_name: Option<String>,
    /// 自身の名前（ビューア表示用）。
    pub name: String,
}

/// リンク用ストリームのシーム。
pub trait SkinLinkStream {
    /// 基底のリンク処理。
    fn base_link_object(&mut self);
    /// ファイルバージョン。
    fn nif_version(&self) -> u32;
    /// 読み込み済みオブジェクトのハンドル取得。
    fn get_loaded_object(&mut self) -> usize;
    /// リンク ID（個数）の取得。
    fn get_link_id(&mut self) -> u32;
}

/// 保存用ストリームのシーム。
pub trait SkinSaveStream {
    /// 基底の保存。
    fn base_save(&mut self);
    /// リンク ID の保存。
    fn save_link_id(&mut self, id: usize);
    /// 32 ビット値の直列化。
    fn serialize_u32(&mut self, value: u32);
}

impl SkinInstance {
    /// リンク処理。
    ///
    /// 順序: 基底リンク → スキンデータ取得 → バージョンが境界以上なら
    /// パーティション取得 → ルート親取得 → 個数取得 → その個数だけ
    /// ボーンを取得する。
    pub fn link_object(&mut self, stream: &mut dyn SkinLinkStream) {
        stream.base_link_object();
        self.skin_data = stream.get_loaded_object();
        if stream.nif_version() >= PARTITION_LINK_VERSION {
            self.skin_partition = stream.get_loaded_object();
        }
        self.root_parent = stream.get_loaded_object();
        let count = stream.get_link_id();
        self.bones = (0..count).map(|_| stream.get_loaded_object()).collect();
    }

    /// 保存。
    ///
    /// 順序: 基底保存 → スキンデータ、パーティション、ルート親の
    /// リンク ID 保存 → スキンデータのボーン数の直列化 →
    /// その個数だけボーンのリンク ID 保存。
    pub fn save(&self, stream: &mut dyn SkinSaveStream) {
        stream.base_save();
        stream.save_link_id(self.skin_data);
        stream.save_link_id(self.skin_partition);
        stream.save_link_id(self.root_parent);
        stream.serialize_u32(self.skin_data_bone_count);
        for i in 0..self.skin_data_bone_count as usize {
            stream.save_link_id(self.bones[i]);
        }
    }

    /// 旧形式向けのリンク付け替え。
    ///
    /// バージョンが境界以上、またはスキンデータが無ければ何もしない。
    /// そうでなければパーティションへスキンデータ側のリンクを割り当て、
    /// リンクがあればその参照を解放する（シーム）。
    pub fn clear_skin_data_link(&mut self, version: u32, release_link: &mut dyn FnMut(usize)) {
        if version >= PARTITION_LINK_VERSION {
            return;
        }
        if self.skin_data == 0 {
            return;
        }
        let link = self.skin_data_link;
        self.skin_partition = link;
        if link != 0 {
            release_link(link);
        }
    }

    /// 複製。
    ///
    /// 複製可能でなければ自身の複製をそのまま返す。そうでなければ
    /// 新規生成してメンバ複製（シーム）し、ルート親とボーン列を
    /// 複製マップ（シーム）で引き直す（マップに無い場合は元の参照を使う）。
    pub fn clone_skin_instance(
        &self,
        cloneable: bool,
        copy_members: &dyn Fn(&mut SkinInstance, &SkinInstance),
        clone_map: &mut dyn CloneMap,
    ) -> SkinInstance {
        if !cloneable {
            return self.clone();
        }
        let mut clone = SkinInstance::default();
        copy_members(&mut clone, self);
        clone.root_parent = clone_map
            .get_at(self.root_parent)
            .unwrap_or(self.root_parent);
        let bone_count = self.skin_data_bone_count as usize;
        clone.bones = (0..bone_count)
            .map(|i| clone_map.get_at(self.bones[i]).unwrap_or(self.bones[i]))
            .collect();
        clone
    }
}

/// リンク訪問のシーム。
pub trait SkinLinkVisitor {
    /// 基底の訪問（失敗なら false）。
    fn base_visit(&mut self) -> bool;
    /// リンク先を訪問する。
    fn visit_linked(&mut self, id: usize);
}

/// スキングラフのリンクを訪問する。
///
/// 順序: 基底訪問が失敗なら false → スキンデータ → パーティションが
/// あればそれ → ルート親 → スキンデータのボーン数だけボーン列。
/// すべて終えたら true。
pub fn visit_skin_graph_links(instance: &SkinInstance, visitor: &mut dyn SkinLinkVisitor) -> bool {
    if !visitor.base_visit() {
        return false;
    }
    visitor.visit_linked(instance.skin_data);
    if instance.skin_partition != 0 {
        visitor.visit_linked(instance.skin_partition);
    }
    visitor.visit_linked(instance.root_parent);
    for i in 0..instance.skin_data_bone_count as usize {
        visitor.visit_linked(instance.bones[i]);
    }
    true
}

/// 複製マップのシーム。
pub trait CloneMap {
    /// 元ハンドルに対応する複製ハンドルを引く（無ければ `None`）。
    fn get_at(&mut self, id: usize) -> Option<usize>;
}

/// ビューア文字列の受け口シーム。
pub trait SkinStringSink {
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: String);
    /// ラベルつき文字列を 1 件追加する。
    fn add_labeled(&mut self, label: &str, text: String);
}

/// スキンインスタンスのビューア文字列生成（部分着地: 名前取得と
/// パーティション説明はシーム、並び替えと整形はここで実装する）。
///
/// 順序: 既存文字列の消去（シーム）→ 自身の名前 → ルート親があれば
/// 「Root Parent」ラベルつきでその名前 → パーティションがあれば
/// ハードウェアパーティション数とボーン数の整形、ボーン名一覧
/// （「名前 (16 進アドレス)」形式へ整形して並び替え、連番ラベルつきで追加）
/// → パーティションの説明（シーム）。
pub fn get_skin_viewer_strings(
    instance: &SkinInstance,
    sink: &mut dyn SkinStringSink,
    clear_strings: &dyn Fn(),
    partition_count: Option<u32>,
    bone_name: &dyn Fn(usize) -> Option<String>,
    format_count: &dyn Fn(&str, u32) -> String,
    describe_partition: &dyn Fn(&mut dyn SkinStringSink),
) {
    clear_strings();
    sink.add(instance.name.clone());
    if instance.root_parent != 0 {
        if let Some(name) = &instance.root_parent_name {
            sink.add_labeled("Root Parent", name.clone());
        }
    }
    if instance.skin_partition != 0 {
        if let Some(count) = partition_count {
            sink.add(format_count("Hardware partitions", count));
        }
        let bone_count = instance.skin_data_bone_count;
        sink.add(format_count("Bone Count", bone_count));
        let mut names: Vec<String> = (0..bone_count as usize)
            .map(|i| {
                let bone = instance.bones[i];
                let name = bone_name(bone).unwrap_or_default();
                format!("{name} ({bone:08X})")
            })
            .collect();
        names.sort();
        for (index, name) in names.iter().enumerate() {
            let label = format!("  {index:3}");
            sink.add_labeled(&label, name.clone());
        }
        describe_partition(sink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeLink {
        version: u32,
        loaded: Vec<usize>,
        link_id: u32,
    }

    impl SkinLinkStream for FakeLink {
        fn base_link_object(&mut self) {}
        fn nif_version(&self) -> u32 {
            self.version
        }
        fn get_loaded_object(&mut self) -> usize {
            self.loaded.remove(0)
        }
        fn get_link_id(&mut self) -> u32 {
            self.link_id
        }
    }

    #[test]
    fn link_object_reads_in_order() {
        let mut instance = SkinInstance::default();
        let mut stream = FakeLink {
            version: 0x0A01_0065,
            loaded: vec![10, 20, 30, 40, 50],
            link_id: 2,
        };
        instance.link_object(&mut stream);
        assert_eq!(instance.skin_data, 10);
        assert_eq!(instance.skin_partition, 20);
        assert_eq!(instance.root_parent, 30);
        assert_eq!(instance.bones, [40, 50]);
    }

    #[test]
    fn link_object_old_version_skips_partition() {
        let mut instance = SkinInstance::default();
        let mut stream = FakeLink {
            version: 0x0A01_0064,
            loaded: vec![10, 30, 40],
            link_id: 1,
        };
        instance.link_object(&mut stream);
        assert_eq!(instance.skin_partition, 0);
        assert_eq!(instance.root_parent, 30);
        assert_eq!(instance.bones, [40]);
    }

    struct FakeSave {
        events: Vec<String>,
    }

    impl SkinSaveStream for FakeSave {
        fn base_save(&mut self) {
            self.events.push("base".into());
        }
        fn save_link_id(&mut self, id: usize) {
            self.events.push(format!("link:{id}"));
        }
        fn serialize_u32(&mut self, value: u32) {
            self.events.push(format!("u32:{value}"));
        }
    }

    #[test]
    fn save_order() {
        let instance = SkinInstance {
            skin_data: 1,
            skin_partition: 2,
            root_parent: 3,
            bones: vec![7, 8],
            skin_data_bone_count: 2,
            ..Default::default()
        };
        let mut stream = FakeSave { events: Vec::new() };
        instance.save(&mut stream);
        assert_eq!(
            stream.events,
            ["base", "link:1", "link:2", "link:3", "u32:2", "link:7", "link:8"]
        );
    }

    struct FakeVisitor {
        ok: bool,
        visited: Vec<usize>,
    }

    impl SkinLinkVisitor for FakeVisitor {
        fn base_visit(&mut self) -> bool {
            self.ok
        }
        fn visit_linked(&mut self, id: usize) {
            self.visited.push(id);
        }
    }

    #[test]
    fn visit_links_order_and_base_failure() {
        let instance = SkinInstance {
            skin_data: 1,
            skin_partition: 2,
            root_parent: 3,
            bones: vec![7, 8],
            skin_data_bone_count: 2,
            ..Default::default()
        };
        let mut visitor = FakeVisitor {
            ok: true,
            visited: Vec::new(),
        };
        assert!(visit_skin_graph_links(&instance, &mut visitor));
        assert_eq!(visitor.visited, [1, 2, 3, 7, 8]);
        let mut failing = FakeVisitor {
            ok: false,
            visited: Vec::new(),
        };
        assert!(!visit_skin_graph_links(&instance, &mut failing));
        assert!(failing.visited.is_empty());
    }

    #[test]
    fn clear_link_only_for_old_version_with_data() {
        let mut instance = SkinInstance {
            skin_data: 5,
            skin_data_link: 9,
            ..Default::default()
        };
        let mut released = Vec::new();
        instance.clear_skin_data_link(0x0A01_0064, &mut |h| released.push(h));
        assert_eq!(instance.skin_partition, 9);
        assert_eq!(released, [9]);
        let mut instance2 = SkinInstance {
            skin_data: 5,
            skin_data_link: 9,
            ..Default::default()
        };
        let mut released2 = Vec::new();
        instance2.clear_skin_data_link(0x0A01_0065, &mut |h| released2.push(h));
        assert_eq!(instance2.skin_partition, 0);
        assert!(released2.is_empty());
    }
}
