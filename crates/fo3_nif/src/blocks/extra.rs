//! # NIF 追加データ (ExtraData) ブロック定義
//!
//! 参照元:
//! - `references/nifxml/nif.xml:L3220` (`NiExtraData`)
//! - `references/nifxml/nif.xml:L4264` (`NiFloatExtraData`)
//! - `references/nifxml/nif.xml:L4293` (`NiIntegerExtraData`)
//! - `references/nifxml/nif.xml:L4298` (`BSXFlags`)
//! - `references/nifxml/nif.xml:L5163` (`NiStringExtraData`)
//! - `references/nifxml/nif.xml:L3932` (`BSBound`)

use crate::types::Vector3;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Read};

/// 文字列追加データブロック。
///
/// 参照元: `references/nifxml/nif.xml:L5163` (`NiStringExtraData`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiStringExtraData {
    /// エクストラデータ名（文字列プールインデックス）
    pub name_index: u32,
    /// 格納されている文字列（文字列プールインデックス）
    pub string_data_index: u32,
}

/// `NiStringExtraData::read_with_version` の結果。旧バージョン形式では
/// 名前・文字列とも固定文字列として格納されるため、その場合は読み取った
/// 文字列をこちらで返す。
pub struct NiStringExtraDataRead {
    pub data: NiStringExtraData,
    pub legacy_name: Option<String>,
    pub legacy_string: Option<String>,
}

fn read_legacy_fixed_string<R: Read>(reader: &mut R) -> io::Result<String> {
    let len = reader.read_u32::<LittleEndian>()? as usize;
    if len > 1_048_576 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("legacy string too long: {}", len),
        ));
    }
    let mut bytes = vec![0u8; len];
    reader.read_exact(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

impl NiStringExtraData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self::read_with_version(reader, 0x1402_0007)?.data)
    }

    /// 正典の LoadBinary のバージョン分岐に従う読み取り。
    /// 基底 (NiExtraData) の読み取りが名前を解決し、その後で文字列を
    /// バージョン < 0x14010001 では固定文字列、それ以外では文字列テーブル
    /// 参照として読む。基底の旧バージョン経路 (< 0x0500000b) では個数だけを
    /// 読み、名前はリンクフェーズで解決されるためここでは読まない。
    pub fn read_with_version<R: Read>(
        reader: &mut R,
        version: u32,
    ) -> io::Result<NiStringExtraDataRead> {
        if version < 0x0500_000b {
            let _legacy_count = reader.read_u32::<LittleEndian>()?;
            let legacy_string = Some(read_legacy_fixed_string(reader)?);
            return Ok(NiStringExtraDataRead {
                data: NiStringExtraData {
                    name_index: 0,
                    string_data_index: 0,
                },
                legacy_name: None,
                legacy_string,
            });
        }
        let (name_index, legacy_name) = if version < 0x1401_0001 {
            (0, Some(read_legacy_fixed_string(reader)?))
        } else {
            (reader.read_u32::<LittleEndian>()?, None)
        };
        let (string_data_index, legacy_string) = if version < 0x1401_0001 {
            (0, Some(read_legacy_fixed_string(reader)?))
        } else {
            (reader.read_u32::<LittleEndian>()?, None)
        };
        Ok(NiStringExtraDataRead {
            data: NiStringExtraData {
                name_index,
                string_data_index,
            },
            legacy_name,
            legacy_string,
        })
    }
}

/// 整数追加データブロック。
///
/// 参照元: `references/nifxml/nif.xml:L4293` (`NiIntegerExtraData`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiIntegerExtraData {
    /// エクストラデータ名（文字列プールインデックス）
    pub name_index: u32,
    /// 整数値
    pub integer_data: u32,
}

impl NiIntegerExtraData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let integer_data = reader.read_u32::<LittleEndian>()?;
        Ok(NiIntegerExtraData {
            name_index,
            integer_data,
        })
    }
}

/// Bethesda 固有の物理・アニメーション・機能制御フラグブロック。
///
/// 参照元: `references/nifxml/nif.xml:L4298` (`BSXFlags`)
#[derive(Clone, Debug, PartialEq)]
pub struct BSXFlags {
    /// エクストラデータ名（文字列プールインデックス）
    pub name_index: u32,
    /// ビットフラグ
    pub flags: u32,
}

impl BSXFlags {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let flags = reader.read_u32::<LittleEndian>()?;
        Ok(BSXFlags { name_index, flags })
    }

    /// Havok 物理シミュレーションが有効か判定 (Bit 0)
    #[inline]
    pub fn has_havok(&self) -> bool {
        (self.flags & 0x0001) != 0
    }

    /// コリジョン判定が有効か判定 (Bit 1)
    #[inline]
    pub fn has_collision(&self) -> bool {
        (self.flags & 0x0002) != 0
    }

    /// スケルトン NIF か判定 (Bit 2)
    #[inline]
    pub fn is_skeleton(&self) -> bool {
        (self.flags & 0x0004) != 0
    }

    /// アニメーションが有効か判定 (Bit 3)
    #[inline]
    pub fn has_animation(&self) -> bool {
        (self.flags & 0x0008) != 0
    }

    /// エディタマーカーが存在するか判定 (Bit 5)
    #[inline]
    pub fn has_editor_markers(&self) -> bool {
        (self.flags & 0x0020) != 0
    }

    /// 動的 (Dynamic) オブジェクトか判定 (Bit 6)
    #[inline]
    pub fn is_dynamic(&self) -> bool {
        (self.flags & 0x0040) != 0
    }
}

/// 浮動小数点数追加データブロック。
///
/// 参照元: `references/nifxml/nif.xml:L4264` (`NiFloatExtraData`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiFloatExtraData {
    /// エクストラデータ名（文字列プールインデックス）
    pub name_index: u32,
    /// 浮動小数点数値
    pub float_data: f32,
}

impl NiFloatExtraData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let float_data = reader.read_f32::<LittleEndian>()?;
        Ok(NiFloatExtraData {
            name_index,
            float_data,
        })
    }
}

/// Bethesda 固有のバウンディングボックスブロック。
///
/// 参照元: `references/nifxml/nif.xml:L3932` (`BSBound`)
#[derive(Clone, Debug, PartialEq)]
pub struct BSBound {
    /// エクストラデータ名（文字列プールインデックス）
    pub name_index: u32,
    /// バウンディングボックス中心座標
    pub center: Vector3,
    /// バウンディングボックスのハーフエクステント（中心からの半分の幅・高さ・奥行き）
    pub dimensions: Vector3,
}

impl BSBound {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let center = Vector3::read(reader)?;
        let dimensions = Vector3::read(reader)?;
        Ok(BSBound {
            name_index,
            center,
            dimensions,
        })
    }
}

/// テキストキー 1 エントリ (`NiTextKey`, v20.2.0.7 文字列テーブル形式)。
/// 参照: `OpenFallout3-source/src/gamebryo2.2/corelibs/nianimation/nitextkey.cpp:6-14`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NiTextKey {
    /// キー時刻 (秒)
    pub time: f32,
    /// 文字列テーブルインデックス (`NiFixedString`)
    pub value_index: u32,
}

/// アニメーションイベント用テキストキー配列 (`NiTextKeyExtraData`; 07節 U6 是正)。
/// 参照: `OpenFallout3-source/src/gamebryo2.2/corelibs/nianimation/nitextkeyextradata.cpp:547-553`
#[derive(Clone, Debug, PartialEq)]
pub struct NiTextKeyExtraData {
    /// エクストラデータ名 (文字列プールインデックス)
    pub name_index: u32,
    /// テキストキー列
    pub keys: Vec<NiTextKey>,
}

impl NiTextKeyExtraData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let count = reader.read_u32::<LittleEndian>()? as usize;
        if count > 65_536 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "NiTextKeyExtraData count out of range",
            ));
        }
        let mut keys = Vec::with_capacity(count);
        for _ in 0..count {
            let time = reader.read_f32::<LittleEndian>()?;
            let value_index = reader.read_u32::<LittleEndian>()?;
            keys.push(NiTextKey { time, value_index });
        }
        Ok(Self { name_index, keys })
    }
}

/// 任意バイナリ追加データ (`NiBinaryExtraData`; 07節 U6 是正)。
/// 参照: `OpenFallout3-source/src/gamebryo2.2/corelibs/nimain/nibinaryextradata.cpp:89-97`
#[derive(Clone, Debug, PartialEq)]
pub struct NiBinaryExtraData {
    /// エクストラデータ名 (文字列プールインデックス)
    pub name_index: u32,
    /// 生バイト列
    pub data: Vec<u8>,
}

impl NiBinaryExtraData {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let size = reader.read_u32::<LittleEndian>()? as usize;
        if size > 16 * 1024 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "NiBinaryExtraData size out of range",
            ));
        }
        let mut data = vec![0u8; size];
        if size > 0 {
            reader.read_exact(&mut data)?;
        }
        Ok(Self { name_index, data })
    }
}

/// マルチバウンド参照コンテナ (`BSMultiBound`; 07節 U6 是正)。
/// 参照: `OpenFallout3-source/src/f3staging/f3blk_00aa0000_o2.cpp:5166-5174`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BSMultiBound {
    /// 内包形状 (`BSMultiBoundAABB` / `BSMultiBoundSphere`) のブロック参照
    pub data_ref: i32,
}

impl BSMultiBound {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let data_ref = reader.read_i32::<LittleEndian>()?;
        Ok(Self { data_ref })
    }
}

/// 軸平行境界箱 (`BSMultiBoundAABB`; 07節 U6 是正)。
/// 参照: `OpenFallout3-source/src/f3staging/f3blk_00aa0000_o2.cpp:5154-5160`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BSMultiBoundAABB {
    pub position: Vector3,
    pub extent: Vector3,
}

impl BSMultiBoundAABB {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let position = Vector3::read(reader)?;
        let extent = Vector3::read(reader)?;
        Ok(Self { position, extent })
    }
}

/// 境界球 (`BSMultiBoundSphere`; 07節 U6 是正)。
/// 参照: `OpenFallout3-source/src/f3staging/f3blk_00aa0000_o2.cpp:5176-5182`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BSMultiBoundSphere {
    pub center: Vector3,
    pub radius: f32,
}

impl BSMultiBoundSphere {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let center = Vector3::read(reader)?;
        let radius = reader.read_f32::<LittleEndian>()?;
        Ok(Self { center, radius })
    }
}

/// 家具マーカーの個別着席・操作位置 (`FurniturePosition`)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FurniturePosition {
    /// 家具ローカル空間での着席/操作オフセット座標 (GU)
    pub offset: Vector3,
    /// 向き (ミリラジアン: 原典 `FUN_004ec140` / `FUN_00568650`, `DAT_00db8c48 = 1000.0`)
    pub orientation: u16,
    /// 進入方向ビットマスク 1 (前/後/左/右/上)
    pub position_ref_1: u8,
    /// 進入方向ビットマスク 2
    pub position_ref_2: u8,
}

impl FurniturePosition {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let offset = Vector3::read(reader)?;
        let orientation = reader.read_u16::<LittleEndian>()?;
        let position_ref_1 = reader.read_u8()?;
        let position_ref_2 = reader.read_u8()?;
        Ok(Self {
            offset,
            orientation,
            position_ref_1,
            position_ref_2,
        })
    }

    /// 向きをラジアン角へ変換する (原典 `FUN_00568650`: `orientation / 1000.0`)。
    pub fn orientation_radians(&self) -> f32 {
        self.orientation as f32 * 0.001
    }
}

/// 家具着席/操作マーカー拡張データ (`BSFurnitureMarker`)。
#[derive(Clone, Debug, PartialEq)]
pub struct BSFurnitureMarker {
    pub name_index: u32,
    pub positions: Vec<FurniturePosition>,
}

impl BSFurnitureMarker {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let name_index = reader.read_u32::<LittleEndian>()?;
        let num_positions = reader.read_u32::<LittleEndian>()? as usize;
        if num_positions > 64 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "BSFurnitureMarker num_positions out of range",
            ));
        }
        let mut positions = Vec::with_capacity(num_positions);
        for _ in 0..num_positions {
            positions.push(FurniturePosition::read(reader)?);
        }
        Ok(Self {
            name_index,
            positions,
        })
    }
}
