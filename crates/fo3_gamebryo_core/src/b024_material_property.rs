//! # マテリアルプロパティ
//!
//! 材質プロパティ（環境色・拡散色・光沢・透明度・発光倍率）の
//! 読み込み・保存・等値比較・複製と、既定オブジェクトの生成、
//! ビューア文字列生成を実装する。基底処理は名前つきシームで明示する。

/// RGB 色（3 成分）。
pub type Color3 = [f32; 3];

/// マテリアルプロパティ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialProperty {
    /// 環境色。
    pub ambient: Color3,
    /// 拡散色。
    pub diffuse: Color3,
    /// 整数フィールド（オフセット 0x34）。
    pub field_34: i32,
    /// 光沢。
    pub shine: f32,
    /// 透明度。
    pub alpha: f32,
    /// 発光倍率。
    pub emit_mult: f32,
    /// 配列長（複製の分岐に使う）。
    pub array_length: i32,
    /// 外部発光色（ある場合のみビューア表示に使う）。
    pub external_emit: Option<Color3>,
    /// 自身の発光色。
    pub emit: Color3,
}

/// 読み込みストリームのシーム。
pub trait MaterialReadStream {
    /// 基底プロパティの読み込み。
    fn base_load(&mut self);
    /// 色を 1 件読む。
    fn read_color(&mut self) -> Color3;
    /// 浮動小数を 1 件読む。
    fn read_f32(&mut self) -> f32;
    /// バージョン値。
    fn bs_version(&self) -> u32;
}

/// 保存ストリームのシーム。
pub trait MaterialSaveStream {
    /// 基底プロパティの保存。
    fn base_save(&mut self);
    /// 色を 1 件保存する。
    fn save_color(&mut self, color: Color3);
    /// 浮動小数を 1 件保存する。
    fn save_f32(&mut self, value: f32);
}

impl MaterialProperty {
    /// バイナリ読み込み。
    ///
    /// 順序: 基底読み込み → バージョン 26 未満なら色を 2 件読み捨ててから
    /// 環境色・拡散色・光沢・透明度、26 以上なら環境色・拡散色・光沢・
    /// 透明度・発光倍率の順に読む。
    pub fn load_binary(&mut self, stream: &mut dyn MaterialReadStream) {
        stream.base_load();
        if stream.bs_version() < 26 {
            let _dummy = stream.read_color();
            let _dummy2 = stream.read_color();
            self.ambient = stream.read_color();
            self.diffuse = stream.read_color();
            self.shine = stream.read_f32();
            self.alpha = stream.read_f32();
        } else {
            self.ambient = stream.read_color();
            self.diffuse = stream.read_color();
            self.shine = stream.read_f32();
            self.alpha = stream.read_f32();
            self.emit_mult = stream.read_f32();
        }
    }

    /// バイナリ保存。
    ///
    /// 順序: 基底保存 → 環境色 → 拡散色 → 光沢 → 透明度 → 発光倍率。
    pub fn save_binary(&self, stream: &mut dyn MaterialSaveStream) {
        stream.base_save();
        stream.save_color(self.ambient);
        stream.save_color(self.diffuse);
        stream.save_f32(self.shine);
        stream.save_f32(self.alpha);
        stream.save_f32(self.emit_mult);
    }

    /// 等値比較。
    ///
    /// 基底判定（シーム）が真で、環境色が異なり、拡散色が異なり、
    /// 整数フィールド・光沢・透明度・発光倍率がすべて等しい場合に真。
    /// （色の二重否定は原典の入れ子構造そのまま。）
    pub fn is_equal_to(&self, other: &MaterialProperty, base_equal: bool) -> bool {
        if base_equal {
            if self.ambient != other.ambient {
                if self.diffuse != other.diffuse {
                    if self.field_34 == other.field_34
                        && self.shine == other.shine
                        && self.alpha == other.alpha
                        && self.emit_mult == other.emit_mult
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 複製。
    ///
    /// 配列長が 0 でなければ新規生成してメンバ複製（シーム）したものを返し、
    /// 0 ならストリーム経由のメンバ複製（シーム）を自身へ適用して自身の複製を返す。
    pub fn clone_material(
        &self,
        copy_member_data: &dyn Fn(&mut MaterialProperty, &MaterialProperty),
        copy_members_stream: &dyn Fn(&MaterialProperty),
    ) -> MaterialProperty {
        if self.array_length != 0 {
            let mut clone = MaterialProperty::default();
            copy_member_data(&mut clone, self);
            return clone;
        }
        copy_members_stream(self);
        self.clone()
    }

    /// ビューア文字列を生成する。
    ///
    /// 順序: 基底（シーム）→ クラス名（シーム引数）→ 仕様の整形 →
    /// 外部発光色があればその整形、なければ自身の発光色の整形 →
    /// 光沢・透明度・発光倍率の整形。整形はシームへ委ねる。
    pub fn get_viewer_strings(
        &self,
        sink: &mut dyn MaterialStringSink,
        base_strings: &dyn Fn(&mut dyn MaterialStringSink),
        class_name: &str,
        format_color: &dyn Fn(&str, Color3) -> String,
        format_float: &dyn Fn(&str, f32) -> String,
    ) {
        base_strings(sink);
        sink.add(class_name.to_string());
        sink.add(format_color("m_spec", self.ambient));
        match self.external_emit {
            Some(color) => sink.add(format_color("m_external_emit", color)),
            None => sink.add(format_color("m_emit", self.emit)),
        }
        sink.add(format_float("m_fShine", self.shine));
        sink.add(format_float("m_fAlpha", self.alpha));
        sink.add(format_float("m_fEmitMult", self.emit_mult));
    }
}

/// ビューア文字列の受け口シーム。
pub trait MaterialStringSink {
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: String);
}

/// 参照カウントつき大域スロット（既定オブジェクト保持用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefSlot {
    /// 現在のハンドル。無ければ `None`。
    pub current: Option<u32>,
}

impl RefSlot {
    /// 既定オブジェクトを差し替える。
    ///
    /// 新しいハンドルが現在のものと異なる場合だけ、旧ハンドルの
    /// 参照を減らし（シーム）、差し替えて、新ハンドルの参照を増やす（シーム）。
    pub fn replace(
        &mut self,
        new_handle: u32,
        dec_ref: &mut dyn FnMut(u32),
        inc_ref: &mut dyn FnMut(u32),
    ) {
        if self.current != Some(new_handle) {
            if let Some(old) = self.current {
                dec_ref(old);
            }
            self.current = Some(new_handle);
            inc_ref(new_handle);
        }
    }
}

/// 既定マテリアルを生成して大域スロットへ設定する。
///
/// 生成（シーム引数のハンドル採番を伴う構築は呼び出し側）後に
/// スロット差し替え手順を適用する。
pub fn install_default_material(
    slot: &mut RefSlot,
    new_handle: u32,
    dec_ref: &mut dyn FnMut(u32),
    inc_ref: &mut dyn FnMut(u32),
) {
    slot.replace(new_handle, dec_ref, inc_ref);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeRead {
        version: u32,
        colors: Vec<Color3>,
        floats: Vec<f32>,
    }

    impl MaterialReadStream for FakeRead {
        fn base_load(&mut self) {}
        fn read_color(&mut self) -> Color3 {
            self.colors.remove(0)
        }
        fn read_f32(&mut self) -> f32 {
            self.floats.remove(0)
        }
        fn bs_version(&self) -> u32 {
            self.version
        }
    }

    #[test]
    fn load_legacy_skips_two_dummy_colors() {
        let mut prop = MaterialProperty::default();
        let mut stream = FakeRead {
            version: 25,
            colors: vec![
                [9.0, 9.0, 9.0],
                [8.0, 8.0, 8.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            floats: vec![0.5, 0.25],
        };
        prop.load_binary(&mut stream);
        assert_eq!(prop.ambient, [1.0, 0.0, 0.0]);
        assert_eq!(prop.diffuse, [0.0, 1.0, 0.0]);
        assert_eq!(prop.shine, 0.5);
        assert_eq!(prop.alpha, 0.25);
        assert_eq!(prop.emit_mult, 0.0);
    }

    #[test]
    fn load_current_reads_emit_mult() {
        let mut prop = MaterialProperty::default();
        let mut stream = FakeRead {
            version: 26,
            colors: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            floats: vec![0.5, 0.25, 3.0],
        };
        prop.load_binary(&mut stream);
        assert_eq!(prop.emit_mult, 3.0);
    }

    #[test]
    fn equality_follows_nested_structure() {
        let base = MaterialProperty {
            ambient: [1.0, 0.0, 0.0],
            diffuse: [0.0, 1.0, 0.0],
            field_34: 7,
            shine: 1.0,
            alpha: 1.0,
            emit_mult: 2.0,
            ..Default::default()
        };
        // 環境色も拡散色も異なり、残りが等しい場合のみ真
        let mut other = base.clone();
        other.ambient = [0.0, 0.0, 1.0];
        other.diffuse = [1.0, 1.0, 0.0];
        assert!(base.is_equal_to(&other, true));
        // 環境色が等しいと偽
        let mut same_ambient = other.clone();
        same_ambient.ambient = base.ambient;
        assert!(!base.is_equal_to(&same_ambient, true));
        // 基底判定が偽なら偽
        assert!(!base.is_equal_to(&other, false));
    }

    #[test]
    fn ref_slot_replace_refcounts() {
        let mut slot = RefSlot { current: Some(1) };
        let mut decs = Vec::new();
        let mut incs = Vec::new();
        slot.replace(2, &mut |h| decs.push(h), &mut |h| incs.push(h));
        assert_eq!(decs, [1]);
        assert_eq!(incs, [2]);
        let mut decs2 = Vec::new();
        let mut incs2 = Vec::new();
        slot.replace(2, &mut |h| decs2.push(h), &mut |h| incs2.push(h));
        assert!(decs2.is_empty());
        assert!(incs2.is_empty());
    }
}
