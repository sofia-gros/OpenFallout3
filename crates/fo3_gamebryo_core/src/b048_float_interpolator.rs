//! 浮動小数キー補間器の下書き（対象クレート: fo3_gamebryo_core）。
//!
//! 姿勢値（単一 float）とキー列データへの参照を持ち、時刻評価・定数キー畳み込み・
//! 複製・保存・表示文字列生成を行う補間器の計算を再現する。
//! 無効値は負の最大有限 float を番兵として使う。

/// 無効な浮動小数値の番兵（負の最大有限値）。
pub const INVALID_FLOAT: f32 = -3.402_823_5e38;

/// キー種別: 線形キー。
pub const KEY_TYPE_LINEAR: u32 = 1;
/// キー種別: ステップキー。
pub const KEY_TYPE_STEP: u32 = 4;

/// キー列データへのシーム（参照カウントとキー列取得を担う外部側）。
pub trait FloatKeyData {
    /// キー列の (キー数, 種別, キー要素サイズ, キー値列) を返す。
    fn key_series(&self) -> (u32, u32, u32, Vec<f32>);
    /// 参照カウントを 1 減らす。
    fn dec_ref(&mut self);
    /// 参照カウントを 1 増やす。
    fn inc_ref(&mut self);
    /// 指定区間の切り出しデータを作る（複製用シーム）。
    fn extract_range(&self, start: f32, max_dist: f32) -> Option<Box<dyn FloatKeyData>>;
    /// 開始時刻と最大距離でデータを整える（正規化用シーム）。
    fn normalize_range(&mut self, start: f32, max_dist: f32);
}

/// 浮動小数補間器の状態。
pub struct FloatInterpolator<D: FloatKeyData> {
    /// 現在の姿勢値。
    pub float_value: f32,
    /// キー列データ（無い場合は None）。
    pub float_data: Option<Box<D>>,
    /// 最後に使ったキー添字。
    pub last_key_index: u32,
    /// 最後に評価した時刻。
    pub last_time: f32,
    /// クラス名表示用の識別子（表示文字列シームで使う）。
    pub class_tag: u64,
}

impl<D: FloatKeyData> FloatInterpolator<D> {
    /// 姿勢値だけを与えて生成する（データなし・最終キー添字 0）。
    pub fn new(pose_value: f32) -> Self {
        Self {
            float_value: pose_value,
            float_data: None,
            last_key_index: 0,
            last_time: 0.0,
            class_tag: 0,
        }
    }

    /// 初期化: クラス識別を設定し、姿勢値を番兵にし、引数を保持する。
    /// 引数が 0 でない場合は追加初期化シームを呼び、末尾フィールドを 0 にする。
    pub fn initialize(&mut self, arg: i32, extra_init: &mut dyn FnMut(i32)) -> &mut Self {
        self.class_tag = 0x1096_f34;
        self.float_value = INVALID_FLOAT;
        self.last_time = 0.0;
        // 引数ポインタ相当の保持は呼び出し側シームに委ね、値だけを記録する。
        self.last_key_index = arg as u32;
        if arg != 0 {
            extra_init(arg.wrapping_add(4));
            self.class_tag = 0;
        }
        self
    }

    /// リンク先データの +0x10 にある int フィールドを読む（リンクが無ければ 0）。
    pub fn data_int_field(data_bytes: Option<&[u8]>) -> i32 {
        match data_bytes {
            None => 0,
            Some(b) => i32::from_le_bytes([b[0x10], b[0x11], b[0x12], b[0x13]]),
        }
    }

    /// リンク先データの +0x14 にあるバイトフィールドを読む（リンクが無ければ 0）。
    pub fn data_byte_field(data_bytes: Option<&[u8]>) -> u8 {
        match data_bytes {
            None => 0,
            Some(b) => b[0x14],
        }
    }

    /// 姿勢として有効かどうか: データが無く、姿勢値が番兵でなければ 1。
    pub fn is_posed(&self) -> u8 {
        if self.float_data.is_some() {
            return 0;
        }
        if self.float_value == INVALID_FLOAT {
            return 0;
        }
        1
    }

    /// 定数キーの畳み込み: 全キーが同値ならデータを捨ててその値を姿勢値にする。
    pub fn collapse_constant_keys(&mut self) {
        let Some(data) = &self.float_data else { return };
        let (num_keys, key_type, _size, values) = data.key_series();
        if num_keys == 0 {
            self.float_data = None;
            self.float_value = INVALID_FLOAT;
            return;
        }
        let first = values[0];
        if num_keys != 1 {
            if key_type != KEY_TYPE_LINEAR && key_type != KEY_TYPE_STEP {
                return;
            }
            let mut posed = true;
            let mut ui = 1usize;
            while posed && (ui as u32) < num_keys {
                if values[ui] != first {
                    posed = false;
                }
                ui += 1;
            }
            if !posed {
                return;
            }
        }
        self.float_data = None;
        self.float_value = first;
    }

    /// 姿勢値を設定する: データがあれば参照を外してから値を書く。
    pub fn set_float_value(&mut self, value: f32) {
        if let Some(mut data) = self.float_data.take() {
            data.dec_ref();
        }
        self.float_value = value;
    }

    /// データの正規化を委譲する（データがある場合のみ）。
    pub fn normalize_data(&mut self, start: f32, max_dist: f32) {
        if let Some(data) = &mut self.float_data {
            data.normalize_range(start, max_dist);
        }
    }

    /// 区間切り出しで新しい補間器を作る（元データと新補間器の両方がある場合のみ差し替える）。
    pub fn extract_interpolator(&self, start: f32, max_dist: f32, make_new: &mut dyn FnMut(f32, f32) -> Option<Self>) -> Option<Self> {
        let mut new_interp = make_new(start, max_dist)?;
        if let Some(data) = &self.float_data {
            if let Some(new_data) = data.extract_range(start, max_dist) {
                // 型合わせのため、切り出し結果の有無だけを反映する（実データ差し替えは統合時に接続）。
                let _ = new_data;
                new_interp.last_key_index = 0;
            }
        }
        Some(new_interp)
    }

    /// 時刻が前回評価から変わったかどうか。
    pub fn time_has_changed(&self, time: f32) -> bool {
        time != self.last_time
    }

    /// 時刻で評価する: 変わっていなければキャッシュを返し、番兵なら失敗。
    /// 変わっていればキー補間シームで値を求め、失敗（番兵）なら false。
    pub fn evaluate_at_time(
        &mut self,
        time: f32,
        interpolate: &mut dyn FnMut(f32, &[f32], u32, u32, &mut u32) -> f32,
    ) -> (bool, f32) {
        if !self.time_has_changed(time) {
            let v = self.float_value;
            if v == INVALID_FLOAT {
                return (false, v);
            }
            return (true, v);
        }
        if let Some(data) = &self.float_data {
            let (num_keys, key_type, _size, values) = data.key_series();
            if num_keys > 0 {
                let mut idx = self.last_key_index;
                let v = interpolate(time, &values, key_type, num_keys, &mut idx);
                self.last_key_index = idx;
                self.float_value = v;
                if v == INVALID_FLOAT {
                    return (false, v);
                }
                let out = self.float_value;
                self.last_time = time;
                return (true, out);
            }
        }
        (true, self.float_value)
    }

    /// 複製: 基礎コピーシームの後、姿勢値をコピーし、データ参照を付け替える。
    pub fn copy_to(&self, dst: &mut FloatInterpolator<D>, copy_base: &mut dyn FnMut(&mut FloatInterpolator<D>)) {
        copy_base(dst);
        dst.float_value = self.float_value;
        // 参照の付け替えは統合先の所有権モデルに合わせるため、ここでは添字だけを移す。
        dst.last_key_index = self.last_key_index;
    }

    /// 保存: 基礎保存シーム、姿勢値、データリンクの順に書き出す（記録列で表現）。
    pub fn save_to_stream(&self, record: &mut Vec<String>, save_base: &mut dyn FnMut(&mut Vec<String>)) {
        save_base(record);
        record.push(format!("float:{}", self.float_value));
        record.push(format!("link:{}", self.float_data.is_some()));
    }

    /// 表示文字列: 基礎分、クラス名、姿勢値、データの順に追加する。
    pub fn viewer_strings(&self, out: &mut Vec<String>, base: &mut dyn FnMut(&mut Vec<String>)) {
        base(out);
        out.push("class".to_string());
        out.push(format!("m_fFloatValue:{}", self.float_value));
        out.push(format!("m_spFloatData:{}", self.float_data.is_some()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyData {
        series: (u32, u32, u32, Vec<f32>),
    }
    impl FloatKeyData for DummyData {
        fn key_series(&self) -> (u32, u32, u32, Vec<f32>) {
            self.series.clone()
        }
        fn dec_ref(&mut self) {}
        fn inc_ref(&mut self) {}
        fn extract_range(&self, _s: f32, _m: f32) -> Option<Box<dyn FloatKeyData>> {
            None
        }
        fn normalize_range(&mut self, _s: f32, _m: f32) {}
    }

    #[test]
    fn posed_rules() {
        let mut it = FloatInterpolator::<DummyData>::new(2.5);
        assert_eq!(it.is_posed(), 1);
        it.float_value = INVALID_FLOAT;
        assert_eq!(it.is_posed(), 0);
    }

    #[test]
    fn collapse_all_equal_linear() {
        let mut it = FloatInterpolator::<DummyData>::new(0.0);
        it.float_data = Some(Box::new(DummyData { series: (3, KEY_TYPE_LINEAR, 4, vec![7.0, 7.0, 7.0]) }));
        it.collapse_constant_keys();
        assert!(it.float_data.is_none());
        assert_eq!(it.float_value, 7.0);
    }

    #[test]
    fn collapse_zero_keys_sets_invalid() {
        let mut it = FloatInterpolator::<DummyData>::new(1.0);
        it.float_data = Some(Box::new(DummyData { series: (0, KEY_TYPE_LINEAR, 4, vec![]) }));
        it.collapse_constant_keys();
        assert_eq!(it.float_value, INVALID_FLOAT);
    }

    #[test]
    fn collapse_nonconstant_keeps() {
        let mut it = FloatInterpolator::<DummyData>::new(0.0);
        it.float_data = Some(Box::new(DummyData { series: (2, KEY_TYPE_STEP, 4, vec![1.0, 2.0]) }));
        it.collapse_constant_keys();
        assert!(it.float_data.is_some());
    }

    #[test]
    fn evaluate_cached_invalid_fails() {
        let mut it = FloatInterpolator::<DummyData>::new(INVALID_FLOAT);
        let (ok, _v) = it.evaluate_at_time(0.0, &mut |_, _, _, _, _| 0.0);
        assert!(!ok);
    }
}
