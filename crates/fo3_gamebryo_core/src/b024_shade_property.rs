//! # シェードプロパティ
//!
//! 陰影プロパティの読み込み・保存・複製と、既定オブジェクトの
//! 生成・解放、ビューア文字列生成を実装する。

/// シェードプロパティ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShadeProperty {
    /// オブジェクトフラグ。
    pub object_flags: u32,
    /// 保存対象の 16 ビット値。
    pub saved_u16: u16,
    /// シェーダ種別（既定は -1）。
    pub shader_type: i32,
    /// モード（既定オブジェクトでは 1）。
    pub mode: u32,
    /// フラグバイト（第 0 ビットが滑らかさ）。
    pub flag_byte: u8,
}

/// 読み込みストリームのシーム。
pub trait ShadeReadStream {
    /// 基底プロパティの読み込み。
    fn base_load(&mut self);
    /// ファイルバージョン。
    fn nif_version(&self) -> u32;
    /// ストリーム側のプロパティフラグ。
    fn property_flags(&self) -> u16;
    /// 16 ビット値を 1 件読む。
    fn read_u16(&mut self) -> u16;
}

/// 保存ストリームのシーム。
pub trait ShadeSaveStream {
    /// 基底プロパティの保存。
    fn base_save(&mut self);
    /// 16 ビット値を 1 件書き、書き込み量を返す。
    fn write_u16(&mut self, value: u16) -> u32;
    /// ストリーム位置へ加算する。
    fn add_position(&mut self, amount: u32);
}

impl ShadeProperty {
    /// バイナリ読み込み。
    ///
    /// 順序: 基底読み込み → バージョンが 0x0A000102 未満なら
    /// ストリームのプロパティフラグの第 0 ビットをフラグとし、
    /// そうでなければ 16 ビット値を読んでフラグとする。
    pub fn load_binary(&mut self, stream: &mut dyn ShadeReadStream) {
        stream.base_load();
        if stream.nif_version() < 0x0A00_0102 {
            self.object_flags = (stream.property_flags() & 1) as u32;
        } else {
            self.object_flags = stream.read_u16() as u32;
        }
    }

    /// バイナリ保存。
    ///
    /// 順序: 基底保存 → 16 ビット値を書き、書き込み量を位置へ加算する。
    pub fn save_binary(&self, stream: &mut dyn ShadeSaveStream) {
        stream.base_save();
        let written = stream.write_u16(self.saved_u16);
        stream.add_position(written);
    }

    /// 複製。
    ///
    /// 順序: 確保して基底構築（シェーダ種別 -1、フラグ 1 が初期値）→
    /// メンバ複製（シーム）→ フラグを自身の値で上書き。
    pub fn clone_shade_property(
        &self,
        copy_members: &dyn Fn(&mut ShadeProperty, &ShadeProperty),
    ) -> ShadeProperty {
        let mut clone = ShadeProperty {
            object_flags: 1,
            shader_type: -1,
            ..Default::default()
        };
        copy_members(&mut clone, self);
        clone.object_flags = self.object_flags;
        clone
    }

    /// 滑らかさフラグ（フラグバイト第 0 ビット）。
    pub fn is_smooth(&self) -> bool {
        (self.flag_byte & 1) != 0
    }

    /// ビューア文字列を生成する。
    ///
    /// 順序: 基底（シーム）→ クラス名（シーム引数）→ 滑らかさの整形文字列。
    pub fn get_viewer_strings(
        &self,
        sink: &mut dyn ShadeStringSink,
        base_strings: &dyn Fn(&mut dyn ShadeStringSink),
        class_name: &str,
        format_bool: &dyn Fn(&str, bool) -> String,
    ) {
        base_strings(sink);
        sink.add(class_name.to_string());
        sink.add(format_bool("m_bSmooth", self.is_smooth()));
    }
}

/// ビューア文字列の受け口シーム。
pub trait ShadeStringSink {
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: String);
}

/// 参照カウントつき大域スロット（既定オブジェクト保持用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShadeRefSlot {
    /// 現在のハンドルと参照数。無ければ `None`。
    pub current: Option<(u32, i32)>,
}

impl ShadeRefSlot {
    /// 既定オブジェクトを設定する（参照カウントは保持側で管理する）。
    pub fn set(&mut self, handle: Option<u32>) {
        self.current = handle.map(|h| (h, 1));
    }

    /// 既定オブジェクトを解放する。
    ///
    /// ハンドルがあれば参照を減らし（シーム）、スロットを空にする。
    pub fn release(&mut self, dec_ref: &mut dyn FnMut(u32)) {
        if let Some((handle, _)) = self.current.take() {
            dec_ref(handle);
        }
    }
}

/// 既定シェードプロパティを生成してスロットへ設定する。
///
/// 構築時の初期値はシェーダ種別 -1、モード 1。
pub fn create_default_shade_property(slot: &mut ShadeRefSlot, handle: u32) -> ShadeProperty {
    let property = ShadeProperty {
        object_flags: 0,
        saved_u16: 0,
        shader_type: -1,
        mode: 1,
        flag_byte: 0,
    };
    slot.set(Some(handle));
    property
}

/// 既定シェードプロパティを解放する。
pub fn release_default_shade_property(
    slot: &mut ShadeRefSlot,
    dec_ref: &mut dyn FnMut(u32),
) {
    slot.release(dec_ref);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeRead {
        version: u32,
        flags: u16,
        value: u16,
    }

    impl ShadeReadStream for FakeRead {
        fn base_load(&mut self) {}
        fn nif_version(&self) -> u32 {
            self.version
        }
        fn property_flags(&self) -> u16 {
            self.flags
        }
        fn read_u16(&mut self) -> u16 {
            self.value
        }
    }

    #[test]
    fn load_branches_on_version() {
        let mut prop = ShadeProperty::default();
        prop.load_binary(&mut FakeRead {
            version: 0x0A00_0101,
            flags: 0b101,
            value: 77,
        });
        assert_eq!(prop.object_flags, 1);
        prop.load_binary(&mut FakeRead {
            version: 0x0A00_0102,
            flags: 0,
            value: 77,
        });
        assert_eq!(prop.object_flags, 77);
    }

    struct FakeSave {
        position: u32,
        values: Vec<u16>,
    }

    impl ShadeSaveStream for FakeSave {
        fn base_save(&mut self) {}
        fn write_u16(&mut self, value: u16) -> u32 {
            self.values.push(value);
            2
        }
        fn add_position(&mut self, amount: u32) {
            self.position += amount;
        }
    }

    #[test]
    fn save_writes_u16_and_advances() {
        let prop = ShadeProperty {
            saved_u16: 0x1234,
            ..Default::default()
        };
        let mut stream = FakeSave {
            position: 0,
            values: Vec::new(),
        };
        prop.save_binary(&mut stream);
        assert_eq!(stream.values, [0x1234]);
        assert_eq!(stream.position, 2);
    }

    #[test]
    fn clone_initializes_then_overwrites_flags() {
        let source = ShadeProperty {
            object_flags: 0x55,
            shader_type: 4,
            ..Default::default()
        };
        let clone = source.clone_shade_property(&|_, _| {});
        assert_eq!(clone.object_flags, 0x55);
        assert_eq!(clone.shader_type, -1);
    }

    #[test]
    fn default_create_and_release() {
        let mut slot = ShadeRefSlot::default();
        let prop = create_default_shade_property(&mut slot, 42);
        assert_eq!(prop.shader_type, -1);
        assert_eq!(prop.mode, 1);
        assert_eq!(slot.current, Some((42, 1)));
        let mut decs = Vec::new();
        release_default_shade_property(&mut slot, &mut |h| decs.push(h));
        assert_eq!(decs, [42]);
        assert_eq!(slot.current, None);
        // 空なら何もしない
        let mut decs2 = Vec::new();
        release_default_shade_property(&mut slot, &mut |h| decs2.push(h));
        assert!(decs2.is_empty());
    }

    #[test]
    fn smooth_flag_from_bit0() {
        assert!(ShadeProperty {
            flag_byte: 1,
            ..Default::default()
        }
        .is_smooth());
        assert!(!ShadeProperty {
            flag_byte: 2,
            ..Default::default()
        }
        .is_smooth());
    }
}
