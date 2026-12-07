//! # LIGH レコード (光源定義)
//!
//! 点光源やスポットライト、照明器具メッシュの定義レコード。
//! 参照元: `references/openmw/components/esm4/loadligh.hpp`, `loadligh.cpp`

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, SUB_DATA, SUB_EDID, SUB_FULL, SUB_MODL};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor, Read};

/// 光源定義レコード (`LIGH`)。
///
/// 参照元: `references/openmw/components/esm4/loadligh.hpp:L42-87`
#[derive(Clone, Debug, PartialEq)]
pub struct LightRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// ゲーム内表示名 (FULL)
    pub full_name: Option<String>,
    /// 照明器具の 3D モデルパス (MODL)
    pub model: Option<String>,
    /// 点灯持続時間 (-1 は常時点灯)
    pub time: i32,
    /// 光の最大到達半径 (World Units)
    pub radius: u32,
    /// 光源色 (RGBA)
    pub colour: [u8; 4],
    /// 光源フラグ (0x01=Dynamic, 0x08=Flicker, 0x200=SpotLight 等)
    pub flags: i32,
    /// 減衰指数 (Falloff)
    pub falloff: f32,
    /// スポットライト照射角 (FOV)
    pub fov: f32,
    /// 価格
    pub value: u32,
    /// 重量
    pub weight: f32,
}

impl LightRecord {
    /// サブレコード列から LightRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut model = None;
        let mut time = -1;
        let mut radius = 0u32;
        let mut colour = [255, 255, 255, 255];
        let mut flags = 0i32;
        let mut falloff = 1.0f32;
        let mut fov = 90.0f32;
        let mut value = 0u32;
        let mut weight = 0.0f32;

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => {
                    edid = sub.as_string();
                }
                SUB_FULL => {
                    full_name = Some(sub.as_string());
                }
                SUB_MODL => {
                    model = Some(sub.as_string());
                }
                SUB_DATA => {
                    if sub.data.len() >= 16 {
                        let mut cursor = Cursor::new(&sub.data);
                        time = cursor.read_i32::<LittleEndian>()?;
                        radius = cursor.read_u32::<LittleEndian>()?;
                        cursor.read_exact(&mut colour)?;
                        flags = cursor.read_i32::<LittleEndian>()?;

                        if sub.data.len() >= 32 {
                            falloff = cursor.read_f32::<LittleEndian>()?;
                            fov = cursor.read_f32::<LittleEndian>()?;
                            value = cursor.read_u32::<LittleEndian>()?;
                            weight = cursor.read_f32::<LittleEndian>()?;
                        }
                    }
                }
                _ => {}
            }
        }

        Ok(LightRecord {
            form_id: header.form_id,
            edid,
            full_name,
            model,
            time,
            radius,
            colour,
            flags,
            falloff,
            fov,
            value,
            weight,
        })
    }
}

// ---------- 正典ロードボディ (LIGH) ----------

use crate::records::load_body::{tag, LoadFile};

/// 光源レコードのロードボディが書き込む先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightLoadState {
    /// エディタ ID (EDID)
    pub edid: String,
    /// スクリプト参照 (SCRI)
    pub script_id: u32,
    /// フェード量 (FNAM) のビット値
    pub fade_bits: u32,
    /// サウンド参照 (SNAM)
    pub sound_id: u32,
    /// DATA ブロック
    pub data_block: Vec<u8>,
    /// DATA の照射角スカラー（ロード開始時に 0、DATA 後に 0 なら前提定数が入る）
    pub fov_scalar: f32,
    /// DATA の減衰スカラー（ロード開始時に 0、DATA 後に 0 なら 1.0 が入る）
    pub falloff_scalar: f32,
    /// 照射角の前提定数（呼出側が与える大域定数値）
    pub fov_premise: f32,
}

impl LightLoadState {
    /// 正典ロードボディ: 型チェック (30) → 共通ロード → フラグ設定 (0) →
    /// 照射角/減衰スカラーの零化 → チャンクループ。
    /// DATA の後処理（変換・照射角既定・減衰既定）はループ内。
    pub fn load_body(&mut self, file: &mut LoadFile) -> bool {
        if file.check_form_type() != 30 {
            return false;
        }
        file.common_load();
        file.set_load_flag(false);
        self.fov_scalar = 0.0;
        self.falloff_scalar = 0.0;
        loop {
            let chunk = file.next_chunk();
            if chunk == 0 {
                break;
            }
            match chunk {
                c if c == tag(b"EDID") => {
                    let text = file.read_text(512);
                    file.call("set_editor_id");
                    self.edid = text;
                }
                c if c == tag(b"OBND") => file.call("bounds"),
                c if c == tag(b"FULL") => file.call("full_name"),
                c if c == tag(b"MODL") || c == tag(b"MODT") || c == tag(b"MOSD") || c == tag(b"MODD") => {
                    file.call("model");
                }
                c if c == tag(b"MODS") => {
                    let size = file.chunk_size;
                    let _buf = file.read_bytes(size);
                    file.call("model_texture_swap");
                }
                c if c == tag(b"ICON") => file.call("texture_load"),
                c if c == tag(b"MICO") => file.call("message_icon"),
                c if c == tag(b"SCRI") => {
                    let id = file.read_u32();
                    self.script_id = id;
                    file.call("script_link");
                }
                c if c == tag(b"DEST") || c == tag(b"DSTD") => file.call("destructible"),
                c if c == tag(b"DATA") => {
                    // 正典の DATA 読取サイズはデータ構造の固定サイズ (24 バイト)
                    self.data_block = file.read_block(24);
                }
                c if c == tag(b"FNAM") => {
                    let value = file.read_u32();
                    self.fade_bits = value;
                }
                c if c == tag(b"SNAM") => {
                    let id = file.read_u32();
                    self.sound_id = id;
                }
                _ => {}
            }
            if chunk == tag(b"DATA") {
                if file.endian {
                    // 正典は交換済みブロックからスカラーを読む (全 6 ワード交換)
                    for word in self.data_block.chunks_exact_mut(4) {
                        word.reverse();
                    }
                    file.call("data_endian_swap");
                }
                // DATA 配置: 減衰スカラーは +16、照射角スカラーは +20
                if self.data_block.len() >= 24 {
                    self.falloff_scalar = f32::from_le_bytes([
                        self.data_block[16],
                        self.data_block[17],
                        self.data_block[18],
                        self.data_block[19],
                    ]);
                    self.fov_scalar = f32::from_le_bytes([
                        self.data_block[20],
                        self.data_block[21],
                        self.data_block[22],
                        self.data_block[23],
                    ]);
                }
                if self.fov_scalar == 0.0 {
                    self.fov_scalar = self.fov_premise;
                }
                if self.falloff_scalar == 0.0 {
                    self.falloff_scalar = 1.0;
                }
            }
            if !file.advance() {
                break;
            }
        }
        true
    }
}

#[cfg(test)]
mod light_load_body_tests {
    use super::*;

    #[test]
    fn light_load_body_trace() {
        let mut st = LightLoadState::default();
        let mut f = LoadFile::new(31, vec![]);
        assert!(!st.load_body(&mut f));
        // DATA のスカラーが両方 0 なら、照射角は前提定数・減衰は 1.0 になる
        let mut st = LightLoadState { fov_premise: 45.0, ..Default::default() };
        let mut f = LoadFile::new(30, vec![tag(b"DATA"), tag(b"SCRI"), 0]);
        f.chunk_size = 24;
        f.bytes_value = vec![0u8; 24];
        f.u32_value = 0x1234;
        assert!(st.load_body(&mut f));
        assert_eq!(st.fov_scalar, 45.0);
        assert_eq!(st.falloff_scalar, 1.0);
        assert_eq!(st.script_id, 0x1234);
        assert_eq!(f.log[..3], ["type_check", "common_load", "set_load_flag(false)"]);
    }

    #[test]
    fn light_mods_and_data_endian_swap() {
        // テクスチャスワップ case は MODS タグ (旧 SMOD では発火しない)
        let mut st = LightLoadState::default();
        let mut f = LoadFile::new(30, vec![tag(b"MODS"), 0]);
        assert!(st.load_body(&mut f));
        assert!(f.log.iter().any(|e| e == "model_texture_swap"));
        // DATA は固定 24 バイト読み (chunk_size に依存しない)、
        // endian 時は交換済み値でスカラーとゼロ判定が行われる
        let mut st = LightLoadState { fov_premise: 45.0, ..Default::default() };
        let mut f = LoadFile::new(30, vec![tag(b"DATA"), 0]);
        f.chunk_size = 8;
        f.endian = true;
        let mut block = vec![0u8; 24];
        block[16..20].copy_from_slice(&0x3f800000u32.to_le_bytes());
        block[20..24].copy_from_slice(&0x12345678u32.to_le_bytes());
        f.bytes_value = block;
        assert!(st.load_body(&mut f));
        assert_eq!(st.data_block.len(), 24);
        assert!(f.log.iter().any(|e| e == "read_block(24)"));
        // 減衰: 交換後のビット 0x0000803f の値 (未交換の 1.0 ではない)
        assert_eq!(st.falloff_scalar, f32::from_bits(0x0000803f));
        // 照射角: 交換後のビット 0x78563412 の値 (ゼロでないので前提定数は入らない)
        assert_eq!(st.fov_scalar, f32::from_bits(0x78563412));
    }
}
