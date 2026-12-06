//! ストリーム書き出し系の小物: 整数列の書き出し、構造体の直列化、
//! 2 値保存の連続呼び出し、コントローラの保存、カリングデータの
//! 複写、ファイル文字列の収集のモデル。
//!
//! 書き出しはすべて名前付きシーム (トレイト) 経由で行い、
//! 呼び出し順序と引数が原典の計算トレースそのものである。
//!
//! 整数列: 最初に (件数 - 1) を書き、続いて添字 1 から末尾まで
//! 各要素の指す先の整数を書く。
//!
//! 構造体直列化 (008479c0 の行): フィールドを
//! i4, c1, iC, i10, c0, i8 の順に書き、その後 4 エントリについて
//! a, b, c, d の順に書く (d は一旦ローカルへ写してから書く)。
//!
//! 2 値保存 (0083d1f0 の行): 6 つの整数と 1 つのフラグを順に
//! 保存シームへ渡す。
//!
//! コントローラ保存: 基底保存シームを呼んだ後、
//! 「対象が両方とも空か」の真偽、名前リンク、
//! use_first に応じて第 1 / 第 2 対象のリンク ID、
//! 3 つのワード、3 つの真偽 (unk40, unk41, use_first) を書く。
//!
//! カリングデータ複写: 基底複写シームの後、+0x1c から +0x34 の
//! 7 ワードと +0x38 から +0x40 の 3 浮動小数をバイトオフセット
//! そのままに複写する (モデルではワード列の添字 7..=16)。
//!
//! ファイル文字列収集: 基底収集シームの後、全域ファイル名から
//! 作った文字列と、"File:" 接頭辞 + 自分のファイル名から作った
//! 文字列を順に追加する。文字列生成はシーム。

/// 整数書き出しシーム。
pub trait IntWriter {
    /// 整数を 1 つ書く。
    fn write_int(&mut self, value: i32);
}

/// 件数 - 1 を書き、添字 1 以降の要素の指す先を書く。
pub fn write_data(writer: &mut dyn IntWriter, data: &[i32]) {
    writer.write_int(data.len() as i32 - 1);
    for i in 1..data.len() {
        writer.write_int(data[i]);
    }
}

/// 値の直列化シーム。
pub trait ValueSerializer {
    /// 値を 1 つ直列化する。
    fn serialize(&mut self, value: i64);
}

/// 直列化対象のエントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SerializeEntry {
    /// a。
    pub a: i64,
    /// b。
    pub b: i64,
    /// c。
    pub c: i64,
    /// d。
    pub d: i64,
}

/// 直列化対象の構造体。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SerializeStruct {
    /// +0x04 の値。
    pub i4: i64,
    /// +0x01 の値。
    pub c1: i64,
    /// +0x0c の値。
    pub ic: i64,
    /// +0x10 の値。
    pub i10: i64,
    /// +0x00 の値。
    pub c0: i64,
    /// +0x08 の値。
    pub i8: i64,
    /// エントリ 4 個。
    pub entries: [SerializeEntry; 4],
}

impl SerializeStruct {
    /// 原典順に直列化する。
    pub fn serialize_to(&self, serializer: &mut dyn ValueSerializer) {
        serializer.serialize(self.i4);
        serializer.serialize(self.c1);
        serializer.serialize(self.ic);
        serializer.serialize(self.i10);
        serializer.serialize(self.c0);
        serializer.serialize(self.i8);
        for entry in &self.entries {
            serializer.serialize(entry.a);
            serializer.serialize(entry.b);
            serializer.serialize(entry.c);
            let d = entry.d;
            serializer.serialize(d);
        }
    }
}

/// 2 値保存対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BinarySaveData {
    /// 値 0..5。
    pub values: [i32; 6],
    /// フラグ。
    pub flag: bool,
}

impl BinarySaveData {
    /// 6 値 + フラグを順に保存シームへ渡す。
    pub fn save_to(&self, save: &mut dyn FnMut(i64)) {
        for value in self.values {
            save(value as i64);
        }
        save(self.flag as i64);
    }
}

/// コントローラ保存のシーム一式。
pub trait ControllerSaver {
    /// 基底保存。
    fn save_base(&mut self);
    /// 真偽値を書く。
    fn write_bool(&mut self, value: bool);
    /// ワードを書く。
    fn write_word(&mut self, value: u32);
    /// 名前リンクを書く。
    fn write_name_link(&mut self, name: u32);
    /// 対象のリンク ID を書く。
    fn save_link_id(&mut self, target: Option<u32>);
}

/// 保存されるコントローラ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ControllerSave {
    /// 名前ハンドル。
    pub name: u32,
    /// 第 1 対象。
    pub target1: Option<u32>,
    /// 第 2 対象。
    pub target2: Option<u32>,
    /// 第 1 対象を使うか。
    pub use_first: bool,
    /// ワード 0x18。
    pub unk18: u32,
    /// ワード 0x20。
    pub unk20: u32,
    /// ワード 0x1c。
    pub unk1c: u32,
    /// フラグ 0x40。
    pub unk40: bool,
    /// フラグ 0x41。
    pub unk41: bool,
}

impl ControllerSave {
    /// 原典順に保存する。
    pub fn save_to(&self, saver: &mut dyn ControllerSaver) {
        saver.save_base();
        let no_targets = self.target1.is_none() && self.target2.is_none();
        saver.write_bool(no_targets);
        saver.write_name_link(self.name);
        if self.use_first {
            saver.save_link_id(self.target1);
        } else {
            saver.save_link_id(self.target2);
        }
        saver.write_word(self.unk18);
        saver.write_word(self.unk20);
        saver.write_word(self.unk1c);
        saver.write_bool(self.unk40);
        saver.write_bool(self.unk41);
        saver.write_bool(self.use_first);
    }
}

/// カリングデータの複写: 基底複写の後、ワード 7..=13 と
/// 浮動小数 14..=16 (バイト +0x38..+0x40) を複写する。
pub fn copy_culling_data(
    src: &[u32; 17],
    dst: &mut [u32; 17],
    base_copy: &mut dyn FnMut(&[u32; 17], &mut [u32; 17]),
) {
    base_copy(src, dst);
    for i in 7..=16 {
        dst[i] = src[i];
    }
}

/// ファイル文字列の収集。
pub fn get_file_strings(
    strings: &mut Vec<String>,
    base_collect: &mut dyn FnMut(&mut Vec<String>),
    global_file_name: &str,
    own_file_name: &str,
    plain_string: &dyn Fn(&str) -> String,
    prefixed_string: &dyn Fn(&str, &str) -> String,
) {
    base_collect(strings);
    let pc_string = plain_string(global_file_name);
    strings.push(pc_string);
    let pc_string = prefixed_string("File:", own_file_name);
    strings.push(pc_string);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder {
        values: Vec<i64>,
    }
    impl IntWriter for Recorder {
        fn write_int(&mut self, value: i32) {
            self.values.push(value as i64);
        }
    }
    impl ValueSerializer for Recorder {
        fn serialize(&mut self, value: i64) {
            self.values.push(value);
        }
    }

    #[test]
    fn write_data_writes_count_minus_one_then_items() {
        let mut rec = Recorder::default();
        write_data(&mut rec, &[100, 2, 3, 4]);
        assert_eq!(rec.values, vec![3, 2, 3, 4]);
    }

    #[test]
    fn serialize_struct_order() {
        let mut s = SerializeStruct {
            i4: 4,
            c1: 1,
            ic: 12,
            i10: 16,
            c0: 0,
            i8: 8,
            entries: [SerializeEntry { a: 1, b: 2, c: 3, d: 4 }; 4],
        };
        s.entries[1].a = 99;
        let mut rec = Recorder::default();
        s.serialize_to(&mut rec);
        assert_eq!(&rec.values[0..6], &[4, 1, 12, 16, 0, 8]);
        assert_eq!(rec.values.len(), 6 + 16);
        assert_eq!(rec.values[6 + 4], 99);
    }

    #[test]
    fn binary_save_order() {
        let data = BinarySaveData { values: [1, 2, 3, 4, 5, 6], flag: true };
        let mut seen = Vec::new();
        data.save_to(&mut |v| seen.push(v));
        assert_eq!(seen, vec![1, 2, 3, 4, 5, 6, 1]);
    }

    struct Saver {
        log: Vec<String>,
    }
    impl ControllerSaver for Saver {
        fn save_base(&mut self) {
            self.log.push("base".into());
        }
        fn write_bool(&mut self, value: bool) {
            self.log.push(format!("bool:{value}"));
        }
        fn write_word(&mut self, value: u32) {
            self.log.push(format!("word:{value}"));
        }
        fn write_name_link(&mut self, name: u32) {
            self.log.push(format!("name:{name}"));
        }
        fn save_link_id(&mut self, target: Option<u32>) {
            self.log.push(format!("link:{target:?}"));
        }
    }

    #[test]
    fn controller_save_order() {
        let controller = ControllerSave {
            name: 7,
            target1: Some(11),
            target2: None,
            use_first: true,
            unk18: 18,
            unk20: 20,
            unk1c: 28,
            unk40: true,
            unk41: false,
        };
        let mut saver = Saver { log: Vec::new() };
        controller.save_to(&mut saver);
        assert_eq!(
            saver.log,
            vec![
                "base",
                "bool:false",
                "name:7",
                "link:Some(11)",
                "word:18",
                "word:20",
                "word:28",
                "bool:true",
                "bool:false",
                "bool:true",
            ]
        );
    }

    #[test]
    fn culling_copy() {
        let src: [u32; 17] = std::array::from_fn(|i| i as u32 * 10);
        let mut dst = [0u32; 17];
        copy_culling_data(&src, &mut dst, &mut |_, _| {});
        assert_eq!(dst[6], 0);
        assert_eq!(dst[7], 70);
        assert_eq!(dst[16], 160);
    }

    #[test]
    fn file_strings_collect() {
        let mut strings = Vec::new();
        get_file_strings(
            &mut strings,
            &mut |v| v.push("base".into()),
            "global.dds",
            "own.dds",
            &|s| s.to_string(),
            &|prefix, file| format!("{prefix}{file}"),
        );
        assert_eq!(strings, vec!["base", "global.dds", "File:own.dds"]);
    }
}
