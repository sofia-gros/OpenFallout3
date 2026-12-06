//! アニメーション補間器まわりの行群。回転蓄積補間器の評価、色/浮動
//! 小数コントローラの更新、キー基底補間器のキー参照と時間範囲、
//! 時間コントローラの初期化を集める。
//!
//! 部分着地: 生成行は確保サイズと初期値書き込み順序を中核にし、
//! 確保と基底構築はシームに残す。評価行は 3 チャンネル分の
//! 「キー取得 → 件数判定 → 補間 → インデックス書き戻し」手順と
//! 早期終了条件を中核にし、補間計算そのものはシームに残す。

/// 変換値。有効フラグと位置・回転・拡縮を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformValue {
    /// 位置。
    pub position: [f32; 3],
    /// 回転（四元数）。
    pub rotation: [f32; 4],
    /// 拡縮。
    pub scale: f32,
    /// 有効かどうか。
    pub valid: bool,
}

/// キー列取得のシーム。チャンネルごとに (件数, 種別, ストライド) と
/// キー列識別子を返す。
pub trait KeySource {
    /// 位置キー列を取得する。
    fn position_keys(&mut self) -> (u32, i32, u8, usize);
    /// 回転キー列を取得する。
    fn rotation_keys(&mut self) -> (u32, i32, u8, usize);
    /// 拡縮キー列を取得する。
    fn scale_keys(&mut self) -> (u32, i32, u8, usize);
    /// 位置を補間する。
    fn interpolate_position(&mut self, time: f32, keys: usize, kind: i32, count: u32, index: &mut u32, stride: u8) -> [f32; 3];
    /// 回転を補間する。
    fn interpolate_rotation(&mut self, time: f32, keys: usize, kind: i32, count: u32, index: &mut u32, stride: u8) -> [f32; 4];
    /// 拡縮を補間する。
    fn interpolate_scale(&mut self, time: f32, keys: usize, kind: i32, count: u32, index: &mut u32, stride: u8) -> f32;
}

/// 回転蓄積補間器の状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct RotAccumInterpolator {
    /// 常時更新かどうか。
    pub always_update: bool,
    /// 前回評価時刻。
    pub last_time: f32,
    /// 現在値。
    pub value: TransformValue,
    /// 位置インデックス。
    pub position_index: u16,
    /// 回転インデックス。
    pub rotation_index: u16,
    /// 拡縮インデックス。
    pub scale_index: u16,
    /// 前回回転。
    pub previous_rotation: [f32; 4],
}

impl RotAccumInterpolator {
    /// 評価する。
    ///
    /// 手順: 常時更新なら時刻と結果を書き込んで true。同時刻なら結果を
    /// 書き込んで有効性を返す。位置・回転・拡縮の順に、キー列を取得
    /// して件数があれば補間し、インデックスを書き戻す。回転は対象
    /// オブジェクトがある場合に差分合成シームを通す。最後に結果を
    /// 書き込み、無効なら false、有効なら時刻を記録して true。
    pub fn evaluate(
        &mut self,
        time: f32,
        has_object: bool,
        source: &mut dyn KeySource,
        mut compose_object_rotation: impl FnMut([f32; 4], [f32; 4]) -> [f32; 4],
        result: &mut TransformValue,
    ) -> bool {
        if self.always_update {
            self.last_time = time;
            *result = self.value;
            return true;
        }
        if self.last_time == time {
            *result = self.value;
            return self.value.valid;
        }
        let (count, kind, stride, keys) = source.position_keys();
        if count > 0 {
            let mut index = self.position_index as u32;
            self.value.position = source.interpolate_position(time, keys, kind, count, &mut index, stride);
            self.position_index = index as u16;
        }
        let (count, kind, stride, keys) = source.rotation_keys();
        if count > 0 {
            let mut index = self.rotation_index as u32;
            let rotation = source.interpolate_rotation(time, keys, kind, count, &mut index, stride);
            if has_object {
                self.value.rotation = compose_object_rotation(rotation, self.previous_rotation);
            } else {
                self.value.rotation = rotation;
            }
            self.previous_rotation = rotation;
            self.rotation_index = index as u16;
        }
        let (count, kind, stride, keys) = source.scale_keys();
        if count > 0 {
            let mut index = self.scale_index as u32;
            self.value.scale = source.interpolate_scale(time, keys, kind, count, &mut index, stride);
            self.scale_index = index as u16;
        }
        *result = self.value;
        if !self.value.valid {
            return false;
        }
        self.last_time = time;
        true
    }
}

/// 回転値の更新。準備シームを呼んだ後、キー列が空でなければ
/// 先頭キーの回転値を現在値へ取り込む。
pub fn update_rot_value(
    current: &mut [f32; 4],
    mut prepare: impl FnMut(i32),
    arg: i32,
    first_key_rotation: Option<[f32; 4]>,
) {
    prepare(arg);
    if let Some(rotation) = first_key_rotation {
        *current = rotation;
    }
}

/// 補間器生成のシーム。
pub trait InterpolatorAlloc {
    /// 指定サイズで確保する。失敗時は 0。
    fn alloc(&mut self, size: usize) -> usize;
    /// 基底構築を行う。
    fn construct_base(&mut self, object: usize, arg: i32);
}

/// 生成される補間器の初期フィールド。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatedInterpolator {
    /// オブジェクト識別子。
    pub object: usize,
    /// 回転 4 成分。
    pub rotation: [f32; 4],
    /// 第 4 仮想値。
    pub fourth: f32,
}

/// 回転蓄積補間器を生成する（引数なし版）。
/// 確保サイズ 0x58。確保できなければ 0 を返す相当として None。
/// 初期回転は恒等四元数の 4 成分をそのまま並べたもの。
pub fn create_rot_accum_interpolator(alloc: &mut dyn InterpolatorAlloc) -> Option<CreatedInterpolator> {
    let object = alloc.alloc(0x58);
    if object == 0 {
        return None;
    }
    alloc.construct_base(object, 0);
    Some(CreatedInterpolator {
        object,
        rotation: [0.0, 0.0, 0.0, 1.0],
        fourth: 0.0,
    })
}

/// キー基底補間器の破棄。基底破棄シームを呼び、フラグに 1 があれば
/// サイズ 0x0c で解放シームを呼ぶ。常に自分を返す。
pub fn destroy_key_based(
    this: usize,
    flags: u32,
    mut base_destroy: impl FnMut(),
    mut free: impl FnMut(usize, usize),
) -> usize {
    base_destroy();
    if flags & 1 != 0 {
        free(this, 0x0c);
    }
    this
}

/// キー参照。チャンネルのストライド取得 → キー列取得 →
/// 先頭から index × stride バイト進んだ位置、の順で決まる。
pub fn key_at(channel_stride: u8, keys_base: usize, which_key: u32) -> usize {
    keys_base + which_key as usize * channel_stride as usize
}

/// キー時間範囲を求める。
///
/// 初期値は (最大値, 最小値) の組。各チャンネルについて先頭キーと
/// 末尾キーを取り、両方あれば、先頭時刻が現在最小より小さければ
/// 更新し、末尾時刻が現在最大より大きければ更新する。全チャンネル
/// 後も初期値のままなら両方を 0.0 に戻す。
pub fn key_time_range(
    channels: &[(Option<f32>, Option<f32>)],
    begin: &mut f32,
    end: &mut f32,
) {
    *begin = f32::MAX;
    *end = f32::MIN;
    for &(first, last) in channels {
        if let (Some(first_time), Some(last_time)) = (first, last) {
            if first_time < *begin {
                *begin = first_time;
            }
            if last_time > *end {
                *end = last_time;
            }
        }
    }
    if *begin == f32::MAX && *end == f32::MIN {
        *begin = 0.0;
        *end = 0.0;
    }
}

/// 時間コントローラの初期化。活性化シーム → テーブル設定 →
/// フィールド 14 へ空値、フィールド 15 へ 0、の順に行い自分を返す。
pub fn init_time_controller(
    words: &mut [i32; 16],
    table_id: i32,
    empty_value: i32,
    mut set_active: impl FnMut(),
) -> &[i32; 16] {
    set_active();
    words[0] = table_id;
    words[14] = empty_value;
    words[15] = 0;
    words
}


#[cfg(test)]
mod tests {
    use super::*;

    struct Source {
        counts: (u32, u32, u32),
    }
    impl KeySource for Source {
        fn position_keys(&mut self) -> (u32, i32, u8, usize) {
            (self.counts.0, 0, 1, 100)
        }
        fn rotation_keys(&mut self) -> (u32, i32, u8, usize) {
            (self.counts.1, 0, 1, 200)
        }
        fn scale_keys(&mut self) -> (u32, i32, u8, usize) {
            (self.counts.2, 0, 1, 300)
        }
        fn interpolate_position(&mut self, _t: f32, _k: usize, _kind: i32, _c: u32, index: &mut u32, _s: u8) -> [f32; 3] {
            *index = 5;
            [1.0, 2.0, 3.0]
        }
        fn interpolate_rotation(&mut self, _t: f32, _k: usize, _kind: i32, _c: u32, index: &mut u32, _s: u8) -> [f32; 4] {
            *index = 7;
            [0.0, 0.0, 0.0, 1.0]
        }
        fn interpolate_scale(&mut self, _t: f32, _k: usize, _kind: i32, _c: u32, index: &mut u32, _s: u8) -> f32 {
            *index = 9;
            2.5
        }
    }

    #[test]
    fn evaluate_same_time_shortcut_and_full_path() {
        let mut interp = RotAccumInterpolator {
            last_time: 1.0,
            value: TransformValue {
                valid: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut result = TransformValue::default();
        let mut src = Source { counts: (0, 0, 0) };
        assert!(interp.evaluate(1.0, false, &mut src, |r, _| r, &mut result));

        interp.last_time = 0.0;
        let mut src = Source { counts: (1, 1, 1) };
        assert!(interp.evaluate(2.0, false, &mut src, |r, _| r, &mut result));
        assert_eq!(interp.position_index, 5);
        assert_eq!(interp.rotation_index, 7);
        assert_eq!(interp.scale_index, 9);
        assert_eq!(result.position, [1.0, 2.0, 3.0]);
        assert_eq!(result.scale, 2.5);
        assert_eq!(interp.last_time, 2.0);
    }

    #[test]
    fn key_time_range_updates_and_resets() {
        let mut begin = 0.0;
        let mut end = 0.0;
        key_time_range(&[(Some(2.0), Some(9.0)), (Some(1.0), Some(5.0)), (None, Some(3.0))], &mut begin, &mut end);
        assert_eq!((begin, end), (1.0, 9.0));
        key_time_range(&[(None, None)], &mut begin, &mut end);
        assert_eq!((begin, end), (0.0, 0.0));
    }

    #[test]
    fn destroy_and_key_at_and_init_controller() {
        let mut freed = Vec::new();
        let this = destroy_key_based(77, 1, || {}, |p, s| freed.push((p, s)));
        assert_eq!(this, 77);
        assert_eq!(freed, vec![(77, 0x0c)]);
        assert_eq!(key_at(16, 1000, 3), 1048);
        let mut words = [0i32; 16];
        let mut active = false;
        init_time_controller(&mut words, 55, -1, || active = true);
        assert!(active);
        assert_eq!((words[0], words[14], words[15]), (55, -1, 0));
    }

    struct Alloc {
        fail: bool,
        sizes: Vec<usize>,
    }
    impl InterpolatorAlloc for Alloc {
        fn alloc(&mut self, size: usize) -> usize {
            self.sizes.push(size);
            if self.fail {
                0
            } else {
                1234
            }
        }
        fn construct_base(&mut self, _o: usize, _a: i32) {}
    }

    #[test]
    fn create_paths_use_expected_sizes() {
        let mut alloc = Alloc {
            fail: false,
            sizes: Vec::new(),
        };
        assert!(create_rot_accum_interpolator(&mut alloc).is_some());
        assert_eq!(alloc.sizes, vec![0x58]);
        let mut failing = Alloc {
            fail: true,
            sizes: Vec::new(),
        };
        assert!(create_rot_accum_interpolator(&mut failing).is_none());
    }

}
