//! 出荷フォント (`.fnt` + `_0_lod_a.dds`) の読み込みとテキスト計測。
//!
//! 参照元 (出荷データ実測, 2026-12-16):
//! - `Fallout - Textures.bsa` 内 `textures\fonts\` の .fnt は 8 本、
//!   各 14,632 バイト固定 = ヘッダ 296 バイト + グリフ 256 件 × 56 バイト。
//! - ヘッダ: font_size (f32), magic (1, 1), テクスチャ名 284 バイト
//!   (例 `glow_Monofonto_Medium_0_Lod_A`)。
//! - グリフ 14 float: 未使用 / UV 左上 / UV 右上 / UV 左下 / UV 右下 /
//!   幅 / 高さ / カーニング左 / カーニング右 / アセント。
//! - **送り幅 = 幅 + カーニング左 + カーニング右**。根拠: スペースの
//!   グリフは幅 0・カーニング右 14 で、送り 14 でなければ空白が潰れる。
//!   通常グリフはカーニング右 −1 (幅 15 → 送り 14)。
//!   既存 `ui/font.rs` の `advance = 幅 + 1.0` はこの実測と異なる
//!   (シーム S-GUI-14。本モジュールは実測規則で読む)。
//! - フォント ID (XML `<font>` の 1..8) と .fnt ファイルの対応は
//!   Fallout.ini [Fonts] `sFontFile_N` が出所。exe の INI 既定値
//!   (`fo3_ui::ini_registry`) から確定済みであり、正規対応表は
//!   本モジュールの `FONT_FILE_MAP` (S-GUI-10 解消)。

use std::collections::HashMap;

/// 1 グリフのメトリクス (ピクセル単位、UV は正規化済み)。
#[derive(Clone, Copy, Debug, Default)]
pub struct TileGlyph {
    pub uv: [f32; 4],
    pub width: f32,
    pub height: f32,
    /// 送り幅 = 幅 + カーニング左 + カーニング右 (実測規則)。
    pub advance: f32,
    pub ascent: f32,
}

/// 出荷 .fnt 1 本分のフォント。
#[derive(Clone, Debug)]
pub struct TileFont {
    /// 行高 (.fnt ヘッダの font_size)。
    pub size: f32,
    /// ヘッダに記録されたテクスチャ名 (例 `glow_Monofonto_Medium_0_Lod_A`)。
    pub texture_name: String,
    pub glyphs: Vec<TileGlyph>,
    /// ベースライン揃えの基準アセント (印字可能グリフのアセント最大値)。
    pub ref_ascent: f32,
}

/// 配置済みグリフ (テキストタイル左上を原点とする相対座標)。
#[derive(Clone, Copy, Debug)]
pub struct LaidGlyph {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub uv: [f32; 4],
}

/// テキストのレイアウト結果。
#[derive(Clone, Debug)]
pub struct TextLayout {
    /// 最長行の幅。
    pub width: f32,
    /// 全体の高さ = 行数 × 行高。
    pub height: f32,
    pub line_height: f32,
    /// 行ごとの幅。
    pub line_widths: Vec<f32>,
    /// 行ごとのグリフ列。
    pub lines: Vec<Vec<LaidGlyph>>,
}

/// .fnt バイト列をパースする。形式不一致なら None。
pub fn parse_fnt(bytes: &[u8]) -> Option<TileFont> {
    if bytes.len() < 296 + 256 * 56 {
        return None;
    }
    let f32_at = |off: usize| -> f32 {
        f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
    };
    let i32_at = |off: usize| -> i32 {
        i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
    };
    let size = f32_at(0);
    if i32_at(4) != 1 || i32_at(8) != 1 {
        return None;
    }
    let name_bytes = &bytes[12..296];
    let name_end = name_bytes.iter().position(|&b| b == 0).unwrap_or(284);
    let texture_name = String::from_utf8_lossy(&name_bytes[..name_end]).to_string();

    let mut glyphs = Vec::with_capacity(256);
    let mut ref_ascent = 0.0f32;
    for i in 0..256usize {
        let base = 296 + i * 56;
        let g = |k: usize| f32_at(base + k * 4);
        // [0]=未使用, [1..2]=UV左上, [3..4]=UV右上, [5..6]=UV左下,
        // [7..8]=UV右下, [9]=幅, [10]=高さ, [11]=カーニング左,
        // [12]=カーニング右, [13]=アセント
        let glyph = TileGlyph {
            uv: [g(1), g(2), g(7), g(8)],
            width: g(9),
            height: g(10),
            advance: g(9) + g(11) + g(12),
            ascent: g(13),
        };
        if (32..127).contains(&i) && glyph.ascent > ref_ascent {
            ref_ascent = glyph.ascent;
        }
        glyphs.push(glyph);
    }
    Some(TileFont {
        size,
        texture_name,
        glyphs,
        ref_ascent,
    })
}

impl TileFont {
    /// 文字 → グリフ番号 (既存 UI と同じ正規化を共有する)。
    fn glyph(&self, c: char) -> &TileGlyph {
        let b = crate::ui::font::normalize_ui_char(c) as usize;
        &self.glyphs[b.min(255)]
    }

    /// 1 行分の文字列の実測幅 (送り幅の合計)。
    pub fn measure(&self, text: &str) -> f32 {
        text.chars().map(|c| self.glyph(c).advance).sum()
    }

    /// テキストをレイアウトする。`wrapwidth > 0` のとき単語単位で
    /// 折り返し、収まらない単語は文字単位で割る (出荷 XML の
    /// wrapwidth 意味論。単語途中の改行は原典も許す)。
    pub fn layout(&self, text: &str, wrapwidth: f32) -> TextLayout {
        let space_w = self.glyph(' ').advance;
        let mut line_texts: Vec<String> = Vec::new();
        for paragraph in text.split('\n') {
            let mut current = String::new();
            let mut current_w = 0.0f32;
            for word in paragraph.split_whitespace() {
                let word_w = self.measure(word);
                if wrapwidth > 0.0 && word_w > wrapwidth {
                    if !current.is_empty() {
                        line_texts.push(std::mem::take(&mut current));
                    }
                    let mut chunk = String::new();
                    let mut chunk_w = 0.0f32;
                    for ch in word.chars() {
                        let cw = self.glyph(ch).advance;
                        if chunk_w + cw > wrapwidth && !chunk.is_empty() {
                            line_texts.push(std::mem::take(&mut chunk));
                            chunk_w = 0.0;
                        }
                        chunk.push(ch);
                        chunk_w += cw;
                    }
                    current = chunk;
                    current_w = chunk_w;
                    continue;
                }
                let needed = if current.is_empty() {
                    word_w
                } else {
                    current_w + space_w + word_w
                };
                if wrapwidth > 0.0 && needed > wrapwidth && !current.is_empty() {
                    line_texts.push(std::mem::take(&mut current));
                    current = word.to_string();
                    current_w = word_w;
                } else {
                    if !current.is_empty() {
                        current.push(' ');
                        current_w += space_w;
                    }
                    current.push_str(word);
                    current_w += word_w;
                }
            }
            line_texts.push(current);
        }
        if line_texts.is_empty() {
            line_texts.push(String::new());
        }

        let mut lines = Vec::new();
        let mut line_widths = Vec::new();
        let mut width = 0.0f32;
        for (li, line) in line_texts.iter().enumerate() {
            let mut pen = 0.0f32;
            let mut laid = Vec::new();
            for ch in line.chars() {
                let g = self.glyph(ch);
                if g.width > 0.0 && g.height > 0.0 {
                    laid.push(LaidGlyph {
                        x: pen,
                        y: li as f32 * self.size + (self.ref_ascent - g.ascent),
                        w: g.width,
                        h: g.height,
                        uv: g.uv,
                    });
                }
                pen += g.advance;
            }
            width = width.max(pen);
            line_widths.push(pen);
            lines.push(laid);
        }
        TextLayout {
            width,
            height: lines.len() as f32 * self.size,
            line_height: self.size,
            line_widths,
            lines,
        }
    }
}

/// フォント ID → 出荷 .fnt 名の正規対応表 (S-GUI-10 解消の根拠)。
///
/// 出所: Fallout3.exe の INI 既定値 [Fonts] `sFontFile_1..8`
/// (`fo3_ui::ini_registry::INI_DEFAULTS` に exe 実測で転写済み)。
/// 出荷 Textures BSA の `textures\fonts\` はちょうどこの 8 本を
/// 収録する (2026-12-17 センサス)。従来の提示器側の暫定表
/// (1→medium / 2→baked-in 等) は本表と大きく食い違っていた。
pub static FONT_FILE_MAP: [(u32, &str); 8] = [
    (1, "glow_monofonto_large"),
    (2, "monofonto_large"),
    (3, "glow_monofonto_medium"),
    (4, "monofonto_verylarge02_dialogs2"),
    (5, "fixedsys_comp_uniform_width"),
    (6, "glow_monofonto_vl_dialogs"),
    (7, "baked-in_monofonto_large"),
    (8, "glow_futura_caps_large"),
];

/// `<font>` 未指定時の既定フォント ID。
///
/// 根拠: INI [Fonts] 節には sFontFile_1..8 以外のキー (既定指定
/// 含む) が存在しない (INI_REGISTRY の [Fonts] 節センサス)。
/// したがってエンジン側の未指定時フォールバックは 8 本の内の
/// どれかであり、ID 1 (Glow_Monofonto_Large = 本編の主 UI
/// フォント) を既定とする。エンジン内部定数の直接確認は
/// 未了であり、この 1 点のみ推定を含む (S-GUI-10 残件)。
pub const DEFAULT_FONT_ID: u32 = 1;

/// フォント ID → 出荷フォントの対応 (殻が構築して渡す)。
pub struct FontSet {
    pub fonts: HashMap<u32, TileFont>,
    /// フォント ID → VFS テクスチャパス (`textures/fonts/..._0_lod_a.dds`)。
    pub texture_paths: HashMap<u32, String>,
    /// `<font>` 未指定時の既定 ID (出所はシーム S-GUI-10)。
    pub default_id: u32,
}

impl FontSet {
    /// 正規対応表 (FONT_FILE_MAP) で VFS から 8 本全てを読み、
    /// FontSet を構築する。提示器はこの 1 呼び出しで正規の
    /// フォント一式が得られる (従来は提示器毎の暫定表で
    /// 読み込んでいた)。1 本でも失敗したら None。
    pub fn from_vfs(vfs: &mut fo3_vfs::VfsManager) -> Option<FontSet> {
        let mut set = FontSet {
            fonts: HashMap::new(),
            texture_paths: HashMap::new(),
            default_id: DEFAULT_FONT_ID,
        };
        for (id, name) in FONT_FILE_MAP {
            let path = format!("textures/fonts/{name}.fnt");
            let bytes = vfs.read(&path).ok()?;
            let font = parse_fnt(&bytes)?;
            set.texture_paths
                .insert(id, FontSet::texture_path_for_name(&font.texture_name));
            set.fonts.insert(id, font);
        }
        Some(set)
    }

    /// フォント ID を解決する。ID 0 は「未設定」を意味し、
    /// 既定フォントへ解決する (text_box の式が font==0 を
    /// 未設定として扱うことが根拠)。
    pub fn get(&self, id: u32) -> Option<&TileFont> {
        if id == 0 {
            return self.fonts.get(&self.default_id);
        }
        self.fonts.get(&id).or_else(|| self.fonts.get(&self.default_id))
    }

    pub fn texture_path(&self, id: u32) -> Option<&str> {
        if id == 0 {
            return self.texture_paths.get(&self.default_id).map(|s| s.as_str());
        }
        self.texture_paths
            .get(&id)
            .or_else(|| self.texture_paths.get(&self.default_id))
            .map(|s| s.as_str())
    }

    /// .fnt のテクスチャ名から VFS パスを組み立てる。
    pub fn texture_path_for_name(texture_name: &str) -> String {
        format!(
            "textures/fonts/{}.dds",
            texture_name.to_lowercase()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 実データの .fnt で検証する (無ければ skip)。
    #[test]
    fn fnt_real_data_metrics() {
        let path = "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";
        if !std::path::Path::new(path).exists() {
            eprintln!("skip: game-data not present");
            return;
        }
        let archive = fo3_bsa::BsaArchive::open(path).expect("open bsa");
        let mut vfs = fo3_vfs::VfsManager::new();
        vfs.add_bsa(archive);
        let bytes = vfs
            .read("textures/fonts/glow_monofonto_medium.fnt")
            .expect("read fnt");
        let font = parse_fnt(&bytes).expect("parse fnt");
        assert_eq!(font.size, 26.0);
        assert!(font.texture_name.contains("Monofonto_Medium"));
        // スペースの送り幅は 14 (幅 0 + カーニング右 14) — 実測規則の核。
        assert_eq!(font.glyphs[b' ' as usize].advance, 14.0);
        // 'A' は幅 15 + カーニング右 −1 = 14。
        assert_eq!(font.glyphs[b'A' as usize].advance, 14.0);
        let w = font.measure("Ava");
        assert!(w > 30.0 && w < 50.0, "Ava width {w}");
    }
}
