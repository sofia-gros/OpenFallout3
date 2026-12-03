//! # NPC_ レコード (ノンプレイヤーキャラクター定義)
//!
//! 人間やグールなど NPC のベースアクター定義。
//! 参照元: `references/openmw/components/esm4/loadnpc.hpp`, `loadnpc.cpp`

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, FourCC, ObjectBounds, SUB_CNTO, SUB_DOFT, SUB_EDID, SUB_ENAM, SUB_FGGA, SUB_FGGS,
    SUB_FGTS, SUB_FULL, SUB_HCLR, SUB_HNAM, SUB_OBND, SUB_PKID,
};
use std::io;

pub const SUB_ACBS: FourCC = FourCC(*b"ACBS");
pub const SUB_RNAM: FourCC = FourCC(*b"RNAM");
pub const SUB_WNAM: FourCC = FourCC(*b"WNAM");

/// NPC / コンテナ所持アイテムエントリ (CNTO)。
///
/// 参照元: `references/openmw/components/esm4/inventory.hpp:47`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InventoryItem {
    /// アイテムの FormID (ARMO, WEAP, MISC 等)
    pub item: FormId,
    /// 個数
    pub count: u32,
}

/// NPC 定義レコード (NPC_)。
#[derive(Clone, Debug, PartialEq)]
pub struct NpcRecord {
    pub form_id: FormId,
    /// エディタ用識別名 (EDID)
    pub edid: String,
    /// 表示名 (FULL)
    pub full_name: Option<String>,
    /// 境界ボックス (OBND)
    pub bounds: Option<ObjectBounds>,
    /// 女性フラグ (ACBS flags の bit 0)
    pub is_female: bool,
    /// 種族 FormID (RNAM)
    pub race: FormId,
    /// デフォルト装備防具 FormID (WNAM)
    pub default_armor: Option<FormId>,
    /// デフォルト衣装 FormID (DOFT)
    pub default_outfit: Option<FormId>,
    /// 髪型 FormID (HNAM)
    pub hair: Option<FormId>,
    /// 髪色 RGBA (HCLR: 先頭 3 バイトが RGB)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L180-188`
    pub hair_color: Option<[u8; 3]>,
    /// 目の FormID (ENAM)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L93-95`
    pub eyes: Option<FormId>,
    /// 所持品インベントリリスト (CNTO)
    pub inventory: Vec<InventoryItem>,
    /// FaceGen 対称幾何係数 (FGGS: 50 float = 200 bytes)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L195-199`, `references/bevyout/crates/bevyout-core/src/facegen.rs`
    pub facegen_geometry_symmetric: Option<Vec<f32>>,
    /// FaceGen 非対称幾何係数 (FGGA: 30 float = 120 bytes)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L200-207`, `references/bevyout/crates/bevyout-core/src/facegen.rs`
    pub facegen_geometry_asymmetric: Option<Vec<f32>>,
    /// FaceGen 対称テクスチャ係数 (FGTS: 50 float = 200 bytes, 化粧・肌色モーフィング用)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L208-215`, `references/bevyout/crates/bevyout-core/src/facegen.rs`
    pub facegen_texture_symmetric: Option<Vec<f32>>,
    /// AI パッケージ FormID リスト (PKID)。
    /// NPC のデフォルト AI パッケージ。Fallout 3 では各 NPC が条件付きパッケージを
    /// リストで持ち、エンジンが CTDA 条件を評価して適用中のパッケージを決定する。
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:L71-73`
    pub ai_packages: Vec<FormId>,
    /// アタッチされたスクリプトの FormID (SCRI)
    pub script: Option<FormId>,
    /// ボイスタイプ FormID (VTCK: Voice Type)
    /// 参照元: `references/openmw/components/esm4/loadnpc.cpp:289`
    pub voice_type: Option<FormId>,
}

impl NpcRecord {
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut full_name = None;
        let mut bounds = None;
        let mut is_female = false;
        let mut race = FormId(0);
        let mut default_armor = None;
        let mut default_outfit = None;
        let mut hair = None;
        let mut hair_color = None;
        let mut eyes = None;
        let mut inventory = Vec::new();
        let mut facegen_geometry_symmetric = None;
        let mut facegen_geometry_asymmetric = None;
        let mut facegen_texture_symmetric = None;
        let mut ai_packages = Vec::new();
        let mut script = None;
        let mut voice_type = None;

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => {
                    edid = sub.as_string();
                }
                SUB_FULL => {
                    full_name = Some(sub.as_string());
                }
                SUB_OBND => {
                    if let Ok(b) = sub.as_bounds() {
                        bounds = Some(b);
                    }
                }
                SUB_ACBS => {
                    // Fallout 3: 基本設定フラグ (u32) が先頭 4 バイト
                    if sub.data.len() >= 4 {
                        let flags = u32::from_le_bytes([
                            sub.data[0],
                            sub.data[1],
                            sub.data[2],
                            sub.data[3],
                        ]);
                        // bit 0: Female
                        is_female = (flags & 0x0001) != 0;
                    }
                }
                SUB_RNAM => {
                    if let Ok(id) = sub.as_form_id() {
                        race = id;
                    }
                }
                SUB_WNAM => {
                    if let Ok(id) = sub.as_form_id() {
                        default_armor = Some(id);
                    }
                }
                SUB_DOFT => {
                    if let Ok(id) = sub.as_form_id() {
                        default_outfit = Some(id);
                    }
                }
                SUB_HNAM => {
                    if let Ok(id) = sub.as_form_id() {
                        hair = Some(id);
                    }
                }
                SUB_ENAM => {
                    if let Ok(id) = sub.as_form_id() {
                        eyes = Some(id);
                    }
                }
                SUB_HCLR => {
                    // HCLR: RGB + custom (4 bytes)
                    // 参照元: references/openmw/components/esm4/loadnpc.cpp:L180-188
                    if sub.data.len() >= 3 {
                        hair_color = Some([sub.data[0], sub.data[1], sub.data[2]]);
                    }
                }
                SUB_CNTO => {
                    // CNTO: item FormID (4 bytes) + count (4 bytes)
                    // 参照元: references/openmw/components/esm4/loadnpc.cpp:60
                    if sub.data.len() >= 8 {
                        let item = FormId(u32::from_le_bytes([
                            sub.data[0],
                            sub.data[1],
                            sub.data[2],
                            sub.data[3],
                        ]));
                        let count = u32::from_le_bytes([
                            sub.data[4],
                            sub.data[5],
                            sub.data[6],
                            sub.data[7],
                        ]);
                        inventory.push(InventoryItem { item, count });
                    }
                }
                SUB_FGGS => {
                    // 対称幾何係数: 50 個の f32 (各 4 バイト、計 200 バイト)
                    // 参照元: references/openmw/components/esm4/loadnpc.cpp:L195-199
                    let count = sub.data.len() / 4;
                    let mut coeffs = Vec::with_capacity(count);
                    for chunk in sub.data.chunks_exact(4) {
                        coeffs.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
                    }
                    facegen_geometry_symmetric = Some(coeffs);
                }
                SUB_FGGA => {
                    // 非対称幾何係数: 30 個の f32 (各 4 バイト、計 120 バイト)
                    // 参照元: references/openmw/components/esm4/loadnpc.cpp:L200-207
                    let count = sub.data.len() / 4;
                    let mut coeffs = Vec::with_capacity(count);
                    for chunk in sub.data.chunks_exact(4) {
                        coeffs.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
                    }
                    facegen_geometry_asymmetric = Some(coeffs);
                }
                SUB_FGTS => {
                    // 対称テクスチャ係数: 50 個の f32 (各 4 バイト、計 200 バイト)
                    // 参照元: references/openmw/components/esm4/loadnpc.cpp:L208-215
                    let count = sub.data.len() / 4;
                    let mut coeffs = Vec::with_capacity(count);
                    for chunk in sub.data.chunks_exact(4) {
                        coeffs.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
                    }
                    facegen_texture_symmetric = Some(coeffs);
                }
                crate::types::SUB_SCRI => {
                    if let Ok(form_id) = sub.as_form_id() {
                        script = Some(form_id);
                    }
                }
                SUB_PKID => {
                    // AI パッケージ FormID リスト (4 バイト × N)
                    // 参照元: `references/openmw/components/esm4/loadnpc.cpp:L71-73`
                    if sub.data.len() >= 4 {
                        if let Ok(fid) = sub.as_form_id() {
                            ai_packages.push(fid);
                        }
                    }
                }
                crate::types::SUB_VTCK => {
                    if let Ok(fid) = sub.as_form_id() {
                        voice_type = Some(fid);
                    }
                }
                _ => {}
            }
        }

        Ok(NpcRecord {
            form_id: header.form_id,
            edid,
            full_name,
            bounds,
            is_female,
            race,
            default_armor,
            default_outfit,
            hair,
            hair_color,
            eyes,
            inventory,
            facegen_geometry_symmetric,
            facegen_geometry_asymmetric,
            facegen_texture_symmetric,
            ai_packages,
            script,
            voice_type,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{HairRecord, OtftRecord};
    use crate::types::{SUB_DATA, SUB_MODL};

    #[test]
    fn test_npc_record_doft_hnam_parsing() {
        let header = RecordHeader {
            type_id: crate::types::REC_NPC_,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00012345),
            vc_info: 0,
            form_version: 0,
            vc_info2: 0,
        };

        let subrecords = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"TestNPC\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_ACBS,
                data: 1u32.to_le_bytes().to_vec(), // is_female = true
            },
            Subrecord {
                type_id: SUB_DOFT,
                data: 0x00022222u32.to_le_bytes().to_vec(),
            },
            Subrecord {
                type_id: SUB_HNAM,
                data: 0x00033333u32.to_le_bytes().to_vec(),
            },
            Subrecord {
                type_id: crate::types::SUB_CNTO,
                data: [0x44, 0x44, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00].to_vec(),
            },
            Subrecord {
                type_id: SUB_PKID,
                data: 0x00055555u32.to_le_bytes().to_vec(),
            },
            Subrecord {
                type_id: SUB_PKID,
                data: 0x00066666u32.to_le_bytes().to_vec(),
            },
        ];

        let npc = NpcRecord::from_record(&header, &subrecords).unwrap();
        assert_eq!(npc.edid, "TestNPC");
        assert!(npc.is_female);
        assert_eq!(npc.default_outfit, Some(FormId(0x00022222)));
        assert_eq!(npc.hair, Some(FormId(0x00033333)));
        assert_eq!(npc.inventory.len(), 1);
        assert_eq!(npc.inventory[0].item, FormId(0x00044444));
        assert_eq!(npc.inventory[0].count, 1);
        assert_eq!(
            npc.ai_packages,
            vec![FormId(0x00055555), FormId(0x00066666)]
        );
    }

    #[test]
    fn test_otft_and_hair_record_parsing() {
        let otft_hdr = RecordHeader {
            type_id: crate::types::REC_OTFT,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00022222),
            vc_info: 0,
            form_version: 0,
            vc_info2: 0,
        };
        let mut inam_data = Vec::new();
        inam_data.extend_from_slice(&0x00044444u32.to_le_bytes());
        inam_data.extend_from_slice(&0x00055555u32.to_le_bytes());

        let otft_subs = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"TestOutfit\0".to_vec(),
            },
            Subrecord {
                type_id: crate::types::SUB_INAM,
                data: inam_data,
            },
        ];

        let otft = OtftRecord::from_record(&otft_hdr, &otft_subs).unwrap();
        assert_eq!(otft.edid, "TestOutfit");
        assert_eq!(otft.inventory, vec![FormId(0x00044444), FormId(0x00055555)]);

        let hair_hdr = RecordHeader {
            type_id: crate::types::REC_HAIR,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00033333),
            vc_info: 0,
            form_version: 0,
            vc_info2: 0,
        };
        let hair_subs = vec![
            Subrecord {
                type_id: SUB_EDID,
                data: b"TestHair\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_MODL,
                data: b"characters\\hair\\hair01.nif\0".to_vec(),
            },
            Subrecord {
                type_id: SUB_DATA,
                data: vec![0x02],
            },
        ];

        let hair = HairRecord::from_record(&hair_hdr, &hair_subs).unwrap();
        assert_eq!(hair.edid, "TestHair");
        assert_eq!(hair.model, "characters\\hair\\hair01.nif");
        assert_eq!(hair.flags, 0x02);
    }
}
