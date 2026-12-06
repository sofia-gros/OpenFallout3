//! 視線 IK ノートと B スプライン点補間器の下書き。
//!
//! ノート: 等値比較は基底同一性→距離スケール→状態の順。テキストキーの
//! 解析は接頭辞・空白・4 文字の数値・開始/停止キーワードを順に判定する。
//! スプライン: チャンネル 0 のみが制御ハンドルを持ち、サンプリングは
//! 前回時刻と一致すれば前回値をそのまま返す。

use crate::b027_anim_common::{Point3, ViewerStrings, ZERO_POINT};

/// 視線 IK ノートのモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct LookIkNote {
    /// 基底同一性トークン。
    pub identity: u64,
    /// 距離スケール。
    pub distance_scale: f32,
    /// 状態（モード値）。
    pub state: i32,
    /// 生成時に置かれる第 1 フィールド（初期 0.0）。
    pub field_0c: f32,
    /// 生成時に置かれる第 2 フィールド（初期 2）。
    pub field_08: i32,
    /// 生成時に置かれる第 3 フィールド（初期 0.0）。
    pub field_10: f32,
    /// 生成時に置かれる参照フィールド（初期なし）。
    pub field_14: Option<u64>,
}

impl Default for LookIkNote {
    fn default() -> Self {
        Self { identity: 0, distance_scale: 0.0, state: 0, field_0c: 0.0, field_08: 0, field_10: 0.0, field_14: None }
    }
}

impl LookIkNote {
    /// 等値比較トレース: 基底同一性シームが真で、距離スケールと状態が
    /// どちらも一致するときだけ真。
    pub fn is_equal(&self, other: &Self, base_equal: &mut dyn FnMut(&Self, &Self) -> bool) -> bool {
        if base_equal(self, other) && self.distance_scale == other.distance_scale && self.state == other.state {
            return true;
        }
        false
    }

    /// 生成トレース: 確保→構築シーム→3 フィールドの初期値と参照なしを置く。
    pub fn create_object(alloc_ok: bool) -> Option<Self> {
        if !alloc_ok {
            return None;
        }
        let mut note = Self::default();
        note.field_0c = 0.0;
        note.field_08 = 2;
        note.field_10 = 0.0;
        note.field_14 = None;
        Some(note)
    }

    /// 読み込みトレース: 基底フィールド読みシーム→裏ストリームへの
    /// 2 フィールド保存シーム（第 1・第 2 の順）。
    pub fn load_binary(&self, base_read: &mut dyn FnMut(), save_field: &mut dyn FnMut(u64)) {
        base_read();
        save_field(self.field_10.to_bits() as u64);
        save_field(self.field_14.unwrap_or(0));
    }

    /// 書き出しトレース: 基底書き出しシーム→2 フィールド保存シーム。
    pub fn save_binary(&self, base_save: &mut dyn FnMut(), save_field: &mut dyn FnMut(u64)) {
        base_save();
        save_field(self.field_10.to_bits() as u64);
        save_field(self.field_14.unwrap_or(0));
    }

    /// ビューア文字列トレース: 基底追記シーム→数値フィールドの書式化→
    /// 状態値で分岐する列挙名文字列（1=開始側、2=停止側、それ以外=既定）。
    pub fn append_viewer_strings(
        &self,
        strings: &mut ViewerStrings,
        base_append: &mut dyn FnMut(&mut ViewerStrings),
        state_names: [&str; 3],
    ) {
        base_append(strings);
        strings.push(format!("m_fField = {}", self.field_10));
        let name = match self.state {
            1 => state_names[0],
            2 => state_names[1],
            _ => state_names[2],
        };
        strings.push(format!("m_eState = {name}"));
    }
}

/// 補間ノートの複製元モデル（終了値とユーザーデータを持つ）。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct InterpNote {
    /// 終了値。
    pub end: f32,
    /// ユーザーデータ参照。
    pub user_data: Option<u64>,
}

impl InterpNote {
    /// 複製トレース: 新規構築→メンバー複写シーム→終了値とユーザーデータを複写。
    pub fn create_clone(&self, copy_members: &mut dyn FnMut(&mut Self)) -> Self {
        let mut clone = Self::default();
        copy_members(&mut clone);
        clone.end = self.end;
        clone.user_data = self.user_data;
        clone
    }
}

/// 視線 IK テキストキーの解析器モデル。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LookIkKeyHandler {
    /// 解析された数値。
    pub value: f32,
    /// 解析されたモード（1=開始、2=停止）。
    pub mode: i32,
}

impl LookIkKeyHandler {
    /// テキストキー解析トレース。
    ///
    /// 基底解析シームの結果を保持しつつ、接頭辞 6 文字が一致する場合のみ
    /// 続きを解釈する: 基底結果が偽か次の文字が空白でなければ即 false。
    /// 空白を 1 つ進め、次の 4 文字を数値として解析シームへ渡し（失敗で
    /// 結果を偽へ）、さらに 4 文字進めて空白があれば開始（5 文字一致で
    /// モード 1）・停止（4 文字一致でモード 2）の判定を行う。
    pub fn parse_key(
        &mut self,
        text: &str,
        base_parse: &mut dyn FnMut() -> bool,
        parse_float: &mut dyn FnMut(&str, &mut f32) -> bool,
    ) -> bool {
        let mut result = base_parse();
        let bytes = text.as_bytes();
        if bytes.len() >= 6 && &bytes[..6] == b"LookIK" {
            let mut pos = 6usize;
            if !result || bytes.get(pos) != Some(&b' ') {
                return false;
            }
            pos += 1;
            let chunk: String = text.chars().skip(pos).take(4).collect();
            if !parse_float(&chunk, &mut self.value) {
                result = false;
            }
            pos += 4;
            if result && bytes.get(pos) == Some(&b' ') {
                pos += 1;
                let rest = &text[pos.min(text.len())..];
                if rest.starts_with("Start") {
                    self.mode = 1;
                }
                if !rest.starts_with("Stop") {
                    return result;
                }
                self.mode = 2;
                return result;
            }
        }
        result
    }
}

/// B スプライン点補間器のモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct BSplinePoint3Interpolator {
    /// 点制御ハンドル（チャンネル 0 のみ）。
    pub point3_control_handle: u32,
    /// 複写対象の追加フィールド 4 件（オフセット 0x1C〜0x28 相当）。
    pub extra_fields: [u32; 4],
    /// 前回サンプリング時刻。
    pub last_time: f32,
    /// 前回サンプリング値。
    pub last_value: Point3,
    /// 開始時刻。
    pub start_time: f32,
    /// 終了時刻。
    pub end_time: f32,
    /// データオフセット。
    pub data_offset: u32,
}

impl Default for BSplinePoint3Interpolator {
    fn default() -> Self {
        Self { point3_control_handle: 0xFFFF, extra_fields: [0; 4], last_time: 0.0, last_value: ZERO_POINT, start_time: 0.0, end_time: 0.0, data_offset: 0 }
    }
}

impl BSplinePoint3Interpolator {
    /// チャンネル値取得トレース: チャンネル 0 以外は 0xFFFF、0 ならハンドル。
    pub fn channel_value(&self, channel: u16) -> u32 {
        if channel != 0 {
            return 0xFFFF;
        }
        self.point3_control_handle
    }

    /// 制御ハンドル設定トレース: チャンネル 0 のときだけ代入する。
    pub fn set_point3_control_handle(&mut self, handle: u32, channel: u16) {
        if channel == 0 {
            self.point3_control_handle = handle;
        }
    }

    /// 引数付き構築トレース: 基底構築シームの後にハンドル引数を置く。
    pub fn new_with_handle(handle: u32) -> Self {
        let mut interp = Self::default();
        interp.point3_control_handle = handle;
        interp
    }

    /// 未知フィールド複写トレース: 基底複写シーム→追加 4 フィールドを順に複写。
    pub fn copy_unknown_fields(&self, dest: &mut Self, base_copy: &mut dyn FnMut(&mut Self)) {
        base_copy(dest);
        dest.extra_fields = self.extra_fields;
        dest.point3_control_handle = self.point3_control_handle;
    }

    /// 複製トレース: 構築（ハンドルは無効値）→基底複写シーム→追加
    /// フィールドとハンドルを複写。
    pub fn create_clone(&self, base_copy: &mut dyn FnMut(&mut Self)) -> Self {
        let mut clone = Self::default();
        base_copy(&mut clone);
        clone.extra_fields = self.extra_fields;
        clone.point3_control_handle = self.point3_control_handle;
        clone
    }

    /// 生成トレース: 確保成功で構築し、ハンドルを無効値 0xFFFF にする。
    pub fn create_object(alloc_ok: bool) -> Option<Self> {
        if alloc_ok { Some(Self::default()) } else { None }
    }

    /// サンプリングトレース。
    ///
    /// 前回時刻と一致すれば前回値を出力して真。ハンドルが無効値でなければ
    /// 正規化時刻でサンプリングシームを呼び 3 成分を取り込む。どちらの
    /// 経路でも最後は前回値と前回時刻を更新して真を返す。
    pub fn sample_bspline(
        &mut self,
        time: f32,
        sample: &mut dyn FnMut(f32, u32, u32) -> [f32; 3],
        output: &mut Point3,
    ) -> bool {
        if self.last_time == time {
            *output = self.last_value;
            return true;
        }
        if self.point3_control_handle != 0xFFFF {
            let t = (time - self.start_time) / (self.end_time - self.start_time);
            self.last_value = sample(t, self.data_offset, self.point3_control_handle);
        }
        *output = self.last_value;
        self.last_time = time;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_start_key() {
        let mut handler = LookIkKeyHandler::default();
        let ok = handler.parse_key("LookIK 1.50 Start", &mut || true, &mut |s, out| { *out = s.trim().parse().unwrap_or(0.0); true });
        assert!(ok);
        assert_eq!(handler.mode, 1);
    }

    #[test]
    fn parse_stop_key() {
        let mut handler = LookIkKeyHandler::default();
        let ok = handler.parse_key("LookIK 0.25 Stop", &mut || true, &mut |s, out| { *out = s.trim().parse().unwrap_or(0.0); true });
        assert!(ok);
        assert_eq!(handler.mode, 2);
    }

    #[test]
    fn parse_rejects_missing_space() {
        let mut handler = LookIkKeyHandler::default();
        let ok = handler.parse_key("LookIK1.50 Start", &mut || true, &mut |_, _| true);
        assert!(!ok);
    }

    #[test]
    fn parse_unrelated_text_keeps_base_result() {
        let mut handler = LookIkKeyHandler::default();
        assert!(handler.parse_key("Other", &mut || true, &mut |_, _| true));
        assert_eq!(handler.mode, 0);
    }

    #[test]
    fn channel_value_only_channel_zero() {
        let mut interp = BSplinePoint3Interpolator::default();
        interp.point3_control_handle = 42;
        assert_eq!(interp.channel_value(0), 42);
        assert_eq!(interp.channel_value(1), 0xFFFF);
        interp.set_point3_control_handle(7, 1);
        assert_eq!(interp.point3_control_handle, 42);
        interp.set_point3_control_handle(7, 0);
        assert_eq!(interp.point3_control_handle, 7);
    }

    #[test]
    fn sample_caches_last_time() {
        let mut interp = BSplinePoint3Interpolator::default();
        interp.point3_control_handle = 3;
        interp.start_time = 0.0;
        interp.end_time = 2.0;
        let mut calls = 0;
        let mut out = ZERO_POINT;
        assert!(interp.sample_bspline(1.0, &mut |t, _, _| { calls += 1; [t, t * 2.0, t * 3.0] }, &mut out));
        assert_eq!(out, [0.5, 1.0, 1.5]);
        assert!(interp.sample_bspline(1.0, &mut |_, _, _| { calls += 1; [9.0; 3] }, &mut out));
        assert_eq!(calls, 1);
        assert_eq!(out, [0.5, 1.0, 1.5]);
    }
}
