//! B023 ドラフト: B スプライン補間器群 (チャネルハンドル・時刻評価・
//! 複製・等値判定・変換補間の更新) の関数群。
//!
//! 各関数は原典の計算トレースをそのまま写す。スプライン計算そのもの
//! など未モデル化の被呼び出しは継ぎ目 (クロージャ引数) とする。

/// 無効ハンドル値。
pub const INVALID_HANDLE: u32 = 0xffff;
/// 圧縮スカラの最大値 (無限大相当)。
pub const MAX_COMP_SCALAR: f32 = 3.402_823_5e38;

/// 制御点参照を持つ補間器の共通状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplineChannelState {
    /// 参照先オブジェクトのタグ (オフセット 0x10 相当)。
    pub source: Option<u32>,
    /// 第 1 出力値 (参照先 +8)。
    pub first: i32,
    /// 戻り値 (参照先 +0x0c)。
    pub result: i32,
    /// 第 2 出力値 (参照先 +0x10)。
    pub second: i32,
    /// 第 3 出力値 (参照先 +0x14)。
    pub third: i8,
}

/// チャネル情報の読み出し: 参照先があればその 3 値を書き込み結果を
/// 返し、無ければ全て 0 にして 0 を返す。
pub fn read_channel_info(state: &SplineChannelState, out: &mut (i32, i32, i8)) -> i32 {
    if state.source.is_some() {
        out.0 = state.first;
        out.1 = state.second;
        out.2 = state.third;
        return state.result;
    }
    out.0 = 0;
    out.1 = 0;
    out.2 = 0;
    0
}

/// 浮動小数スプライン補間器の状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplineFloatInterpolator {
    /// 前回評価時刻 (オフセット 0x08 相当)。
    pub last_time: f32,
    /// 開始時刻 (オフセット 0x0c 相当)。
    pub start_time: f32,
    /// 終了時刻 (オフセット 0x10 相当)。
    pub end_time: f32,
    /// 現在値 (オフセット 0x1c 相当)。
    pub float_value: f32,
    /// ハンドル (オフセット 0x20 相当)。
    pub handle: u32,
    /// オフセット (オフセット 0x24 相当)。
    pub offset: f32,
    /// 半範囲 (オフセット 0x28 相当)。
    pub half_range: f32,
}

impl SplineFloatInterpolator {
    /// 引数付き構築: 基底へ (第 1 引数, 第 3 引数) を渡し、第 2 引数を
    /// ハンドルへ入れる。
    pub fn new_with_handle(_base_first: i32, handle: i32, _base_second: i32) -> Self {
        Self {
            last_time: 0.0,
            start_time: 0.0,
            end_time: 0.0,
            float_value: 0.0,
            handle: handle as u32,
            offset: 0.0,
            half_range: 0.0,
        }
    }

    /// 生成: 基底 (0, 無効, 0)、スカラ対は最大圧縮値。
    pub fn create_object() -> Self {
        let mut object = Self::new_with_handle(0, INVALID_HANDLE as i32, 0);
        object.offset = MAX_COMP_SCALAR;
        object.half_range = MAX_COMP_SCALAR;
        object
    }

    /// チャネル判定: チャネル 0 のときだけ真 (内部で 0 と比較)。
    pub fn channel_is_zero(channel: u16) -> bool {
        let zero: u16 = 0;
        zero == channel
    }

    /// 索引によるハンドル取得: 索引 0 なら自分のハンドル、それ以外は
    /// 無効ハンドルを返す。
    pub fn handle_by_index(&self, index: u16) -> u32 {
        let mut result = INVALID_HANDLE;
        if index == 0 {
            result = self.handle;
        }
        result
    }

    /// 索引 0 のときだけハンドルを設定する。
    pub fn set_handle_if_first_index(&mut self, handle: u32, index: u16) {
        if index == 0 {
            self.handle = handle;
        }
    }

    /// 時刻評価 (素の浮動小数版): 前回と同時刻なら現在値を書いて真。
    /// ハンドルが有効なら正規化時刻で計算継ぎ目を呼ぶ。現在値を
    /// 書き、前回時刻を更新して真を返す。
    pub fn evaluate_at<Calc>(&mut self, time: f32, out: &mut f32, mut calc: Calc) -> bool
    where
        Calc: FnMut(f32, &mut f32, u32, u32),
    {
        if self.last_time == time {
            *out = self.float_value;
            return true;
        }
        if self.handle != INVALID_HANDLE {
            let t = (time - self.start_time) / (self.end_time - self.start_time);
            calc(t, &mut self.float_value, 1, self.handle);
        }
        *out = self.float_value;
        self.last_time = time;
        true
    }

    /// 時刻評価 (圧縮版): 計算継ぎ目へオフセットと半範囲も渡す。
    pub fn evaluate_at_comp<Calc>(&mut self, time: f32, out: &mut f32, mut calc: Calc) -> bool
    where
        Calc: FnMut(f32, &mut f32, u32, u32, f32, f32),
    {
        if self.last_time == time {
            *out = self.float_value;
            return true;
        }
        if self.handle != INVALID_HANDLE {
            let t = (time - self.start_time) / (self.end_time - self.start_time);
            calc(
                t,
                &mut self.float_value,
                1,
                self.handle,
                self.offset,
                self.half_range,
            );
        }
        *out = self.float_value;
        self.last_time = time;
        true
    }

    /// 複製: 既定構築→基底複写→現在値とハンドルを複写する。
    pub fn clone_plain<BaseCopy>(&self, mut base_copy: BaseCopy) -> Self
    where
        BaseCopy: FnMut(&Self, &mut Self),
    {
        let mut dest = Self::new_with_handle(0, 0, 0);
        dest.handle = INVALID_HANDLE;
        base_copy(self, &mut dest);
        dest.float_value = self.float_value;
        dest.handle = self.handle;
        dest
    }

    /// 複製 (圧縮版): 構築→複写継ぎ目→範囲 2 値を複写する。
    pub fn clone_comp<Copy>(&self, arg: i32, mut copy: Copy) -> Self
    where
        Copy: FnMut(&Self, &mut Self, i32),
    {
        let mut dest = Self::create_object();
        copy(self, &mut dest, arg);
        dest.offset = self.offset;
        dest.half_range = self.half_range;
        dest
    }

    /// 等値判定 (圧縮版): 補間等値の継ぎ目が真で、範囲 2 値が全て
    /// 一致すれば真。
    pub fn equals_comp<Eq>(&self, other: &Self, mut interp_equal: Eq) -> bool
    where
        Eq: FnMut(&Self, &Self) -> bool,
    {
        if !interp_equal(self, other) {
            return false;
        }
        for index in 0..2 {
            let (a, b) = if index == 0 {
                (self.offset, other.offset)
            } else {
                (self.half_range, other.half_range)
            };
            if a != b {
                return false;
            }
        }
        true
    }

    /// 二進保存: 基底保存→現在値→ハンドルの順に書く。
    pub fn save_binary<Write>(&self, log: &mut Vec<String>, mut write: Write)
    where
        Write: FnMut(&mut Vec<String>, &str),
    {
        write(log, "base");
        write(log, &format!("value:{}", self.float_value));
        write(log, &format!("handle:{}", self.handle));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_info() {
        let mut out = (9, 9, 9);
        let state = SplineChannelState {
            source: Some(1),
            first: 3,
            result: 7,
            second: 4,
            third: 5,
        };
        assert_eq!(read_channel_info(&state, &mut out), 7);
        assert_eq!(out, (3, 4, 5));
        let empty = SplineChannelState {
            source: None,
            first: 3,
            result: 7,
            second: 4,
            third: 5,
        };
        assert_eq!(read_channel_info(&empty, &mut out), 0);
        assert_eq!(out, (0, 0, 0));
    }

    #[test]
    fn handle_rules() {
        let mut interp = SplineFloatInterpolator::create_object();
        assert_eq!(interp.handle, INVALID_HANDLE);
        assert_eq!(interp.offset, MAX_COMP_SCALAR);
        assert!(SplineFloatInterpolator::channel_is_zero(0));
        assert!(!SplineFloatInterpolator::channel_is_zero(1));
        interp.set_handle_if_first_index(12, 1);
        assert_eq!(interp.handle, INVALID_HANDLE);
        interp.set_handle_if_first_index(12, 0);
        assert_eq!(interp.handle_by_index(0), 12);
        assert_eq!(interp.handle_by_index(2), INVALID_HANDLE);
    }

    #[test]
    fn evaluate_caches_time() {
        let mut interp = SplineFloatInterpolator {
            last_time: 0.0,
            start_time: 0.0,
            end_time: 2.0,
            float_value: 1.0,
            handle: 5,
            offset: 10.0,
            half_range: 2.0,
        };
        let mut out = 0.0;
        let mut calls = 0;
        assert!(interp.evaluate_at(1.0, &mut out, |t, v, _, _| {
            calls += 1;
            assert!((t - 0.5).abs() < 1e-6);
            *v = 3.0;
        }));
        assert_eq!(out, 3.0);
        assert!(interp.evaluate_at(1.0, &mut out, |_, _, _, _| panic!("cached")));
        assert_eq!(calls, 1);
        let mut seen = Vec::new();
        assert!(interp.evaluate_at_comp(2.0, &mut out, |t, v, n, h, o, r| {
            seen.push((t, n, h, o, r));
            *v = 4.0;
        }));
        assert_eq!(seen, vec![(1.0, 1, 5, 10.0, 2.0)]);
        assert_eq!(out, 4.0);
    }

    #[test]
    fn spline_clone_and_save() {
        let source = SplineFloatInterpolator {
            last_time: 0.0,
            start_time: 0.0,
            end_time: 1.0,
            float_value: 2.5,
            handle: 8,
            offset: 1.0,
            half_range: 3.0,
        };
        let cloned = source.clone_plain(|_, _| {});
        assert_eq!(cloned.float_value, 2.5);
        assert_eq!(cloned.handle, 8);
        let comp = source.clone_comp(0, |_, _, _| {});
        assert_eq!(comp.offset, 1.0);
        assert!(source.equals_comp(&source, |_, _| true));
        let mut log = Vec::new();
        source.save_binary(&mut log, |log, s| log.push(s.to_string()));
        assert_eq!(log, vec!["base", "value:2.5", "handle:8"]);
    }
}
