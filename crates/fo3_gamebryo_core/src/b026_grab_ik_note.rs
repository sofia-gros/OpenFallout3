//! B026 ドラフト: 腕の掴み IK ノート (テキストキー解析・複製・
//! ストリーム読み書き・ビューア文字列) の関数群。
//!
//! フィールドは元レイアウトのオフセット順 (0x10 / 0x14 / 0x18) に
//! 対応させる。基底クラスの処理やストリーム実体は名前つきシーム
//! (クロージャ) とする。

/// 掴み IK ノート。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GrabIkNote {
    /// 第 1 値 (生成時 0.0)。
    pub first_value: f32,
    /// フラグ (生成時 1)。
    pub flags: u32,
    /// 第 2 値 (生成時 0.0)。
    pub second_value: f32,
    /// オフセット 0x10: 腕の左右 (右なら 1、左なら 0)。
    pub arm_side: u32,
    /// オフセット 0x14: ゲイン。
    pub gain: f32,
    /// オフセット 0x18: 状態区分 (1 / 2 など)。
    pub state_kind: u32,
}

/// テキストキー照合に使う固定文字列群 (バイナリ側文字列の差し込み点)。
#[derive(Debug, Clone, Copy)]
pub struct NoteKeyStrings {
    /// 先頭 6 文字で照合する接頭辞。
    pub prefix: &'static str,
    /// 5 文字で照合し一致すれば state_kind = 1 になる文字列。
    pub kind_one: &'static str,
    /// 4 文字で照合し一致すれば state_kind = 2 になる文字列。
    pub kind_two: &'static str,
}

impl GrabIkNote {
    /// 生成: 基底構築シームを呼び、第 1 値 0・フラグ 1・第 2 値 0 で
    /// 初期化する (末尾パディングは 0)。
    pub fn create(mut construct_base: impl FnMut(&mut GrabIkNote)) -> GrabIkNote {
        let mut note = GrabIkNote::default();
        construct_base(&mut note);
        note.first_value = 0.0;
        note.flags = 1;
        note.second_value = 0.0;
        note
    }

    /// 等価判定: 基底照合シームが真で、0x10 / 0x14 / 0x18 の 3 フィールドが
    /// 相手の同オフセットと一致する場合のみ真。
    pub fn equals(&self, other: &GrabIkNote, base_matches: bool) -> bool {
        base_matches
            && self.arm_side == other.arm_side
            && self.gain == other.gain
            && self.state_kind == other.state_kind
    }

    /// 複製: 新規生成し、基底メンバ複製シームを呼んだ後に
    /// 0x10 / 0x14 / 0x18 をコピーする。
    pub fn clone_note(
        &self,
        mut construct_base: impl FnMut(&mut GrabIkNote),
        mut copy_base_members: impl FnMut(&GrabIkNote, &mut GrabIkNote),
    ) -> GrabIkNote {
        let mut node = GrabIkNote::create(&mut construct_base);
        copy_base_members(self, &mut node);
        node.arm_side = self.arm_side;
        node.gain = self.gain;
        node.state_kind = self.state_kind;
        node
    }

    /// テキストキーを解析する。
    ///
    /// 順序: 基底解析シームの結果を初期値とし、キーのテキストが接頭辞
    /// (6 文字) と一致しなければ失敗で戻る。一致したら 6 文字進め、
    /// 「空白 + R/L」なら arm_side を (R なら 1) 設定して成功にし、
    /// さらに 2 文字進める。成功かつ空白なら 1 文字進め、先頭 4 文字を
    /// ゲイン文字列として数値変換シームで gain へ変換する (失敗なら
    /// 全体も失敗)。4 文字進め、成功かつ空白なら 1 文字進め、
    /// kind_one (5 文字) 一致で state_kind = 1、kind_two (4 文字)
    /// 一致で state_kind = 2 を設定する。
    pub fn parse_text_key(
        &mut self,
        text: &str,
        strings: &NoteKeyStrings,
        base_result: bool,
        mut parse_gain: impl FnMut(&str) -> Option<f32>,
    ) -> bool {
        let mut result = base_result;
        let bytes = text.as_bytes();
        if !text.starts_with(strings.prefix) {
            return false;
        }
        let mut pos = 6usize;
        if bytes.get(pos) == Some(&b' ') && matches!(bytes.get(pos + 1), Some(b'R') | Some(b'L')) {
            self.arm_side = if bytes[pos + 1] == b'R' { 1 } else { 0 };
            result = true;
        }
        pos += 2;
        if result && bytes.get(pos) == Some(&b' ') {
            pos += 1;
            let gain_text = &text[pos..pos + 4.min(text.len() - pos)];
            match parse_gain(gain_text) {
                Some(gain) => self.gain = gain,
                None => result = false,
            }
            pos += 4;
            if result && bytes.get(pos) == Some(&b' ') {
                pos += 1;
                let rest = &text[pos..];
                if rest.starts_with(strings.kind_one) {
                    self.state_kind = 1;
                }
                if rest.starts_with(strings.kind_two) {
                    self.state_kind = 2;
                }
            }
        } else if result {
            // 空白でなければ解析は失敗扱い (トレースの else 分岐)。
            result = false;
        }
        result
    }

    /// バイナリ読み込み: 基底フィールド読み込みシームの後、
    /// 0x10 / 0x14 / 0x18 の順に読み込む。
    pub fn load_from_stream(
        &mut self,
        mut read_base_fields: impl FnMut(),
        mut read_field: impl FnMut(&str) -> u32,
        mut read_gain: impl FnMut() -> f32,
    ) {
        read_base_fields();
        self.arm_side = read_field("arm_side");
        self.gain = read_gain();
        self.state_kind = read_field("state_kind");
    }

    /// ストリーム読み込み: 基底読み込みシームの後、ファイルの書き込み
    /// カウンタへ各フィールドの読み込みバイト数を 0x10 / 0x14 / 0x18 の
    /// 順に加算する。戻り値は加算された総バイト数。
    pub fn read_from_stream(
        &mut self,
        written_counter: &mut u64,
        mut read_base: impl FnMut(),
        mut read_part: impl FnMut(&str) -> u64,
    ) -> u64 {
        read_base();
        let mut total = 0u64;
        for name in ["arm_side", "gain", "state_kind"] {
            let n = read_part(name);
            *written_counter += n;
            total += n;
        }
        total
    }

    /// ビューア文字列を組み立てる: 基底文字列シームの後、腕 (Left /
    /// Right / 空)、ゲイン、状態 (Start / Stop / None) の順に追加する。
    pub fn viewer_strings(&self, arm: u32, animation_state: u32, mut add: impl FnMut(String)) {
        match arm {
            0 => add("Arm: Left".to_string()),
            1 => add("Arm: Right".to_string()),
            _ => add("Arm: ".to_string()),
        }
        add(format!("Gain: {}", self.gain));
        match animation_state {
            1 => add("State: Start".to_string()),
            2 => add("State: Stop".to_string()),
            _ => add("State: None".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STRINGS: NoteKeyStrings = NoteKeyStrings {
        prefix: "GRABIK",
        kind_one: "KIND1",
        kind_two: "KND2",
    };

    #[test]
    fn create_sets_flag_defaults() {
        let note = GrabIkNote::create(|_| {});
        assert_eq!(note.first_value, 0.0);
        assert_eq!(note.flags, 1);
        assert_eq!(note.second_value, 0.0);
    }

    #[test]
    fn parse_full_key() {
        let mut note = GrabIkNote::default();
        // "GRABIK" + " R" + " " + "1.5x"(先頭4文字を変換) + " " + "KIND1"
        let ok = note.parse_text_key("GRABIK R 1.5x KIND1", &STRINGS, false, |s| {
            assert_eq!(s, "1.5x");
            s[..3].parse::<f32>().ok()
        });
        assert!(ok);
        assert_eq!(note.arm_side, 1);
        assert_eq!(note.gain, 1.5);
        assert_eq!(note.state_kind, 1);
    }

    #[test]
    fn parse_rejects_wrong_prefix() {
        let mut note = GrabIkNote::default();
        let ok = note.parse_text_key("XXXXXX R 1.5x KIND1", &STRINGS, true, |_| Some(0.0));
        assert!(!ok);
    }

    #[test]
    fn parse_left_arm_and_kind_two() {
        let mut note = GrabIkNote::default();
        let ok = note.parse_text_key("GRABIK L 2.0y KND2", &STRINGS, false, |s| {
            s[..3].parse::<f32>().ok()
        });
        assert!(ok);
        assert_eq!(note.arm_side, 0);
        assert_eq!(note.state_kind, 2);
    }

    #[test]
    fn equals_compares_three_fields() {
        let a = GrabIkNote { arm_side: 1, gain: 2.0, state_kind: 1, ..Default::default() };
        let b = GrabIkNote { arm_side: 1, gain: 2.0, state_kind: 1, ..Default::default() };
        let c = GrabIkNote { arm_side: 1, gain: 2.5, state_kind: 1, ..Default::default() };
        assert!(a.equals(&b, true));
        assert!(!a.equals(&b, false));
        assert!(!a.equals(&c, true));
    }

    #[test]
    fn viewer_strings_order() {
        let note = GrabIkNote { gain: 0.5, ..Default::default() };
        let mut out = Vec::new();
        note.viewer_strings(1, 2, |s| out.push(s));
        assert_eq!(out, vec!["Arm: Right", "Gain: 0.5", "State: Stop"]);
    }
}
