//! B028 ドラフト: 永続ソーステクスチャのレンダラデータ (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。

/// テクスチャレンダラデータのモデル。
#[derive(Clone, Debug, Default)]
pub struct PersistentTextureData {
    /// ピクセル本体 (None は未確保)。
    pub pixels: Option<Vec<u8>>,
    /// レベルごとの幅。
    pub widths: Vec<u32>,
    /// レベルごとの高さ。
    pub heights: Vec<u32>,
    /// レベルごとのオフセット (末尾に合計 1 要素追加)。
    pub offsets: Vec<u32>,
    /// ミップマップレベル数。
    pub mipmap_levels: u32,
    /// ピクセルストライド。
    pub pixel_stride: u32,
    /// ピクセルデータ総量。
    pub pixel_data_size: u32,
    /// 面数。
    pub faces: u32,
    /// パレット形式。
    pub palette_format: i32,
    /// パレット参照トークン。
    pub palette: Option<u32>,
    /// パレットの参照カウント。
    pub palette_ref_count: i32,
    /// ピクセル形式トークン。
    pub pixel_format: u32,
    /// パレットサイズ。
    pub palette_size: u32,
    /// パレットエントリ数。
    pub palette_entry_count: u32,
    /// パレットデータ。
    pub palette_data: Option<Vec<u8>>,
}

impl PersistentTextureData {
    /// ミップマップ確保: ストライドは (bytes + 3) & ~3、総量は faces * stride。
    /// バッファ長は総量 + levels * 12 + 4。幅配列は総量の位置、高さ配列は
    /// その levels 要素先、オフセット配列はさらに levels 要素先 (u32 単位)。
    pub fn allocate_mipmap(&mut self, levels: u32, faces: u32, bytes: u32) -> (usize, usize, usize, usize) {
        let stride = (bytes + 3) & !3u32;
        let total = faces * stride;
        let buffer_len = (total + levels * 12 + 4) as usize;
        self.pixels = Some(vec![0u8; buffer_len]);
        let width_at = total as usize;
        let height_at = width_at + (levels as usize) * 4;
        let offset_at = height_at + (levels as usize) * 4;
        (buffer_len, width_at, height_at, offset_at)
    }

    /// ピクセルデータ解放: 確保済みなら解放し、オフセット、高さ、幅、
    /// ピクセルの順に null 化する。
    pub fn free_pixel_data(&mut self, events: &mut Vec<String>) {
        if self.pixels.is_some() {
            events.push("free_pixels".to_string());
            self.offsets = Vec::new();
            self.heights = Vec::new();
            self.widths = Vec::new();
            self.pixels = None;
        }
    }

    /// パレットリンク: 基底リンクの後、読み込み済みパレットへ差し替える。
    /// 旧パレットが異なれば参照を減らし (0 で削除シーム)、代入後に新側を増やす。
    pub fn link_palette(&mut self, loaded: Option<u32>, loaded_ref_count: i32, events: &mut Vec<String>) {
        events.push("base_link_object".to_string());
        let old = self.palette;
        if old != loaded {
            if let Some(old_tok) = old {
                self.palette_ref_count -= 1;
                if self.palette_ref_count == 0 {
                    events.push(format!("delete_palette:{}", old_tok));
                }
            }
            self.palette = loaded;
            if loaded.is_some() {
                self.palette_ref_count = loaded_ref_count + 1;
            }
        }
    }

    /// 等価判定: 型チェック、基底等価、ピクセル形式、パレット等価 (自側にある場合)、
    /// レベル数とストライド、各レベルの幅・高さ・オフセット、末尾オフセット、
    /// データ総量、面数、パレット形式、ピクセル memcmp の順に調べる。
    pub fn is_equal(&self, kind_ok: bool, base_equal: bool, other: &PersistentTextureData, palette_equal: bool) -> bool {
        if !kind_ok {
            return false;
        }
        if !base_equal {
            return false;
        }
        if self.pixel_format != other.pixel_format {
            return false;
        }
        if self.palette.is_some() && !palette_equal {
            return false;
        }
        if self.mipmap_levels != other.mipmap_levels || self.pixel_stride != other.pixel_stride {
            return false;
        }
        for i in 0..self.mipmap_levels as usize {
            if self.widths[i] != other.widths[i]
                || self.heights[i] != other.heights[i]
                || self.offsets[i] != other.offsets[i]
            {
                return false;
            }
        }
        let tail = self.mipmap_levels as usize;
        if self.offsets[tail] != other.offsets[tail] {
            return false;
        }
        if self.pixel_data_size != other.pixel_data_size {
            return false;
        }
        if self.faces != other.faces {
            return false;
        }
        if self.palette_format != other.palette_format {
            return false;
        }
        let n = self.offsets[tail] as usize;
        let self_px = self.pixels.as_deref().map(|p| &p[..n.min(p.len())]);
        let other_px = other.pixels.as_deref().map(|p| &p[..n.min(p.len())]);
        if self_px != other_px {
            return false;
        }
        true
    }

    /// 保存: 基底リンク、ツールモード有効判定、ピクセル形式保存、パレットリンク ID、
    /// レベル数、ストライド、各レベルの幅・高さ・オフセットの順に書く。
    /// ツールモード有効ならパレットサイズとエントリ数、無効なら末尾オフセットと
    /// データ総量。続いて面数、パレット形式、最後にパレットデータ
    /// (有効時、サイズ * 面数) かピクセル (無効時、末尾オフセット * 面数)。
    pub fn save_binary(&self, tool_mode_global: bool, events: &mut Vec<String>) {
        events.push("base_link_object".to_string());
        let valid = tool_mode_global && self.palette_size != 0 && self.palette_entry_count != 0 && self.palette_data.is_some();
        events.push("save_pixel_format".to_string());
        events.push("save_link_id_palette".to_string());
        events.push(format!("save_u32:{}", self.mipmap_levels));
        events.push(format!("save_u32:{}", self.pixel_stride));
        for i in 0..self.mipmap_levels as usize {
            events.push(format!("save_u32:{}", self.widths[i]));
            events.push(format!("save_u32:{}", self.heights[i]));
            events.push(format!("save_u32:{}", self.offsets[i]));
        }
        let tail = self.offsets[self.mipmap_levels as usize];
        if valid {
            events.push(format!("save_u32:{}", self.palette_size));
            events.push(format!("save_u32:{}", self.palette_entry_count));
        } else {
            events.push(format!("save_u32:{}", tail));
            events.push(format!("save_u32:{}", self.pixel_data_size));
        }
        events.push(format!("save_u32:{}", self.faces));
        events.push(format!("save_i32:{}", self.palette_format));
        if valid {
            events.push(format!("save_bytes:{}", self.palette_size * self.faces));
        } else {
            events.push(format!("save_bytes:{}", tail * self.faces));
        }
    }

    /// 表示文字列: 基底追加の後、型名、Width、Height、MipmapLevels、Faces、
    /// TotalSizeInBytes、FaceSizeInBytes を追加し、パレット形式で
    /// TargetPlatform 文字列を分岐追加する (0/3/1/2 は位置指定追加、
    /// 既定は末尾追加)。
    pub fn append_viewer_strings(&self, type_name: &str, out: &mut Vec<(String, bool)>, events: &mut Vec<String>) {
        events.push("base_append".to_string());
        out.push((type_name.to_string(), false));
        out.push((format!("Width = {}", self.widths.first().copied().unwrap_or(0)), false));
        out.push((format!("Height = {}", self.heights.first().copied().unwrap_or(0)), false));
        out.push((format!("MipmapLevels = {}", self.mipmap_levels), false));
        out.push((format!("Faces = {}", self.faces), false));
        out.push((format!("TotalSizeInBytes = {}", self.offsets.last().copied().unwrap_or(0) * self.faces), false));
        out.push((format!("FaceSizeInBytes = {}", self.offsets.last().copied().unwrap_or(0)), false));
        let (label, positional) = match self.palette_format {
            0 => ("NI_ANY - Generic (default)", true),
            3 => ("NI_DX9", true),
            1 => ("NI_XENON", true),
            2 => ("NI_PS3", true),
            _ => ("UNKNOWN!", false),
        };
        out.push((format!("TargetPlatform = {}", label), positional));
    }

    /// 読み込み: 基底、形式、解決、レベル数、ストライド、各レベルの
    /// 幅・高さ・オフセット、末尾オフセットの順に読む。版数が 0x14020006 以上なら
    /// パッドを実読み、未満なら末尾オフセットで代用。面数と基盤を読み基盤を保持し、
    /// 確保の後で幅・高さ・オフセットをコピーし、ピクセル (末尾オフセット * 面数) を読む。
    /// グローバル条件が真なら pristine コピー (最大値、パッド、総量) も作る。
    #[allow(clippy::too_many_arguments)]
    pub fn load_texture_data(
        &mut self,
        version: u32,
        levels: u32,
        stride: u32,
        widths: &[u32],
        heights: &[u32],
        offsets: &[u32],
        pad_read: u32,
        faces: u32,
        platform: i32,
        pixel_bytes: Vec<u8>,
        pristine_global: bool,
        events: &mut Vec<String>,
    ) -> Option<Vec<u8>> {
        events.push("load_base".to_string());
        events.push("load_format".to_string());
        events.push("resolve_palette".to_string());
        self.mipmap_levels = levels;
        self.pixel_stride = stride;
        let pad = if version >= 0x14020006 { pad_read } else { offsets[levels as usize] };
        self.faces = faces;
        self.palette_format = platform;
        let total_tail = offsets[levels as usize];
        self.allocate_mipmap(levels, faces, total_tail);
        self.widths = widths[..levels as usize].to_vec();
        self.heights = heights[..levels as usize].to_vec();
        self.offsets = offsets[..=levels as usize].to_vec();
        let n = (total_tail * faces) as usize;
        let mut px = pixel_bytes;
        px.truncate(n);
        let pristine = if pristine_global {
            let bytes = px.clone();
            events.push(format!("pristine:{}:{}:{}", total_tail, pad, bytes.len()));
            Some(bytes)
        } else {
            None
        };
        if let Some(buf) = self.pixels.as_mut() {
            let m = n.min(buf.len());
            buf[..m].copy_from_slice(&px[..m]);
        }
        pristine
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocate_layout() {
        let mut d = PersistentTextureData::default();
        // stride = (10+3)&!3 = 12 ; total = 2*12 = 24 ; len = 24 + 3*12 + 4 = 64
        let (len, w, h, o) = d.allocate_mipmap(3, 2, 10);
        assert_eq!((len, w, h, o), (64, 24, 36, 48));
    }

    #[test]
    fn free_only_when_allocated() {
        let mut d = PersistentTextureData::default();
        let mut ev = vec![];
        d.free_pixel_data(&mut ev);
        assert!(ev.is_empty());
        d.allocate_mipmap(1, 1, 4);
        d.free_pixel_data(&mut ev);
        assert_eq!(ev, vec!["free_pixels"]);
        assert!(d.pixels.is_none());
    }

    #[test]
    fn equal_checks_tail_and_pixels() {
        let mut a = PersistentTextureData::default();
        a.mipmap_levels = 1;
        a.offsets = vec![0, 4];
        a.widths = vec![2];
        a.heights = vec![2];
        a.pixels = Some(vec![1, 2, 3, 4]);
        let mut b = a.clone();
        assert!(a.is_equal(true, true, &b, true));
        b.pixels = Some(vec![1, 2, 3, 9]);
        assert!(!a.is_equal(true, true, &b, true));
    }

    #[test]
    fn save_order_tool_mode_off() {
        let mut d = PersistentTextureData::default();
        d.mipmap_levels = 1;
        d.widths = vec![2];
        d.heights = vec![2];
        d.offsets = vec![0, 16];
        d.faces = 1;
        let mut ev = vec![];
        d.save_binary(false, &mut ev);
        assert_eq!(ev[3], "save_u32:1");
        assert!(ev.contains(&"save_u32:16".to_string()));
        assert_eq!(ev.last().unwrap(), "save_bytes:16");
    }

    #[test]
    fn viewer_platform_labels() {
        let mut d = PersistentTextureData::default();
        d.palette_format = 3;
        let mut out = vec![];
        let mut ev = vec![];
        d.append_viewer_strings("Tex", &mut out, &mut ev);
        assert_eq!(out.last().unwrap(), &("TargetPlatform = NI_DX9".to_string(), true));
        d.palette_format = 9;
        let mut out2 = vec![];
        d.append_viewer_strings("Tex", &mut out2, &mut ev);
        assert_eq!(out2.last().unwrap(), &("TargetPlatform = UNKNOWN!".to_string(), false));
    }
}
