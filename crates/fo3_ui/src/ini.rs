//! INI 設定の完全再現: パーサ、原典が読む設定の登録簿、既定値、
//! そして移植側が実際に honoured する部分集合。
//!
//! 原典は `GetPrivateProfileIntA` / `GetPrivateProfileStringA`
//! (KERNEL32) で Fallout.ini / FalloutPrefs.ini を読み、
//! `WritePrivateProfileStringA` で書き戻す。セクション名・キー名は
//! 大文字小文字を区別しない。値が無いキーは呼び出し側の既定値が使われる。
//!
//! 登録簿 ([`crate::ini_registry::INI_REGISTRY`]) は exe 文字列から
//! 抽出した (section, key) の集合、既定値表
//! ([`crate::ini_registry::INI_DEFAULTS`]) はインストールディレクトリの
//! 実 Fallout_default.ini から生成した。

use crate::gamepad::PadSource;
use crate::hacking::HackingSkillGate;
use crate::ini_registry::{INI_DEFAULTS, INI_REGISTRY};

/// パース済み INI 文書。原典の GetPrivateProfile* と同じく
/// セクション/キーは大文字小文字を区別せず、重複キーは最初の一致が勝つ。
#[derive(Clone, Debug, Default)]
pub struct IniDocument {
    /// (section_lower, key_lower, value) を出現順に保持する。
    entries: Vec<(String, String, String)>,
    /// 出現順のセクション名 (元のケース)。
    sections: Vec<String>,
}

impl IniDocument {
    /// バイト列からパースする (実ファイルは cp1252 系。損失あり変換で読む)。
    pub fn parse(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        Self::parse_str(&text)
    }

    /// 文字列からパースする。
    pub fn parse_str(text: &str) -> Self {
        let mut doc = IniDocument::default();
        let mut current = String::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') {
                if let Some(end) = line.find(']') {
                    current = line[1..end].trim().to_string();
                    if !doc
                        .sections
                        .iter()
                        .any(|s| s.eq_ignore_ascii_case(&current))
                    {
                        doc.sections.push(current.clone());
                    }
                    continue;
                }
            }
            if let Some(eq) = line.find('=') {
                let key = line[..eq].trim().to_string();
                let value = line[eq + 1..].trim().to_string();
                doc.entries.push((
                    current.to_ascii_lowercase(),
                    key.to_ascii_lowercase(),
                    value,
                ));
            }
        }
        doc
    }

    /// セクション一覧 (出現順、元のケース)。
    pub fn sections(&self) -> &[String] {
        &self.sections
    }

    /// キーの総数 (重複を含む)。
    pub fn key_count(&self) -> usize {
        self.entries.len()
    }

    /// 文字列値を取得する (最初の一致)。
    pub fn get_string(&self, section: &str, key: &str) -> Option<&str> {
        let (s, k) = (section.to_ascii_lowercase(), key.to_ascii_lowercase());
        self.entries
            .iter()
            .find(|(es, ek, _)| *es == s && *ek == k)
            .map(|(_, _, v)| v.as_str())
    }

    /// 整数値を取得する。原典 GetPrivateProfileIntA と同じく、
    /// 先行する整数として読めなければ既定値。
    pub fn get_i32(&self, section: &str, key: &str, default: i32) -> i32 {
        match self.get_string(section, key) {
            Some(v) => parse_int_prefix(v).unwrap_or(default),
            None => default,
        }
    }

    /// 浮動小数値を取得する。
    pub fn get_f32(&self, section: &str, key: &str, default: f32) -> f32 {
        match self.get_string(section, key) {
            Some(v) => v.trim().parse::<f32>().unwrap_or(default),
            None => default,
        }
    }

    /// 真偽値を取得する (INI の慣例として 0/1)。
    pub fn get_bool(&self, section: &str, key: &str, default: bool) -> bool {
        match self.get_string(section, key) {
            Some(v) => match parse_int_prefix(v) {
                Some(n) => n != 0,
                None => default,
            },
            None => default,
        }
    }

    /// その (section, key) が文書内に存在するか。
    pub fn has(&self, section: &str, key: &str) -> bool {
        self.get_string(section, key).is_some()
    }
}

/// GetPrivateProfileIntA 風の先行整数パース (符号 + 数字の接頭辞)。
fn parse_int_prefix(v: &str) -> Option<i32> {
    let v = v.trim();
    let mut end = 0;
    let bytes = v.as_bytes();
    if end < bytes.len() && (bytes[end] == b'-' || bytes[end] == b'+') {
        end += 1;
    }
    let digits_start = end;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end == digits_start {
        return None;
    }
    v[..end].parse::<i32>().ok()
}

/// 原典バイナリが参照する設定か (登録簿との照合)。
pub fn referenced_by_binary(section: &str, key: &str) -> bool {
    INI_REGISTRY
        .iter()
        .any(|(s, k)| s.eq_ignore_ascii_case(section) && k.eq_ignore_ascii_case(key))
}

/// Fallout_default.ini の既定値 (登録簿の既定値表から)。
pub fn default_value(section: &str, key: &str) -> Option<&'static str> {
    INI_DEFAULTS
        .iter()
        .find(|(s, k, _)| s.eq_ignore_ascii_case(section) && k.eq_ignore_ascii_case(key))
        .map(|(_, _, v)| *v)
}

/// 登録簿の件数 (原典が参照する (section, key) の数)。
pub fn registry_len() -> usize {
    INI_REGISTRY.len()
}

/// 既定値表の件数。
pub fn defaults_len() -> usize {
    INI_DEFAULTS.len()
}

/// 文書内のキーのうち原典が参照するものの数 (センサス用)。
pub fn count_referenced(doc: &IniDocument) -> usize {
    doc.entries
        .iter()
        .filter(|(s, k, _)| referenced_by_binary(s, k))
        .count()
}

// ---------------------------------------------------------------------------
// honoured する部分集合 (移植側が実際に消費する設定)
// ---------------------------------------------------------------------------

/// [Hacking] のティア最低スキルを読む。実在 INI に節が無ければ全て 0
/// (原典の .bss 初期値のまま) になる。
pub fn hacking_skill_gate(doc: &IniDocument) -> HackingSkillGate {
    const NAMES: [&str; 5] = [
        "fHackingMinSkillVeryEasy",
        "fHackingMinSkillEasy",
        "fHackingMinSkillAverage",
        "fHackingMinSkillHard",
        "fHackingMinSkillVeryHard",
    ];
    let mut gate = HackingSkillGate::default();
    for (i, name) in NAMES.iter().enumerate() {
        gate.min_skill[i] = doc.get_f32("Hacking", name, 0.0);
    }
    gate
}

/// [Controls] の 1 つのバインディング。
/// 実ファイルの値は 8 桁の 16 進文字列で、バイト列は
/// `[00][DIK コード][マウスボタン | FF][パッドコード | FF]`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlBinding {
    /// アクション名 (INI のキー名)。
    pub action: String,
    /// キーボード (DirectInput DIK コード)。FF なら無し。
    pub dik: Option<u8>,
    /// マウスボタン番号。FF なら無し。
    pub mouse: Option<u8>,
    /// パッドのコントロールコード。FF なら無し。
    pub pad: Option<PadSource>,
    /// パッドの生コード (未知コードの保持用)。
    pub pad_code: Option<u8>,
}

/// バインディング値を解読する。形式が違う場合は None。
pub fn decode_binding(action: &str, value: &str) -> Option<ControlBinding> {
    let v = value.trim();
    if v.len() != 8 || !v.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&v[i * 2..i * 2 + 2], 16).ok();
    let dik = byte(1).filter(|&b| b != 0xFF);
    let mouse = byte(2).filter(|&b| b != 0xFF);
    let pad_code = byte(3).filter(|&b| b != 0xFF);
    Some(ControlBinding {
        action: action.to_string(),
        dik,
        mouse,
        pad: pad_code.map(PadSource::from_code),
        pad_code,
    })
}

/// FalloutPrefs.ini [Controls] の全バインディングを読む。
/// 値が 8 桁 16 進でないキー (感度などの数値設定) は対象外。
pub fn controls_bindings(doc: &IniDocument) -> Vec<ControlBinding> {
    let mut out = Vec::new();
    for (section, key, value) in &doc.entries {
        if section != "controls" {
            continue;
        }
        // キー名は元のケースが失われているため、登録簿ではなく
        // そのまま (小文字化済み) の名前で返す。
        if let Some(b) = decode_binding(key, value) {
            out.push(b);
        }
    }
    out
}

/// パッド設定 ([Controls] の Xenon 系)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadPreferences {
    /// bGamePadRumble (振動の有効/無効)。
    pub rumble: bool,
    /// bInvertYValues (視点 Y 反転)。
    pub invert_y: bool,
    /// fXenonVertLookSpeed。
    pub vert_look_speed: f32,
    /// fXenonHorizLookSpeed。
    pub horiz_look_speed: f32,
}

impl Default for PadPreferences {
    fn default() -> Self {
        Self {
            rumble: true,
            invert_y: false,
            vert_look_speed: 1200.0,
            horiz_look_speed: 1500.0,
        }
    }
}

/// FalloutPrefs.ini からパッド設定を読む (既定値はオーナーの実ファイル実測)。
pub fn pad_preferences(doc: &IniDocument) -> PadPreferences {
    let d = PadPreferences::default();
    PadPreferences {
        rumble: doc.get_bool("Controls", "bGamePadRumble", d.rumble),
        invert_y: doc.get_bool("Controls", "bInvertYValues", d.invert_y),
        vert_look_speed: doc.get_f32("Controls", "fXenonVertLookSpeed", d.vert_look_speed),
        horiz_look_speed: doc.get_f32("Controls", "fXenonHorizLookSpeed", d.horiz_look_speed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
[Display]
iSize W=1280
fDefaultFOV=75.0000
[Controls]
Forward=0011FF13
Jump=0039FF0D
Use=00FF0011
fMouseSensitivity=0.0018
bGamePadRumble=1
[General]
bLoadDebugInformation=1
";

    #[test]
    fn parse_and_lookup_case_insensitive() {
        let doc = IniDocument::parse_str(SAMPLE);
        assert_eq!(doc.get_string("display", "isize w"), Some("1280"));
        assert_eq!(doc.get_i32("Display", "iSize W", 0), 1280);
        assert_eq!(doc.get_f32("Display", "fDefaultFOV", 0.0), 75.0);
        assert!(doc.get_bool("General", "bLoadDebugInformation", false));
        assert_eq!(doc.key_count(), 8);
    }

    #[test]
    fn binding_decode_matches_owner_prefs_format() {
        let doc = IniDocument::parse_str(SAMPLE);
        let bindings = controls_bindings(&doc);
        assert_eq!(bindings.len(), 3);
        let fwd = bindings.iter().find(|b| b.action == "forward").unwrap();
        assert_eq!(fwd.dik, Some(0x11));
        assert_eq!(fwd.mouse, None);
        assert_eq!(fwd.pad, Some(PadSource::LeftStickUp));
        let use_b = bindings.iter().find(|b| b.action == "use").unwrap();
        assert_eq!(use_b.dik, None);
        assert_eq!(use_b.mouse, Some(0));
        assert_eq!(use_b.pad, Some(PadSource::RightTrigger));
    }

    #[test]
    fn registry_and_defaults_are_populated() {
        assert!(registry_len() > 1000, "registry: {}", registry_len());
        assert!(defaults_len() > 700, "defaults: {}", defaults_len());
        assert!(referenced_by_binary("Display", "fDefaultFOV"));
        assert_eq!(default_value("Display", "fDefaultFOV"), Some("75.0000"));
    }

    #[test]
    fn hacking_gate_defaults_to_zero() {
        let doc = IniDocument::parse_str(SAMPLE);
        let gate = hacking_skill_gate(&doc);
        assert_eq!(gate.min_skill, [0.0; 5]);
        assert!(gate.allows(0.0, 4));
    }
}
