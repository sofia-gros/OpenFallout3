//! .fos ヘッダブロック。
//!
//! 原典: 書き込み FUN_006d24d0、エントリ読み取り FUN_006d2910。
//! 形式: `"FO3SAVEGAME"` (11 バイト) → spacer フレーミング付きセクション
//! バッファ → スクリーンショット画素 (幅×高さ×3 バイト, raw)。

use crate::buffer::{ByteReader, SaveBuffer};
use crate::error::{Result, SaveError};

/// ファイルマジック。
pub const SAVE_MAGIC: &[u8; 11] = b"FO3SAVEGAME";
/// セーブバージョン (FUN_006d4170)。表示版数は "48.21"。
pub const SAVE_VERSION: u32 = 48;
/// ボディバージョン (= セーブマイナーバージョン 21)。本体先頭と各変更
/// レコードに書かれる。
pub const BODY_VERSION: u8 = 0x15;

#[derive(Debug, Clone, PartialEq)]
pub struct SaveHeader {
    /// セーブバージョン (このビルドでは常に 48)。
    pub save_version: u32,
    pub shot_width: u32,
    pub shot_height: u32,
    /// ヘッダ第 4 フィールド。原典では BGSSaveLoadGame グローバル +8 の値で
    /// 意味は未解明。読み書きともそのまま保持する。
    pub field4: u32,
    /// プレイヤー名 (ゲームの ANSI 文字列。そのままバイト列で保持)。
    pub player_name: Vec<u8>,
    /// プレイヤー位置名 (ソース A)。
    pub player_location: Vec<u8>,
    /// プレイヤーレベル (書き込み側で 16 ビットにマスクされる)。
    pub player_level: u32,
    /// プレイ時間文字列 `"%03i.%02i.%02i"` (時.分.秒)。
    pub play_time: Vec<u8>,
    /// 現在セル名 (ソース B)。
    pub location_name: Vec<u8>,
    /// スクリーンショット RGB 画素 (`shot_width * shot_height * 3` バイト)。
    pub screenshot: Vec<u8>,
}

impl Default for SaveHeader {
    fn default() -> Self {
        Self {
            save_version: SAVE_VERSION,
            shot_width: 0,
            shot_height: 0,
            field4: 0,
            player_name: Vec::new(),
            player_location: Vec::new(),
            player_level: 1,
            play_time: b"000.00.00".to_vec(),
            location_name: Vec::new(),
            screenshot: Vec::new(),
        }
    }
}

impl SaveHeader {
    /// ファイル先頭へ書き出す (マジック + セクション + 画素)。
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(SAVE_MAGIC);
        let mut buf = SaveBuffer::new();
        buf.write_u32(self.save_version);
        buf.write_u32(self.shot_width);
        buf.write_u32(self.shot_height);
        buf.write_u32(self.field4);
        buf.write_string(&self.player_name);
        buf.write_string(&self.player_location);
        buf.write_u32(self.player_level & 0xFFFF);
        buf.write_string(&self.play_time);
        buf.write_string(&self.location_name);
        buf.flush_into(out);
        out.extend_from_slice(&self.screenshot);
    }

    /// ファイル先頭から読む。カーソルは画素の直後まで進む。
    pub fn read(r: &mut ByteReader) -> Result<Self> {
        let magic = r.read_bytes(SAVE_MAGIC.len())?;
        if magic != SAVE_MAGIC {
            return Err(SaveError::BadMagic);
        }
        let mut section = r.read_section()?;
        let save_version = section.read_u32()?;
        if save_version != SAVE_VERSION {
            return Err(SaveError::UnsupportedVersion(save_version));
        }
        let shot_width = section.read_u32()?;
        let shot_height = section.read_u32()?;
        let field4 = section.read_u32()?;
        let player_name = section.read_string()?;
        let player_location = section.read_string()?;
        let player_level = section.read_u32()?;
        let play_time = section.read_string()?;
        let location_name = section.read_string()?;
        section.finish()?;
        let pixels = (shot_width as u64)
            .checked_mul(shot_height as u64)
            .and_then(|n| n.checked_mul(3))
            .ok_or_else(|| SaveError::SizeMismatch("screenshot size overflow".into()))?;
        let screenshot = r.read_bytes(pixels as usize)?.to_vec();
        Ok(Self {
            save_version,
            shot_width,
            shot_height,
            field4,
            player_name,
            player_location,
            player_level,
            play_time,
            location_name,
            screenshot,
        })
    }
}
