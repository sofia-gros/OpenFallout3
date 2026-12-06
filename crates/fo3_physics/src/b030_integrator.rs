//! 積分器の成分クリア、モーション設定の妥当性検証、変換折り畳み結果の
//! 初期化と結果表示の下書き。

/// 積分器の写し。対象成分はオフセット間隔を保った配列で表す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntegratorState {
    /// オフセット 0x0C 相当の成分。
    pub comp_c: f32,
    /// オフセット 0x14 相当の成分。
    pub comp_14: f32,
    /// オフセット 0x1C 相当の成分。
    pub comp_1c: f32,
}

impl IntegratorState {
    /// 3 成分を 0.0f にクリアする。
    pub fn clear_components(&mut self) {
        self.comp_c = 0.0;
        self.comp_14 = 0.0;
        self.comp_1c = 0.0;
    }
}

/// モーション設定。先頭 5 値は 0..=1、残り 7 値は非負が妥当条件。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionSettings {
    /// 設定値 12 個。
    pub values: [f32; 12],
}

impl MotionSettings {
    /// 妥当性を検証する。全条件の論理積を順に評価する。
    pub fn is_valid(&self) -> bool {
        let mut result = true;
        for i in 0..5 {
            result = result && self.values[i] >= 0.0 && self.values[i] <= 1.0;
        }
        for i in 5..12 {
            result = result && self.values[i] >= 0.0;
        }
        result
    }
}

/// 変換折り畳み結果の保持体。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollapseResults {
    /// 第 1 結果。
    pub first: i32,
    /// 第 2 結果。
    pub second: i32,
    /// 有効状態。
    pub enabled: bool,
}

impl CollapseResults {
    /// 既定構築。両結果 0、有効状態は真。
    pub fn new() -> Self {
        Self { first: 0, second: 0, enabled: true }
    }
}

impl Default for CollapseResults {
    fn default() -> Self {
        Self::new()
    }
}

/// 4 単語のクリア対象。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FourWords {
    /// 単語列。
    pub words: [i32; 4],
}

impl FourWords {
    /// 全単語を 0 にする。
    pub fn clear(&mut self) {
        self.words = [0, 0, 0, 0];
    }
}

/// 基底部のクリアを含む保持体。構築時に基底側クリアも行う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollapseBase {
    /// 自身の 4 単語。
    pub own: FourWords,
    /// 基底の 4 単語。
    pub base: FourWords,
}

impl CollapseBase {
    /// 構築。自身の 4 単語を 0 にし、基底のクリアも呼ぶ。
    pub fn new() -> Self {
        let mut s = Self { own: FourWords::default(), base: FourWords::default() };
        s.own.words = [0, 0, 0, 0];
        s.base.clear();
        s
    }
}

impl Default for CollapseBase {
    fn default() -> Self {
        Self::new()
    }
}

/// 結果表示の出力シーム。
pub trait ResultMessageSink {
    /// 見出しと値と行番号を持つメッセージを出す。
    fn message(&mut self, text: &str, value: i32, line: i32);
}

/// 変換折り畳み結果の数値群。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollapseCounts {
    /// 折り畳まれた形状数。
    pub collapsed: i32,
    /// 恒等変換の除去数。
    pub identity_removed: i32,
    /// 特殊化された変換形状数。
    pub specialized: i32,
    /// リストへ伝播した変換数。
    pub propagated: i32,
}

/// 結果を 4 件、固定の見出しと行番号 57〜60 の順で表示する。
pub fn print_collapse_results(counts: &CollapseCounts, sink: &mut dyn ResultMessageSink) {
    sink.message("Number of collapsed shapes :", counts.collapsed, 57);
    sink.message("Number of identity transforms removed :", counts.identity_removed, 58);
    sink.message("Number of specialized transform shapes :", counts.specialized, 59);
    sink.message("Number of propagated transforms to lists :", counts.propagated, 60);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_and_valid() {
        let mut s = IntegratorState { comp_c: 1.0, comp_14: 2.0, comp_1c: 3.0 };
        s.clear_components();
        assert_eq!(s, IntegratorState::default());
        let mut m = MotionSettings { values: [0.5; 12] };
        assert!(m.is_valid());
        m.values[0] = 1.5;
        assert!(!m.is_valid());
        m.values[0] = 0.5;
        m.values[11] = -0.1;
        assert!(!m.is_valid());
    }

    #[test]
    fn results_ctor() {
        let r = CollapseResults::new();
        assert_eq!(r.first, 0);
        assert_eq!(r.second, 0);
        assert!(r.enabled);
    }
}
