//! # 浮動小数配列追加データ
//!
//! 浮動小数配列を保持する追加データの値設定・取得・複製・等値比較と、
//! 整数配列版の保存、ビューア文字列の生成を実装する。
//! 配列の有無はポインタの有無に対応させて `Option` で表す。

/// 浮動小数配列追加データ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatsExtraData {
    /// 値配列。無い場合は `None`（要素数 0 とは区別される）。
    pub values: Option<Vec<f32>>,
}

impl FloatsExtraData {
    /// 要素数。
    pub fn size(&self) -> usize {
        self.values.as_ref().map_or(0, |v| v.len())
    }

    /// インデックス範囲内なら値を設定して true、範囲外なら false。
    pub fn set_value(&mut self, index: usize, value: f32) -> bool {
        if index < self.size() {
            if let Some(values) = &mut self.values {
                values[index] = value;
            }
            return true;
        }
        false
    }

    /// インデックス範囲内なら値、範囲外なら 0.0 を返す。
    pub fn get_value_at(&self, index: usize) -> f32 {
        if index < self.size() {
            return self.values.as_ref().map_or(0.0, |v| v[index]);
        }
        0.0
    }

    /// 内容を他へ複製する。
    ///
    /// 順序: 基底部分の複製（シーム）→ 自身の配列が無いか要素数 0 以下なら
    /// 相手は「配列なし・要素数 0」、そうでなければ要素をすべて複写する。
    pub fn copy_to(
        &self,
        dest: &mut FloatsExtraData,
        copy_base: &dyn Fn(&mut FloatsExtraData, &FloatsExtraData),
    ) {
        copy_base(dest, self);
        match &self.values {
            None => {
                dest.values = None;
            }
            Some(values) if values.is_empty() => {
                dest.values = None;
            }
            Some(values) => {
                dest.values = Some(values.clone());
            }
        }
    }

    /// 等値比較。
    ///
    /// 相手が無い・要素数が違う・配列の有無が食い違う場合は false。
    /// 配列がある場合は全要素が一致すれば true。
    pub fn is_equal_to(&self, other: Option<&FloatsExtraData>) -> bool {
        let other = match other {
            None => return false,
            Some(other) => other,
        };
        if self.size() != other.size() {
            return false;
        }
        if self.values.is_none() != other.values.is_none() {
            return false;
        }
        if let (Some(mine), Some(theirs)) = (&self.values, &other.values) {
            for i in 0..mine.len() {
                if mine[i] != theirs[i] {
                    return false;
                }
            }
        }
        true
    }

    /// ビューア文字列を追加する。
    ///
    /// 順序: 基底の文字列（シーム）→ クラス名（シーム）→ 要素数の整形文字列
    /// → 要素ごとの整形文字列。整形は整形シームへ委ねる。
    pub fn get_viewer_strings(
        &self,
        sink: &mut dyn ViewerStringSink,
        base_strings: &dyn Fn(&mut dyn ViewerStringSink),
        class_name: &str,
        format_count: &dyn Fn(&str, usize) -> String,
        format_value: &dyn Fn(&str, f32) -> String,
    ) {
        base_strings(sink);
        sink.add(class_name.to_string());
        sink.add(format_count("m_uiSize", self.size()));
        if let Some(values) = &self.values {
            for value in values {
                sink.add(format_value("m_pfValue[i]", *value));
            }
        }
    }
}

/// ビューア文字列の受け口シーム。
pub trait ViewerStringSink {
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: String);
}

/// 整数配列追加データ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntsExtraData {
    /// 値配列。
    pub values: Vec<i32>,
}

/// バイナリ保存のシーム。
pub trait BinarySaveStream {
    /// 基底部分の保存。
    fn save_base(&mut self);
    /// 符号なし 32 ビット値の保存。
    fn save_u32(&mut self, value: u32);
    /// 整数配列の保存。
    fn save_i32_slice(&mut self, values: &[i32]);
}

impl IntsExtraData {
    /// バイナリ保存する。
    ///
    /// 順序: 基底保存 → 要素数の保存 → 配列本体の保存。
    pub fn save_binary(&self, stream: &mut dyn BinarySaveStream) {
        stream.save_base();
        stream.save_u32(self.values.len() as u32);
        stream.save_i32_slice(&self.values);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(values: Option<Vec<f32>>) -> FloatsExtraData {
        FloatsExtraData { values }
    }

    #[test]
    fn set_and_get_with_bounds() {
        let mut d = data(Some(vec![1.0, 2.0]));
        assert!(d.set_value(1, 9.0));
        assert!(!d.set_value(2, 9.0));
        assert_eq!(d.get_value_at(1), 9.0);
        assert_eq!(d.get_value_at(5), 0.0);
    }

    #[test]
    fn copy_deep_copies_or_clears() {
        let src = data(Some(vec![3.0, 4.0]));
        let mut dest = data(None);
        src.copy_to(&mut dest, &|_, _| {});
        assert_eq!(dest.values, Some(vec![3.0, 4.0]));
        let empty = data(None);
        let mut dest2 = data(Some(vec![1.0]));
        empty.copy_to(&mut dest2, &|_, _| {});
        assert_eq!(dest2.values, None);
    }

    #[test]
    fn equality_cases() {
        let a = data(Some(vec![1.0, 2.0]));
        assert!(!a.is_equal_to(None));
        assert!(a.is_equal_to(Some(&data(Some(vec![1.0, 2.0])))));
        assert!(!a.is_equal_to(Some(&data(Some(vec![1.0])))));
        assert!(!a.is_equal_to(Some(&data(Some(vec![1.0, 3.0])))));
        assert!(!a.is_equal_to(Some(&data(None))));
        assert!(data(None).is_equal_to(Some(&data(None))));
    }

    struct VecSink(Vec<String>);

    impl ViewerStringSink for VecSink {
        fn add(&mut self, text: String) {
            self.0.push(text);
        }
    }

    #[test]
    fn viewer_strings_order() {
        let d = data(Some(vec![0.5]));
        let mut sink = VecSink(Vec::new());
        d.get_viewer_strings(
            &mut sink,
            &|_| {},
            "NiFloatsExtraData",
            &|name, n| format!("{name}={n}"),
            &|name, v| format!("{name}={v}"),
        );
        assert_eq!(
            sink.0,
            ["NiFloatsExtraData", "m_uiSize=1", "m_pfValue[i]=0.5"]
        );
    }

    struct SaveRecorder {
        events: Vec<String>,
    }

    impl BinarySaveStream for SaveRecorder {
        fn save_base(&mut self) {
            self.events.push("base".into());
        }
        fn save_u32(&mut self, value: u32) {
            self.events.push(format!("u32:{value}"));
        }
        fn save_i32_slice(&mut self, values: &[i32]) {
            self.events.push(format!("slice:{values:?}"));
        }
    }

    #[test]
    fn ints_save_order() {
        let d = IntsExtraData {
            values: vec![7, -8],
        };
        let mut recorder = SaveRecorder { events: Vec::new() };
        d.save_binary(&mut recorder);
        assert_eq!(recorder.events, ["base", "u32:2", "slice:[7, -8]"]);
    }
}
