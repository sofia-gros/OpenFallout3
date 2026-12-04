//! # 遠方 LOD 設定 (.dlodsettings) と LOD フェード (Phase 10c)
//!
//! `.dlodsettings` は BSA 内 `lodsettings\<worldspace>.dlodsettings` に
//! 格納される 24 バイト固定のバイナリ。全 28 ファイル実測で構造は:
//! u32 セル四辺 (=4 固定), i32 グリッド幅 (クアッド数), i32 グリッド高,
//! i16 最小セル X, i16 最小セル Y, u16 クアッド数 X, u16 クアッド数 Y,
//! u32 フラグ。原典の遠方 LOD はこのグリッド単位でベイクされた
//! *_lod.nif 群 (全 1,010 ファイル) を表示する。
//!
//! 本モジュールは設定のパースと、近傍 REFR の XLOD フェード
//! (BSFadeNode 系の距離フェード) の評価を提供する。ベイク済み遠方
//! スタティックの描画そのものはストリーミング側の名前付きシーム。

/// `.dlodsettings` の型付き表現 (24 バイト)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DlodSettings {
    /// LOD クアッド一辺のセル数 (全ファイルで 4)
    pub quad_size_cells: u32,
    /// グリッド幅 (クアッド数)
    pub grid_width: i32,
    /// グリッド高さ (クアッド数)
    pub grid_height: i32,
    /// グリッド原点のセル X (符号付き)
    pub min_cell_x: i16,
    /// グリッド原点のセル Y (符号付き)
    pub min_cell_y: i16,
    /// 有効クアッド数 X
    pub quads_x: u16,
    /// 有効クアッド数 Y
    pub quads_y: u16,
    /// 末尾フラグ (0x04000000 / 0x08000000 の 2 値のみ実測)
    pub flags: u32,
}

impl DlodSettings {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 24 {
            return None;
        }
        let u32_at = |o: usize| -> u32 {
            u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]])
        };
        let i16_at = |o: usize| -> i16 { i16::from_le_bytes([bytes[o], bytes[o + 1]]) };
        let u16_at = |o: usize| -> u16 { u16::from_le_bytes([bytes[o], bytes[o + 1]]) };
        Some(DlodSettings {
            quad_size_cells: u32_at(0),
            grid_width: u32_at(4) as i32,
            grid_height: u32_at(8) as i32,
            min_cell_x: i16_at(12),
            min_cell_y: i16_at(14),
            quads_x: u16_at(16),
            quads_y: u16_at(18),
            flags: u32_at(20),
        })
    }
}

/// 距離フェードのアルファ評価。near 以内は 1、far 以遠は 0。
pub fn lod_fade_alpha(distance: f32, near: f32, far: f32) -> f32 {
    if far <= near {
        return if distance <= near { 1.0 } else { 0.0 };
    }
    ((far - distance) / (far - near)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_wasteland_layout() {
        // 実測: wasteland.dlodsettings
        let mut b = [0u8; 24];
        b[0..4].copy_from_slice(&4u32.to_le_bytes());
        b[4..8].copy_from_slice(&32i32.to_le_bytes());
        b[8..12].copy_from_slice(&128i32.to_le_bytes());
        b[12..14].copy_from_slice(&(-64i16).to_le_bytes());
        b[14..16].copy_from_slice(&(-64i16).to_le_bytes());
        b[16..18].copy_from_slice(&63u16.to_le_bytes());
        b[18..20].copy_from_slice(&63u16.to_le_bytes());
        b[20..24].copy_from_slice(&4u32.to_le_bytes());
        let s = DlodSettings::parse(&b).expect("parse");
        assert_eq!(s.quad_size_cells, 4);
        assert_eq!(s.grid_width, 32);
        assert_eq!(s.min_cell_x, -64);
        assert_eq!(s.quads_x, 63);
        assert!(DlodSettings::parse(&b[..23]).is_none());
    }

    #[test]
    fn fade_curve() {
        assert_eq!(lod_fade_alpha(50.0, 100.0, 200.0), 1.0);
        assert_eq!(lod_fade_alpha(150.0, 100.0, 200.0), 0.5);
        assert_eq!(lod_fade_alpha(250.0, 100.0, 200.0), 0.0);
    }
}
