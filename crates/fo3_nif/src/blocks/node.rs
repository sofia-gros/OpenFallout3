//! # NIF ノード階層ブロック
//!
//! 参照元:
//! - `references/nifxml/nif.xml:L3359` (`NiObjectNET`)
//! - `references/nifxml/nif.xml:L3440` (`NiAVObject`)
//! - `references/nifxml/nif.xml:L4384` (`NiNode`)
//! - `references/nifxml/nif.xml:L6131` (`BSFadeNode`)

use crate::types::{Matrix33, Vector3};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Read};

/// 名前や追加データを持つオブジェクトの共通基底。
///
/// 参照元: `references/nifxml/nif.xml:L3359` (`NiObjectNET`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiObjectNET {
    /// オブジェクト名（グローバル文字列プールへのインデックス）
    pub name_index: u32,
    /// 追加データオブジェクトへの参照リスト
    pub extra_data_list: Vec<i32>,
    /// コントローラーオブジェクトへの参照 (-1 は None)
    pub controller: i32,
}

/// `NiObjectNET::read_with_version` の結果。旧バージョン形式では名前が
/// 文字列テーブル参照ではなく固定文字列として格納されるため、その場合は
/// 読み取った名前文字列をこちらで返す。
pub struct NiObjectNetRead {
    pub net: NiObjectNET,
    pub legacy_name: Option<String>,
}

impl NiObjectNET {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self::read_with_version(reader, 0x1402_0007)?.net)
    }

    /// 正典の LoadBinary のバージョン分岐に従う読み取り。
    /// - 名前: バージョン < 0x14010001 では固定文字列 (長さ + バイト列)、
    ///   それ以外では文字列テーブル参照 (u32)。
    /// - 追加データ個数: バージョン < 0x0500000b では読まず (個数はリンク
    ///   フェーズで解決される)、それ以外でのみ u32 を読む。
    pub fn read_with_version<R: Read>(reader: &mut R, version: u32) -> io::Result<NiObjectNetRead> {
        let (name_index, legacy_name) = if version < 0x1401_0001 {
            let len = reader.read_u32::<LittleEndian>()? as usize;
            if len > 1_048_576 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("legacy name too long: {}", len),
                ));
            }
            let mut bytes = vec![0u8; len];
            reader.read_exact(&mut bytes)?;
            (0, Some(String::from_utf8_lossy(&bytes).into_owned()))
        } else {
            (reader.read_u32::<LittleEndian>()?, None)
        };
        if version < 0x0500_000b {
            return Ok(NiObjectNetRead {
                net: NiObjectNET {
                    name_index,
                    extra_data_list: Vec::new(),
                    controller: -1,
                },
                legacy_name,
            });
        }
        let num_extra = reader.read_u32::<LittleEndian>()? as usize;
        if num_extra > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("num_extra too large: {}", num_extra),
            ));
        }
        let mut extra_data_list = Vec::with_capacity(num_extra);
        for _ in 0..num_extra {
            extra_data_list.push(reader.read_i32::<LittleEndian>()?);
        }
        let controller = reader.read_i32::<LittleEndian>()?;

        Ok(NiObjectNetRead {
            net: NiObjectNET {
                name_index,
                extra_data_list,
                controller,
            },
            legacy_name,
        })
    }
}

/// シーングラフに配置可能な視覚オブジェクトの基底。
///
/// 参照元: `references/nifxml/nif.xml:L3440` (`NiAVObject`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiAVObject {
    pub net: NiObjectNET,
    /// 基本フラグ (Fallout 3 では u32)
    pub flags: u32,
    /// ローカル平行移動ベクトル
    pub translation: Vector3,
    /// ローカル回転行列
    pub rotation: Matrix33,
    /// ローカル均等スケール
    pub scale: f32,
    /// アタッチされているプロパティ（マテリアル、アルファ等）への参照リスト
    pub properties: Vec<i32>,
    /// コリジョンオブジェクトへの参照 (-1 は None)
    pub collision_object: i32,
}

impl NiAVObject {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let net = NiObjectNET::read(reader)?;
        let flags = reader.read_u32::<LittleEndian>()?;
        let translation = Vector3::read(reader)?;
        let rotation = Matrix33::read(reader)?;
        let scale = reader.read_f32::<LittleEndian>()?;

        let num_properties = reader.read_u32::<LittleEndian>()? as usize;
        if num_properties > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("num_properties too large: {}", num_properties),
            ));
        }
        let mut properties = Vec::with_capacity(num_properties);
        for _ in 0..num_properties {
            properties.push(reader.read_i32::<LittleEndian>()?);
        }

        let collision_object = reader.read_i32::<LittleEndian>()?;

        Ok(NiAVObject {
            net,
            flags,
            translation,
            rotation,
            scale,
            properties,
            collision_object,
        })
    }
}

/// 子ノードを持つ階層グループノード。
///
/// 参照元: `references/nifxml/nif.xml:L4384` (`NiNode`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiNode {
    pub av: NiAVObject,
    /// 子ノードへの参照リスト
    pub children: Vec<i32>,
    /// ダイナミックエフェクト（ライト等）への参照リスト
    pub effects: Vec<i32>,
}

impl NiNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let av = NiAVObject::read(reader)?;

        let num_children = reader.read_u32::<LittleEndian>()? as usize;
        if num_children > 65536 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("num_children too large: {}", num_children),
            ));
        }
        let mut children = Vec::with_capacity(num_children);
        for _ in 0..num_children {
            children.push(reader.read_i32::<LittleEndian>()?);
        }

        let num_effects = reader.read_u32::<LittleEndian>()? as usize;
        if num_effects > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("num_effects too large: {}", num_effects),
            ));
        }
        let mut effects = Vec::with_capacity(num_effects);
        for _ in 0..num_effects {
            effects.push(reader.read_i32::<LittleEndian>()?);
        }

        Ok(NiNode {
            av,
            children,
            effects,
        })
    }
}

/// Bethesda 固有の距離フェード制御ノード。
/// バイナリ構造は `NiNode` と完全に同一。
///
/// 参照元: `references/nifxml/nif.xml:L6131` (`BSFadeNode`)
#[derive(Clone, Debug, PartialEq)]
pub struct BSFadeNode {
    pub node: NiNode,
}

impl BSFadeNode {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let node = NiNode::read(reader)?;
        Ok(BSFadeNode { node })
    }
}
