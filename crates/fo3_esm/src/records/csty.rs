//! # CSTY レコード (戦闘スタイル)
//!
//! 実データ: 57 件 (Fallout3.esm + DLC 5 ESM)。
//! `CSTD` 92 バイト / `CSAD` 84 バイト / `CSSD` 64 バイト、全て固定長。
//! CSTD は確率バイト列と (最小, 最大) 倍率 f32 ペアの混在ブロック、
//! CSAD は f32 21 個 (全スタイルでほぼ共通値)、CSSD は f32 16 個
//! (一部 u32 スロット含む) であることを実データで確認した。

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, FourCC};
use std::io;

const SUB_EDID: FourCC = FourCC(*b"EDID");
const SUB_CSTD: FourCC = FourCC(*b"CSTD");
const SUB_CSAD: FourCC = FourCC(*b"CSAD");
const SUB_CSSD: FourCC = FourCC(*b"CSSD");

fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// CSTY `CSTD` (92 バイト固定)。
/// 先頭 4 バイトは回避/左右移動などの確率バイト列、続いて攻撃倍率の
/// (最小, 最大) f32 ペアが並ぶ。途中にも確率バイト列と u32 スロットが
/// 挟まる。実データ (DefaultCombatstyle 等) の値で検証済み。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombatStyleData {
    /// 確率バイト列 0 (回避率・左右移動率等を含む 4 バイト)
    pub chance_bytes_a: [u8; 4],
    /// 攻撃倍率ペア 8 個 (f32)
    pub attack_mults: [f32; 8],
    /// 確率バイト列 1 (実データでは [30, 40, 0, 0] 等)
    pub chance_bytes_b: [u8; 4],
    /// f32 スロット 3 個 (実データでは 5.0)
    pub ranges_a: [f32; 3],
    /// u32 スロット (実データでは 25)
    pub slot_52: u32,
    /// f32 ペア (実データでは 5.0, 5.0)
    pub ranges_b: [f32; 2],
    /// 確率バイト列 2 (実データでは [20, 20, 20, 20])
    pub chance_bytes_c: [u8; 4],
    /// u32 スロット (実データでは 20)
    pub slot_68: u32,
    /// f32 ペア (実データでは 0.5, 1.5)
    pub ranges_c: [f32; 2],
    /// u32 スロット (スタイルにより異なる)
    pub slot_80: u32,
    /// u32 スロット (実データでは 6400)
    pub slot_84: u32,
    /// 末尾 f32 (実データでは 1.0)
    pub tail: f32,
}

/// CSTY レコード (戦闘スタイル定義)。
#[derive(Clone, Debug, PartialEq)]
pub struct CombatStyleRecord {
    /// このレコードの FormID
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 戦闘スタイル基本データ (CSTD)
    pub data: Option<CombatStyleData>,
    /// 高度データ (CSAD): f32 21 個
    pub advanced: Option<[f32; 21]>,
    /// 特殊データ (CSSD): 16 スロット (ビット列保持。多くは f32 値)
    pub special: Option<[u32; 16]>,
}

impl CombatStyleRecord {
    /// サブレコード列から CombatStyleRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = CombatStyleRecord {
            form_id: header.form_id,
            edid: String::new(),
            data: None,
            advanced: None,
            special: None,
        };
        for sub in subrecords {
            let d = &sub.data;
            match sub.type_id {
                SUB_EDID => rec.edid = sub.as_string(),
                SUB_CSTD => {
                    if d.len() >= 92 {
                        rec.data = Some(CombatStyleData {
                            chance_bytes_a: [d[0], d[1], d[2], d[3]],
                            attack_mults: [
                                f32_at(d, 4),
                                f32_at(d, 8),
                                f32_at(d, 12),
                                f32_at(d, 16),
                                f32_at(d, 20),
                                f32_at(d, 24),
                                f32_at(d, 28),
                                f32_at(d, 32),
                            ],
                            chance_bytes_b: [d[36], d[37], d[38], d[39]],
                            ranges_a: [f32_at(d, 40), f32_at(d, 44), f32_at(d, 48)],
                            slot_52: u32_at(d, 52),
                            ranges_b: [f32_at(d, 56), f32_at(d, 60)],
                            chance_bytes_c: [d[64], d[65], d[66], d[67]],
                            slot_68: u32_at(d, 68),
                            ranges_c: [f32_at(d, 72), f32_at(d, 76)],
                            slot_80: u32_at(d, 80),
                            slot_84: u32_at(d, 84),
                            tail: f32_at(d, 88),
                        });
                    }
                }
                SUB_CSAD => {
                    if d.len() >= 84 {
                        let mut values = [0.0f32; 21];
                        for (i, v) in values.iter_mut().enumerate() {
                            *v = f32_at(d, i * 4);
                        }
                        rec.advanced = Some(values);
                    }
                }
                SUB_CSSD => {
                    if d.len() >= 64 {
                        let mut values = [0u32; 16];
                        for (i, v) in values.iter_mut().enumerate() {
                            *v = u32_at(d, i * 4);
                        }
                        rec.special = Some(values);
                    }
                }
                _ => {}
            }
        }
        Ok(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
        Subrecord {
            type_id: FourCC(*sig),
            data,
        }
    }

    #[test]
    fn parse_csty() {
        let mut cstd = vec![0u8; 92];
        cstd[0] = 75;
        cstd[1] = 50;
        cstd[4..8].copy_from_slice(&0.5f32.to_le_bytes());
        cstd[8..12].copy_from_slice(&1.5f32.to_le_bytes());
        cstd[36] = 30;
        cstd[37] = 40;
        cstd[64..68].copy_from_slice(&[20, 20, 20, 20]);
        cstd[84..88].copy_from_slice(&6400u32.to_le_bytes());
        cstd[88..92].copy_from_slice(&1.0f32.to_le_bytes());
        let mut csad = vec![0u8; 84];
        csad[0..4].copy_from_slice(&(-20.0f32).to_le_bytes());
        let subs = vec![
            sub(b"EDID", b"DefaultCombatstyle\0".to_vec()),
            sub(b"CSTD", cstd),
            sub(b"CSAD", csad),
        ];
        let header = RecordHeader {
            type_id: FourCC(*b"CSTY"),
            data_size: 0,
            flags: 0,
            form_id: FormId(0x0000C57A),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        };
        let rec = CombatStyleRecord::from_record(&header, &subs).unwrap();
        let d = rec.data.unwrap();
        assert_eq!(d.chance_bytes_a[0], 75);
        assert_eq!(d.attack_mults[0], 0.5);
        assert_eq!(d.attack_mults[1], 1.5);
        assert_eq!(d.chance_bytes_b, [30, 40, 0, 0]);
        assert_eq!(d.slot_84, 6400);
        assert_eq!(rec.advanced.unwrap()[0], -20.0);
    }
}

// ---------- 正典ロードボディ (CSTY) ----------

use crate::records::load_body::{tag, LoadFile};

/// 戦闘スタイルのロードボディが書き込む先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CombatStyleLoadState {
    /// エディタ ID (EDID)
    pub edid: String,
    /// CSAD ブロック (0x54 バイト読み)
    pub color_block: Vec<u8>,
    /// CSTD ブロック (0x5c バイト読み)
    pub texture_block: Vec<u8>,
    /// CSSD ブロック (0x40 バイト読み)
    pub shader_block: Vec<u8>,
    /// バージョン 12 未満で後から書かれるシェーダ値 +0x20
    pub shader_field_20: f32,
    /// バージョン 12 未満で後から書かれるシェーダ値 +0x2c
    pub shader_field_2c: f32,
}

impl CombatStyleLoadState {
    /// 正典ロードボディ: 型チェック (0x4a) → Reset → 共通ロード →
    /// フラグ設定 (false) → チャンクループ → バージョン 12 未満なら
    /// シェーダの 2 フィールドへ 1.0 を書く。
    pub fn load_body(&mut self, file: &mut LoadFile) -> bool {
        if file.check_form_type() != 0x4a {
            return false;
        }
        file.reset();
        file.common_load();
        file.set_load_flag(false);
        loop {
            let chunk = file.next_chunk();
            if chunk == 0 {
                break;
            }
            match chunk {
                c if c == tag(b"EDID") => {
                    let text = file.read_text(0x200);
                    file.call("set_editor_id");
                    self.edid = text;
                }
                c if c == tag(b"CSAD") => {
                    self.color_block = file.read_block(0x54);
                    if file.endian {
                        file.call("color_endian_swap");
                    }
                }
                c if c == tag(b"OBND") => file.call("bounds"),
                c if c == tag(b"CSTD") => {
                    self.texture_block = file.read_block(0x5c);
                    if file.endian {
                        file.call("texture_endian_swap");
                    }
                }
                c if c == tag(b"CSSD") => {
                    self.shader_block = file.read_block(0x40);
                    if file.endian {
                        if file.chunk_size < 0x40 {
                            file.call("shader_endian_swap_partial");
                        } else {
                            file.call("shader_endian_swap");
                        }
                    }
                }
                _ => {}
            }
            if !file.advance() {
                break;
            }
        }
        if file.version < 12 {
            self.shader_field_20 = 1.0;
            self.shader_field_2c = 1.0;
        }
        true
    }
}

#[cfg(test)]
mod csty_load_body_tests {
    use super::*;

    #[test]
    fn csty_load_body_trace() {
        let mut st = CombatStyleLoadState::default();
        let mut f = LoadFile::new(0x4b, vec![]);
        assert!(!st.load_body(&mut f));
        let mut st = CombatStyleLoadState::default();
        let mut f = LoadFile::new(0x4a, vec![tag(b"CSAD"), tag(b"CSSD"), 0]);
        f.version = 15;
        f.endian = true;
        f.chunk_size = 0x20;
        assert!(st.load_body(&mut f));
        assert_eq!(st.color_block.len(), 0x54);
        assert_eq!(st.shader_block.len(), 0x40);
        assert!(f.log.iter().any(|e| e == "shader_endian_swap_partial"));
        assert_eq!(st.shader_field_20, 0.0);
        assert_eq!(f.log[..4], ["type_check", "reset", "common_load", "set_load_flag(false)"]);
        // バージョン 12 未満では後処理で 1.0 が書かれる
        let mut st = CombatStyleLoadState::default();
        let mut f = LoadFile::new(0x4a, vec![0]);
        f.version = 11;
        assert!(st.load_body(&mut f));
        assert_eq!((st.shader_field_20, st.shader_field_2c), (1.0, 1.0));
    }
}
