//! ライトと整数配列追加データの下書き：メンバ複写、生成時初期値、保存、
//! 等価判定、ビューア文字列、複製。

/// 3成分の色。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Color3 {
    /// 赤。
    pub r: f32,
    /// 緑。
    pub g: f32,
    /// 青。
    pub b: f32,
}

/// ライトの状態。
#[derive(Debug, Clone, PartialEq)]
pub struct LightState {
    /// 効果プッシュ数。
    pub effect_push_count: u32,
    /// リビジョン ID。
    pub rev_id: u32,
    /// 効果が有効か。
    pub effect_enabled: bool,
    /// 減光係数。
    pub dimmer: f32,
    /// 周囲光色。
    pub ambient: Color3,
    /// 拡散光色。
    pub diffuse: Color3,
    /// 鏡面光色。
    pub specular: Color3,
    /// 基底の等価キー。
    pub base_equal_key: u32,
}

impl LightState {
    /// 生成する。初期化シームの後に、色成分の前半を 0 で埋めてから
    /// 全成分を 1.0 で埋める二段初期化を再現する（結果は全て 1.0、
    /// 末尾の整数フィールドは 0）。
    pub fn new() -> Self {
        let mut colors = [0.0f32; 9];
        // 第1段: 全て 0（トレースの前半の代入列）
        for c in colors.iter_mut() {
            *c = 0.0;
        }
        // 第2段: 全て 1.0 で上書き
        for c in colors.iter_mut() {
            *c = 1.0;
        }
        Self {
            effect_push_count: 0,
            rev_id: 0,
            effect_enabled: false,
            dimmer: 1.0,
            ambient: Color3 {
                r: colors[0],
                g: colors[1],
                b: colors[2],
            },
            diffuse: Color3 {
                r: colors[3],
                g: colors[4],
                b: colors[5],
            },
            specular: Color3 {
                r: colors[6],
                g: colors[7],
                b: colors[8],
            },
            base_equal_key: 0,
        }
    }

    /// メンバ複写。基底複写シームの後に、プッシュ数・リビジョン・有効
    /// フラグの3つをコピーする。
    pub fn copy_member_data(&self, clone: &mut LightState, base_copy: impl FnOnce(&mut LightState)) {
        base_copy(clone);
        clone.effect_push_count = self.effect_push_count;
        clone.rev_id = self.rev_id;
        clone.effect_enabled = self.effect_enabled;
    }

    /// 保存イベント列。基底保存→減光係数の書き込み→周囲・拡散・鏡面の
    /// 順に色保存シーム、の順序を返す。
    pub fn save_events(&self) -> Vec<String> {
        vec![
            "base_save".to_string(),
            format!("write_dimmer:{}", self.dimmer),
            "save_color:ambient".to_string(),
            "save_color:diffuse".to_string(),
            "save_color:specular".to_string(),
        ]
    }

    /// 等価判定。基底判定が真で、減光係数が一致し、3色それぞれの
    /// 「等しくない」判定が全て偽の場合だけ真。
    pub fn is_equal(&self, other: &Self, base_equal: bool) -> bool {
        base_equal
            && self.dimmer == other.dimmer
            && self.ambient == other.ambient
            && self.diffuse == other.diffuse
            && self.specular == other.specular
    }

    /// ビューア文字列。基底の後に見出し、減光係数、3色の書式文字列を
    /// 追加する（追加のたびに容量拡張判定が入るが、結果は順序のみ）。
    pub fn viewer_strings(&self, base: &[String]) -> Vec<String> {
        let mut out = base.to_vec();
        out.push("NiLight".to_string());
        out.push(format!("m_fDimmer: {}", self.dimmer));
        out.push(format!(
            "m_kAmb: ({}, {}, {})",
            self.ambient.r, self.ambient.g, self.ambient.b
        ));
        out.push(format!(
            "m_kDiff: ({}, {}, {})",
            self.diffuse.r, self.diffuse.g, self.diffuse.b
        ));
        out.push(format!(
            "m_kSpec: ({}, {}, {})",
            self.specular.r, self.specular.g, self.specular.b
        ));
        out
    }
}

impl Default for LightState {
    fn default() -> Self {
        Self::new()
    }
}

/// 整数配列の追加データ。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct IntegersExtraData {
    /// 値列（なしは None）。
    pub values: Option<Vec<i32>>,
}

impl IntegersExtraData {
    /// 複写する。基底複写シームの後に、値列があり要素数が正なら要素数と
    /// 全要素をコピーし、そうでなければ空（None・0件）にする。
    pub fn copy_to(&self, dest: &mut IntegersExtraData, base_copy: impl FnOnce(&mut IntegersExtraData)) {
        base_copy(dest);
        match &self.values {
            Some(v) if !v.is_empty() => {
                dest.values = Some(v.clone());
            }
            _ => {
                dest.values = None;
            }
        }
    }

    /// 等価判定。相手がなければ偽。要素数が違えば偽。値列の有無が
    /// 食い違えば偽。双方に値列があれば全要素を順に比較する。
    pub fn is_equal(&self, other: Option<&IntegersExtraData>) -> bool {
        let other = match other {
            Some(o) => o,
            None => return false,
        };
        let my_len = self.values.as_ref().map_or(0, |v| v.len());
        let other_len = other.values.as_ref().map_or(0, |v| v.len());
        if my_len != other_len {
            return false;
        }
        if self.values.is_some() && other.values.is_none() {
            return false;
        }
        if self.values.is_none() && other.values.is_some() {
            return false;
        }
        if let (Some(a), Some(b)) = (&self.values, &other.values) {
            for i in 0..my_len {
                if a[i] != b[i] {
                    return false;
                }
            }
        }
        true
    }

    /// ビューア文字列。基底の後に見出し、要素数、各要素を追加する。
    pub fn viewer_strings(&self, base: &[String]) -> Vec<String> {
        let mut out = base.to_vec();
        out.push("NiIntegersExtraData".to_string());
        let values = self.values.clone().unwrap_or_default();
        out.push(format!("m_uiSize: {}", values.len()));
        for v in &values {
            out.push(format!("m_piValue[i]: {v}"));
        }
        out
    }
}

/// 追加データの生成結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CreatedExtraData {
    /// 確保サイズ（0x14）。
    pub size: usize,
    /// 基底データの第2・第3フィールド（0 初期化）。
    pub zero_fields: [u32; 2],
}

/// 追加データを生成する。確保に成功した場合のみ初期化済みの対象を返す。
pub fn create_integers_extra_data(allocated: bool) -> Option<CreatedExtraData> {
    if allocated {
        Some(CreatedExtraData {
            size: 0x14,
            zero_fields: [0, 0],
        })
    } else {
        None
    }
}

/// 複製シーム。生成→メンバ複写シーム→返却の順序をイベントで表す。
pub fn clone_with_copy(events: &mut Vec<String>) {
    events.push("create".to_string());
    events.push("copy_member_data".to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_init_all_ones() {
        let l = LightState::new();
        assert_eq!(l.dimmer, 1.0);
        assert_eq!(
            l.ambient,
            Color3 {
                r: 1.0,
                g: 1.0,
                b: 1.0
            }
        );
        assert_eq!(l.specular.b, 1.0);
    }

    #[test]
    fn light_save_order() {
        let l = LightState::new();
        let events = l.save_events();
        assert_eq!(events[0], "base_save");
        assert_eq!(events[2], "save_color:ambient");
        assert_eq!(events[4], "save_color:specular");
    }

    #[test]
    fn integers_equal_cases() {
        let a = IntegersExtraData {
            values: Some(vec![1, 2, 3]),
        };
        let b = a.clone();
        assert!(a.is_equal(Some(&b)));
        assert!(!a.is_equal(None));
        let c = IntegersExtraData {
            values: Some(vec![1, 2]),
        };
        assert!(!a.is_equal(Some(&c)));
        let d = IntegersExtraData { values: None };
        let e = IntegersExtraData {
            values: Some(vec![]),
        };
        // 要素数は双方0だが有無が食い違うため偽
        assert!(!d.is_equal(Some(&e)));
    }

    #[test]
    fn integers_copy_empty_becomes_none() {
        let a = IntegersExtraData { values: None };
        let mut dest = IntegersExtraData {
            values: Some(vec![9]),
        };
        a.copy_to(&mut dest, |_| {});
        assert_eq!(dest.values, None);
    }
}
