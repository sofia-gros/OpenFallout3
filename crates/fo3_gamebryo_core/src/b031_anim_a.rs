//! トレッド変換補間器と B スプライン色補間器の下書き。

/// 標本トラックに対する補間状態。
#[derive(Clone, Debug)]
pub struct SampleTrackState {
    /// 標本数
    pub count: usize,
    /// 標本値列
    pub values: Vec<f32>,
    /// 時刻列
    pub times: Vec<f32>,
    /// 現在の標本索引
    pub sample_index: usize,
    /// 前回時刻
    pub previous_time: f32,
    /// 前回値
    pub previous_value: f32,
    /// 値の差分（周回を跨ぐ場合は (1-前回)+今回）
    pub value_delta: f32,
}

/// 線形補間の素朴実装（キー補間の名前つきシームとして使う）。
/// 範囲外は端値へ丸める。
pub fn interpolate_key_linear(time: f32, times: &[f32], values: &[f32], index: &mut usize) -> f32 {
    if times.is_empty() {
        return 0.0;
    }
    if time <= times[0] {
        *index = 0;
        return values[0];
    }
    let last = times.len() - 1;
    if time >= times[last] {
        *index = last;
        return values[last];
    }
    let mut i = 0;
    while i < last && times[i + 1] < time {
        i += 1;
    }
    *index = i;
    let span = times[i + 1] - times[i];
    let t = if span == 0.0 { 0.0 } else { (time - times[i]) / span };
    values[i] + (values[i + 1] - values[i]) * t
}

impl SampleTrackState {
    /// 標本値を更新する。標本があれば補間して差分を計算し、
    /// 常に前回時刻を更新して true を返す。
    pub fn update_sample_value(&mut self, time: f32) -> bool {
        if self.count > 0 {
            let mut index = self.sample_index;
            let value = interpolate_key_linear(time, &self.times, &self.values, &mut index);
            self.sample_index = index;
            if self.previous_time > time && self.previous_value > value {
                self.value_delta = (1.0 - self.previous_value) + value;
            } else {
                self.value_delta = value - self.previous_value;
            }
            self.previous_value = value;
        }
        self.previous_time = time;
        true
    }
}

/// 参照先オブジェクトのフィールド読取り群。
/// 引数が0のときだけ参照先を辿り、欠けていれば0を返す。
pub fn read_linked_i32(link: Option<&[u8]>, arg: i16) -> i32 {
    if arg == 0 {
        if let Some(p) = link {
            if p.len() >= 12 {
                return i32::from_le_bytes([p[8], p[9], p[10], p[11]]);
            }
        }
    }
    0
}

/// 参照先のポインタフィールド（オフセット0x10）を読む。
pub fn read_linked_ptr(link: Option<&[usize]>, flag: u16) -> usize {
    if flag == 0 {
        if let Some(p) = link {
            if p.len() > 2 {
                return p[2];
            }
        }
    }
    0
}

/// 参照先のポインタフィールド（オフセット0x0c）を読む。
pub fn read_linked_ptr_c(link: Option<&[usize]>, arg: i16) -> usize {
    if arg != 0 {
        return 0;
    }
    match link {
        Some(p) if p.len() > 1 => p[1],
        _ => 0,
    }
}

/// 参照先のバイトフィールド（オフセット0x14）を読む。
pub fn read_linked_byte(link: Option<&[u8]>, arg: i16) -> u8 {
    if arg != 0 {
        return 0;
    }
    match link {
        Some(p) if p.len() > 0x14 => p[0x14],
        _ => 0,
    }
}

/// 参照先があるときだけ仮想呼出しを行い、常に戻り値は false。
pub fn call_linked_and_return_false(has_link: bool, arg: i32, sink: &mut Vec<i32>) -> bool {
    if has_link {
        sink.push(arg);
    }
    false
}

/// 保存列挙の呼出し順序を表す名前つきシーム項目。
#[derive(Clone, Debug, PartialEq)]
pub enum SaveStep {
    /// 基底保存
    Base,
    /// 件数保存
    Count(u32),
    /// エントリ名の文字列化
    Name(usize),
    /// 色0の保存
    Color0(usize),
    /// 色1の保存
    Color1(usize),
    /// 対象リンクIDの保存
    LinkId,
}

/// 保存手順: 基底→件数→各エントリ（名前・色0・色1）→リンクID。
pub fn save_steps(num_entries: u32) -> Vec<SaveStep> {
    let mut v = vec![SaveStep::Base, SaveStep::Count(num_entries)];
    for i in 0..num_entries as usize {
        v.push(SaveStep::Name(i));
        v.push(SaveStep::Color0(i));
        v.push(SaveStep::Color1(i));
    }
    v.push(SaveStep::LinkId);
    v
}

/// 複製生成: 新規オブジェクトを作り複製処理を適用したことを表す。
pub fn create_clone_marker() -> bool {
    true
}

/// チャンネル有効判定: フラグ0のとき仮想呼出し結果が0以下なら有効。
pub fn channel_valid(flag: u16, virtual_result: u32) -> bool {
    if flag == 0 {
        return !(0 < virtual_result);
    }
    false
}

/// 値からサイズ区分へ: 0なら4、それ以外は0。
pub fn size_class_for_value(value: u16) -> u32 {
    if value == 0 {
        4
    } else {
        0
    }
}

/// チャンネル結果: 0なら3、それ以外は0。
pub fn channel_result(channel: u16) -> i32 {
    if channel == 0 {
        3
    } else {
        0
    }
}

/// 色ハンドル取得: チャンネルが非0なら 0xffff、0なら保持ハンドル。
pub fn color_handle(channel: u16, stored: u32) -> u32 {
    if channel != 0 {
        return 0xffff;
    }
    stored
}

/// フラグが0のときだけ値を書く。
pub fn set_value_if_flag_clear(stored: &mut u32, value: u32, flag: u16) {
    if flag == 0 {
        *stored = value;
    }
}

/// 色補間器の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorInterpolator {
    /// 前回評価時刻
    pub time: f32,
    /// 現在の拡散色
    pub diffuse: [f32; 4],
    /// キー索引（0xffff は無効）
    pub key: u32,
    /// キー区間の開始時刻
    pub key0: f32,
    /// キー区間の終了時刻
    pub key1: f32,
}

impl ColorInterpolator {
    /// 時刻における色評価。時刻が前回と同じなら保持色をそのまま出す。
    /// キーが有効なら正規化時刻で曲線を評価（名前つきシーム: 曲線評価関数）し、
    /// 保持色を更新してから出力し、時刻を記録する。
    pub fn evaluate(&mut self, time: f32, curve: impl Fn(f32) -> [f32; 4]) -> [f32; 4] {
        if self.time == time {
            return self.diffuse;
        }
        if self.key != 0xffff {
            let normalized = (time - self.key0) / (self.key1 - self.key0);
            self.diffuse = curve(normalized);
        }
        let out = self.diffuse;
        self.time = time;
        out
    }
}

/// 生成オブジェクトの初期値: 色は全0、ハンドルは 0xffff、サイズ52確保分。
pub fn created_object_defaults() -> ([f32; 4], u32, usize) {
    ([0.0, 0.0, 0.0, 0.0], 0xffff, 52)
}

/// 複製プロパティの初期値: 色 (0,0,0,0)、フラグ 0xffff。
pub fn cloned_property_defaults() -> ([f32; 4], u32) {
    ([0.0, 0.0, 0.0, 0.0], 0xffff)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_wrap_delta() {
        let mut s = SampleTrackState {
            count: 2,
            values: vec![0.75, 0.25],
            times: vec![0.0, 1.0],
            sample_index: 0,
            previous_time: 2.0,
            previous_value: 0.9,
            value_delta: 0.0,
        };
        assert!(s.update_sample_value(0.0));
        // 前回時刻>今回 かつ 前回値>今回値 -> (1-0.9)+0.75
        assert!((s.value_delta - 0.85).abs() < 1e-6);
        let mut s2 = SampleTrackState { previous_time: 0.0, previous_value: 0.0, ..s.clone() };
        s2.update_sample_value(1.0);
        assert!((s2.value_delta - 0.25).abs() < 1e-6);
    }
    #[test]
    fn linked_reads() {
        let bytes = [0u8; 24];
        assert_eq!(read_linked_i32(Some(&bytes), 0), 0);
        assert_eq!(read_linked_i32(Some(&bytes), 1), 0);
        assert_eq!(read_linked_ptr(Some(&[9, 8, 7]), 0), 7);
        assert_eq!(read_linked_ptr_c(Some(&[9, 8, 7]), 0), 8);
        assert_eq!(read_linked_byte(Some(&bytes), 0), 0);
        let mut sink = Vec::new();
        assert!(!call_linked_and_return_false(true, 5, &mut sink));
        assert_eq!(sink, vec![5]);
    }
    #[test]
    fn save_order_and_color() {
        let steps = save_steps(2);
        assert_eq!(steps.len(), 2 + 6 + 1);
        assert_eq!(size_class_for_value(0), 4);
        assert_eq!(channel_result(0), 3);
        assert_eq!(color_handle(1, 77), 0xffff);
        assert_eq!(color_handle(0, 77), 77);
        let mut stored = 1;
        set_value_if_flag_clear(&mut stored, 9, 1);
        assert_eq!(stored, 1);
        set_value_if_flag_clear(&mut stored, 9, 0);
        assert_eq!(stored, 9);
        let mut ci = ColorInterpolator { time: 0.0, diffuse: [1.0, 0.0, 0.0, 1.0], key: 0xffff, key0: 0.0, key1: 1.0 };
        assert_eq!(ci.evaluate(0.0, |_| [0.0; 4]), [1.0, 0.0, 0.0, 1.0]);
        ci.key = 3;
        let out = ci.evaluate(0.5, |t| [t, t, t, 1.0]);
        assert_eq!(out, [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(created_object_defaults().2, 52);
    }
}
