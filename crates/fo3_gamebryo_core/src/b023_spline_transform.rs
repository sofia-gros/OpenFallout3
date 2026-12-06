//! B023 ドラフト: 圧縮変換スプライン補間器 (構築・複写・等値・
//! 複製・評価器生成・変換の更新) 。
//!
//! 各関数は原典の計算トレースをそのまま写す。スプライン計算は
//! 継ぎ目 (クロージャ引数) とする。

use super::b023_spline_interp::{INVALID_HANDLE, MAX_COMP_SCALAR};

/// 四元数変換値 (平行移動・回転・拡縮)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuatTransformValue {
    /// 平行移動。
    pub translate: [f32; 3],
    /// 回転 (x, y, z, w)。
    pub rotate: [f32; 4],
    /// 拡縮。
    pub scale: f32,
}

/// 既定変換: 平行移動ゼロ・単位回転・拡縮 1。
pub const DEFAULT_TRANSFORM: QuatTransformValue = QuatTransformValue {
    translate: [0.0; 3],
    rotate: [0.0, 0.0, 0.0, 1.0],
    scale: 1.0,
};

/// 圧縮変換補間器の状態。
#[derive(Debug, Clone, PartialEq)]
pub struct CompTransformInterpolator {
    /// 既定変換。
    pub default_transform: QuatTransformValue,
    /// 平行移動ハンドル。
    pub trans_handle: u32,
    /// 回転ハンドル。
    pub rot_handle: u32,
    /// 拡縮ハンドル。
    pub scale_handle: u32,
    /// オフセットと半範囲の 6 値。
    pub offset_and_half_range: [f32; 6],
    /// 開始時刻。
    pub start_time: f32,
    /// 終了時刻。
    pub end_time: f32,
    /// 前回評価時刻。
    pub last_time: f32,
}

impl CompTransformInterpolator {
    /// 構築: 基底へ (第 1 引数, 第 5 引数) を渡し、既定変換と
    /// ハンドル 3 個 (第 2〜4 引数) を設定する。範囲は無限大相当。
    pub fn new(args: [i32; 5]) -> Self {
        Self {
            default_transform: DEFAULT_TRANSFORM,
            trans_handle: args[1] as u32,
            rot_handle: args[2] as u32,
            scale_handle: args[3] as u32,
            offset_and_half_range: [MAX_COMP_SCALAR; 6],
            start_time: 0.0,
            end_time: 0.0,
            last_time: 0.0,
        }
    }

    /// メンバ複写: 基底複写の継ぎ目を呼んでから既定変換とハンドル
    /// 3 個を複写する (範囲 6 値はこの本体では複写しない)。
    pub fn copy_member_data<BaseCopy>(&self, dest: &mut Self, mut base_copy: BaseCopy)
    where
        BaseCopy: FnMut(&Self, &mut Self),
    {
        base_copy(self, dest);
        dest.default_transform = self.default_transform;
        dest.trans_handle = self.trans_handle;
        dest.rot_handle = self.rot_handle;
        dest.scale_handle = self.scale_handle;
    }

    /// 等値判定: 基底判定が真で、範囲 6 値が全て一致すれば真。
    pub fn is_equal<BaseEqual>(&self, other: &Self, mut base_equal: BaseEqual) -> bool
    where
        BaseEqual: FnMut(&Self, &Self) -> bool,
    {
        if !base_equal(self, other) {
            return false;
        }
        for index in 0..6 {
            if self.offset_and_half_range[index] != other.offset_and_half_range[index] {
                return false;
            }
        }
        true
    }

    /// 複製: 既定構築した複写先へメンバ複写 (範囲含む) を行う。
    pub fn create_clone<BaseCopy>(&self, base_copy: BaseCopy) -> Self
    where
        BaseCopy: FnMut(&Self, &mut Self),
    {
        let mut dest = Self::new([0, 0, 0, 0, 0]);
        self.copy_member_data(&mut dest, base_copy);
        dest.offset_and_half_range = self.offset_and_half_range;
        dest
    }

    /// 評価器の生成: ハンドル全て無効・引数 (0, 無効, 無効, 無効, 0)。
    pub fn create_evaluator() -> Self {
        Self::new([
            0,
            INVALID_HANDLE as i32,
            INVALID_HANDLE as i32,
            INVALID_HANDLE as i32,
            0,
        ])
    }

    /// 変換の更新: 前回と同時刻なら既定変換を書き、無効マーカー
    /// 判定 (拡縮・回転 y・平行移動 x が全て無効値) の否定を返す。
    /// それ以外は正規化時刻で各有効チャネルを計算し、既定変換へ
    /// 反映してから出力し、全マーカー無効なら偽、そうでなければ
    /// 前回時刻を更新して真を返す。
    pub fn update<Calc>(
        &mut self,
        time: f32,
        invalid_marker: f32,
        out: &mut QuatTransformValue,
        mut calc: Calc,
    ) -> bool
    where
        Calc: FnMut(f32, &mut [f32; 4], usize, u32, f32, f32),
    {
        if self.last_time == time {
            *out = self.default_transform;
            let t = &self.default_transform;
            return !(t.scale == invalid_marker
                && t.rotate[1] == invalid_marker
                && t.translate[0] == invalid_marker);
        }
        let normalized = (time - self.start_time) / (self.end_time - self.start_time);
        let mut values = [0.0f32; 4];
        if self.trans_handle != INVALID_HANDLE {
            calc(
                normalized,
                &mut values,
                3,
                self.trans_handle,
                self.offset_and_half_range[0],
                self.offset_and_half_range[1],
            );
            self.default_transform.translate = [values[0], values[1], values[2]];
        }
        if self.rot_handle != INVALID_HANDLE {
            calc(
                normalized,
                &mut values,
                4,
                self.rot_handle,
                self.offset_and_half_range[2],
                self.offset_and_half_range[3],
            );
            self.default_transform.rotate = values;
            // 回転の符号正規化は被呼び出し側の継ぎ目内で行われる。
        }
        if self.scale_handle != INVALID_HANDLE {
            calc(
                normalized,
                &mut values,
                1,
                self.scale_handle,
                self.offset_and_half_range[4],
                self.offset_and_half_range[5],
            );
            self.default_transform.scale = values[0];
        }
        *out = self.default_transform;
        let t = &self.default_transform;
        if t.scale == invalid_marker
            && t.rotate[1] == invalid_marker
            && t.translate[0] == invalid_marker
        {
            return false;
        }
        self.last_time = time;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comp_transform_copy_equal_clone() {
        let mut source = CompTransformInterpolator::new([1, 10, 20, 30, 2]);
        source.offset_and_half_range = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut dest = CompTransformInterpolator::new([0; 5]);
        source.copy_member_data(&mut dest, |_, _| {});
        assert_eq!(dest.trans_handle, 10);
        assert_eq!(dest.offset_and_half_range, [MAX_COMP_SCALAR; 6]);
        assert!(source.is_equal(&source, |_, _| true));
        let mut other = source.clone();
        other.offset_and_half_range[5] = 99.0;
        assert!(!source.is_equal(&other, |_, _| true));
        let cloned = source.create_clone(|_, _| {});
        assert_eq!(cloned.offset_and_half_range, source.offset_and_half_range);
        let evaluator = CompTransformInterpolator::create_evaluator();
        assert_eq!(evaluator.trans_handle, INVALID_HANDLE);
    }

    #[test]
    fn comp_transform_update() {
        let mut interp =
            CompTransformInterpolator::new([0, 1, INVALID_HANDLE as i32, INVALID_HANDLE as i32, 0]);
        interp.start_time = 0.0;
        interp.end_time = 2.0;
        interp.last_time = -1.0;
        let mut out = DEFAULT_TRANSFORM;
        let ok = interp.update(1.0, -999.0, &mut out, |t, v, n, h, o, r| {
            assert!((t - 0.5).abs() < 1e-6);
            assert_eq!((n, h), (3, 1));
            assert_eq!((o, r), (MAX_COMP_SCALAR, MAX_COMP_SCALAR));
            *v = [7.0, 8.0, 9.0, 0.0];
        });
        assert!(ok);
        assert_eq!(out.translate, [7.0, 8.0, 9.0]);
        assert_eq!(interp.last_time, 1.0);
        // 同時刻: 既定変換を返し、マーカー判定は偽でないので真。
        let ok2 = interp.update(1.0, -999.0, &mut out, |_, _, _, _, _, _| panic!("cached"));
        assert!(ok2);
    }
}
