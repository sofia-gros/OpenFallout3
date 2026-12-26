//! # REFR レコード (オブジェクト配置参照)
//!
//! セル空間内に配置された静的・動的オブジェクトの実体参照レコード。
//! 参照元: `references/openmw/components/esm4/loadrefr.hpp`, `loadrefr.cpp`

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, FourCC, SUB_DATA, SUB_EDID, SUB_NAME, SUB_SCRI, SUB_TNAM, SUB_XCNT, SUB_XESP, SUB_XLKR,
    SUB_XLOC, SUB_XLOD, SUB_XMRK, SUB_XOWN, SUB_XPRM, SUB_XRNK, SUB_XSCL, SUB_XTEL,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor};

const SUB_XEZN: FourCC = FourCC(*b"XEZN");
const SUB_XSED: FourCC = FourCC(*b"XSED");

/// ドアのテレポート先遷移情報 (`XTEL` サブレコード)。
///
/// 参照元: `references/openmw/components/esm4/loadrefr.hpp:60-66`, `loadrefr.cpp:103-127`
#[derive(Clone, Debug, PartialEq)]
pub struct TeleportDoor {
    /// 遷移先となる相手側ドアの配置参照 FormID
    pub dest_door: FormId,
    /// 出現位置 [X, Y, Z]
    pub dest_pos: [f32; 3],
    /// 出現姿勢回転 [RotX, RotY, RotZ] (ラジアン単位)
    pub dest_rot: [f32; 3],
    /// ドアフラグ (FO3 では通常 0、TES5 では 0x01: No Alarm 等)
    pub flags: u32,
}

/// ドアやコンテナの施錠設定 (`XLOC` サブレコード)。
///
/// 参照元: `references/openmw/components/esm4/loadrefr.cpp:248-270`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockData {
    /// ロック難易度レベル
    /// (0: Very Easy, 25: Easy, 50: Average, 75: Hard, 100: Very Hard, 255: 要キー/施錠解除不可)
    pub lock_level: u8,
    /// 解錠に必要な鍵アイテムの FormID (存在する場合)
    pub key: Option<FormId>,
    /// 施錠フラグ
    pub flags: u32,
}

/// 親オブジェクトとの連動有効化設定 (`XESP` サブレコード)。
///
/// 参照元: `references/openmw/components/esm4/reference.hpp:39-49`, `loadrefr.cpp:95-101`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnableParent {
    /// 連動親となる配置参照の FormID
    pub parent: FormId,
    /// 連動フラグ (0x01: Inversed = 逆連動, 0x02: PopIn)
    pub flags: u32,
}

/// トリガー体積のプリミティブ形状 (`XPRM` サブレコード、32 バイト)。
///
/// 配置の原点を中心とし、`bounds` を半寸法 (球では半径) とする
/// 判定体積。原典では Havok のファントム形状として生成され、
/// アクターの侵入で配置スクリプトの OnTriggerEnter / OnTrigger /
/// OnTriggerLeave ブロックが発火する。`XMBO` は同じ半寸法の
/// 写し (境界キャッシュ) のため保持しない。
///
/// 実測 (Fallout3.esm 全 REFR センサス、2026-12-18): XPRM を持つ
/// 配置は 4,137 件。種別 1 (箱) 2,576 件、種別 2 (球) 247 件、
/// 種別 3 は 1,314 件で全サンプルが bounds[1] = 1.0 の薄い箱状。
/// 例: CG01DadTrigger 配置 0x0002EA54 は種別 2・半径 69.247。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriggerPrimitive {
    /// 半寸法 [X, Y, Z] (種別 2 の球では全成分が半径と等しい)
    pub bounds: [f32; 3],
    /// プリミティブ種別 (1 = 箱、2 = 球、3 = 薄い箱状)
    pub prim_type: u32,
}

/// 配置参照レコード (`REFR`, `ACHR`, `ACRE`)。
#[derive(Clone, Debug, PartialEq)]
pub struct RefrRecord {
    /// レコード種別 (`REC_REFR`, `REC_ACHR`, `REC_ACRE`)
    pub record_type: FourCC,
    /// この配置インスタンスの一意 FormID
    pub form_id: FormId,
    /// レコードヘッダのフラグ (ビット 0x800 = 初期無効化)。
    pub record_flags: u32,
    /// エディタ用識別名 (EDID, 存在する場合)
    pub edid: String,
    /// 配置対象となるベースオブジェクトの FormID (NAME)
    pub base_object: FormId,
    /// 配置位置 [X, Y, Z] (DATA)
    pub position: [f32; 3],
    /// オイラー角姿勢回転 [RotX, RotY, RotZ] (DATA, ラジアン単位)
    /// 参照元: `references/nifskope/src/gl/glcontroller.cpp:489` (合成順: Rz * Ry * Rx)
    pub rotation: [f32; 3],
    /// 配置スケール倍率 (XSCL, 省略時は 1.0)
    pub scale: f32,
    /// ドアのテレポート先情報 (XTEL, 存在する場合)
    pub teleport: Option<TeleportDoor>,
    /// リンク先参照 (XLKR, 存在する場合)。GetLinkedRef が読む
    /// 配置間の静的リンク (例: 制御ポッド → 連動ドア)。
    pub linked_ref: Option<FormId>,
    /// 施錠情報 (XLOC, 存在する場合)
    pub lock: Option<LockData>,
    /// 連動親設定 (XESP, 存在する場合)
    pub enable_parent: Option<EnableParent>,
    /// マップマーカーフラグ (XMRK)
    pub is_map_marker: bool,
    /// マップマーカー種別 (TNAM)
    pub map_marker_type: Option<u16>,
    /// 所有者 NPC / Faction (XOWN)
    pub owner: Option<FormId>,
    /// 所有ファクションランク (XRNK)
    pub faction_rank: Option<i32>,
    /// 配置スタック個数 (XCNT, アイテム配置時。省略時は 1)
    pub count: i32,
    /// アタッチされたスクリプトの FormID (SCRI, 存在する場合)
    pub script: Option<FormId>,
    /// トリガー体積のプリミティブ形状 (XPRM, 存在する場合)
    pub primitive: Option<TriggerPrimitive>,
    /// LOD データ (XLOD, 12 バイト = f32 × 3, Phase 10c)。
    /// 遠方 LOD とのフェード距離パラメータ。個別要素の意味は
    /// [0] がフェード開始側の距離であること以外は未確定 = 名前付きシーム
    /// として生値を保持する。
    pub lod_data: Option<[f32; 3]>,
    /// エンカウンターゾーン参照 (XEZN, 存在する場合)
    pub encounter_zone: Option<FormId>,
    /// レベルド生成シード (XSED, 存在する場合)
    pub leveled_seed: Option<u8>,
    /// 未解釈サブレコード (XPRD/XPPA 巡回情報等) のロスレス保持
    pub unknown_subrecords: Vec<Subrecord>,
}

impl RefrRecord {
    /// 初期状態で無効化されているか (レコードフラグのビット 0x800)。
    /// 無効化された配置は原典では描画・衝突・作動の対象にならない。
    pub fn initially_disabled(&self) -> bool {
        self.record_flags & 0x800 != 0
    }

    /// サブレコード列から RefrRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut base_object = FormId(0);
        let mut position = [0.0f32; 3];
        let mut rotation = [0.0f32; 3];
        let mut scale = 1.0f32;
        let mut teleport = None;
        let mut linked_ref = None;
        let mut lock = None;
        let mut enable_parent = None;
        let mut is_map_marker = false;
        let mut map_marker_type = None;
        let mut owner = None;
        let mut faction_rank = None;
        let mut count = 1;
        let mut script = None;
        let mut primitive = None;
        let mut lod_data = None;
        let mut encounter_zone = None;
        let mut leveled_seed = None;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => {
                    edid = sub.as_string();
                }
                SUB_NAME => {
                    if let Ok(id) = sub.as_form_id() {
                        base_object = id;
                    }
                }
                SUB_DATA => {
                    if let Ok((pos, rot)) = sub.as_pos_rot() {
                        position = pos;
                        rotation = rot;
                    }
                }
                SUB_XLOD => {
                    if sub.data.len() >= 12 {
                        let mut cursor = Cursor::new(&sub.data);
                        let a = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                        let b = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                        let c = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                        lod_data = Some([a, b, c]);
                    }
                }
                SUB_XSCL => {
                    if let Ok(s) = sub.as_f32() {
                        scale = s;
                    }
                }
                SUB_XTEL => {
                    // 参照元: references/openmw/components/esm4/loadrefr.cpp:103-127
                    if sub.data.len() >= 28 {
                        let mut cursor = Cursor::new(&sub.data);
                        if let Ok(dest_id) = cursor.read_u32::<LittleEndian>() {
                            let px = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                            let py = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                            let pz = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                            let rx = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                            let ry = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                            let rz = cursor.read_f32::<LittleEndian>().unwrap_or(0.0);
                            let flags = if sub.data.len() >= 32 {
                                cursor.read_u32::<LittleEndian>().unwrap_or(0)
                            } else {
                                0
                            };
                            teleport = Some(TeleportDoor {
                                dest_door: FormId(dest_id),
                                dest_pos: [px, py, pz],
                                dest_rot: [rx, ry, rz],
                                flags,
                            });
                        }
                    }
                }
                SUB_XLKR => {
                    if let Ok(id) = sub.as_form_id() {
                        linked_ref = Some(id);
                    }
                }
                SUB_XLOC => {
                    // 参照元: references/openmw/components/esm4/loadrefr.cpp:248-270
                    if sub.data.len() >= 8 {
                        let lock_level = sub.data[0];
                        let key_id = u32::from_le_bytes([
                            sub.data[4],
                            sub.data[5],
                            sub.data[6],
                            sub.data[7],
                        ]);
                        let key = if key_id != 0 {
                            Some(FormId(key_id))
                        } else {
                            None
                        };
                        let flags = if sub.data.len() >= 12 {
                            u32::from_le_bytes([
                                sub.data[8],
                                sub.data[9],
                                sub.data[10],
                                sub.data[11],
                            ])
                        } else {
                            0
                        };
                        lock = Some(LockData {
                            lock_level,
                            key,
                            flags,
                        });
                    }
                }
                SUB_XESP => {
                    // 参照元: references/openmw/components/esm4/reference.hpp:39-49
                    if sub.data.len() >= 8 {
                        let parent_id = u32::from_le_bytes([
                            sub.data[0],
                            sub.data[1],
                            sub.data[2],
                            sub.data[3],
                        ]);
                        let flags = u32::from_le_bytes([
                            sub.data[4],
                            sub.data[5],
                            sub.data[6],
                            sub.data[7],
                        ]);
                        enable_parent = Some(EnableParent {
                            parent: FormId(parent_id),
                            flags,
                        });
                    }
                }
                SUB_XMRK => {
                    is_map_marker = true;
                }
                SUB_TNAM => {
                    if let Ok(t) = sub.as_u16() {
                        map_marker_type = Some(t);
                    }
                }
                SUB_XOWN => {
                    if let Ok(id) = sub.as_form_id() {
                        owner = Some(id);
                    }
                }
                SUB_XRNK => {
                    if let Ok(r) = sub.as_i32() {
                        faction_rank = Some(r);
                    }
                }
                SUB_XCNT => {
                    if let Ok(c) = sub.as_i32() {
                        count = c;
                    }
                }
                SUB_SCRI => {
                    if let Ok(id) = sub.as_form_id() {
                        script = Some(id);
                    }
                }
                SUB_XPRM => {
                    // 32 バイト: 半寸法 f32×3、色 f32×3 (編集表示用)、
                    // 未同定 f32、種別 u32 (オフセット 28)。
                    if sub.data.len() >= 32 {
                        let mut cur = Cursor::new(&sub.data[..]);
                        let mut bounds = [0.0f32; 3];
                        for b in &mut bounds {
                            *b = cur.read_f32::<LittleEndian>()?;
                        }
                        cur.set_position(28);
                        let prim_type = cur.read_u32::<LittleEndian>()?;
                        primitive = Some(TriggerPrimitive { bounds, prim_type });
                    }
                }
                SUB_XEZN => {
                    if let Ok(id) = sub.as_form_id() {
                        encounter_zone = Some(id);
                    }
                }
                SUB_XSED => {
                    if !sub.data.is_empty() {
                        leveled_seed = Some(sub.data[0]);
                    }
                }
                _ => {
                    unknown_subrecords.push(sub.clone());
                }
            }
        }

        Ok(RefrRecord {
            record_type: header.type_id,
            form_id: header.form_id,
            record_flags: header.flags,
            edid,
            base_object,
            position,
            rotation,
            scale,
            teleport,
            linked_ref,
            lock,
            enable_parent,
            is_map_marker,
            map_marker_type,
            owner,
            faction_rank,
            count,
            script,
            primitive,
            lod_data,
            encounter_zone,
            leveled_seed,
            unknown_subrecords,
        })
    }
}
