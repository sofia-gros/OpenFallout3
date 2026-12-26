//! # NIF ノード階層ブロック
//!
//! 参照元:
//! - `references/nifxml/nif.xml:L3359` (`NiObjectNET`)
//! - `references/nifxml/nif.xml:L3440` (`NiAVObject`)
//! - `references/nifxml/nif.xml:L4384` (`NiNode`)
//! - `references/nifxml/nif.xml:L6131` (`BSFadeNode`)

use crate::types::{Matrix33, Vector3};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{self, Read, Write};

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

/// 旧バージョンのコリジョン読み込み要求。
/// バージョン 0x05000013 未満のストリームでは、コリジョンはリンクではなく
/// 旧形式データとして現れる。読み込み側はこの要求を受けて旧形式コリジョンを構築する。
#[derive(Clone, Debug, PartialEq)]
pub struct LegacyCollisionRequest {
    /// 旧形式コリジョンモード (フラグビット 1..3 から抽出)
    pub mode: u16,
    /// 有効フラグ
    pub enabled: bool,
    /// 旧形式の平行移動ベクトル
    pub legacy_translation: Vector3,
    /// バージョン変換が必要かどうか (0x0a000106 未満)
    pub convert_requested: bool,
}

impl NiAVObject {
    /// Fallout 3 形式 (バージョン 0x14020007) として読み込む。
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let (object, _legacy, _legacy_flags) =
            Self::read_streamed(reader, 0x14020007, 28, "")?;
        Ok(object)
    }

    /// バージョンとフォーマットを指定して読み込む (バイナリストリームの LoadBinary 相当)。
    ///
    /// 読み込み順序とフラグ処理:
    /// - フォーマット 28 未満ではフラグは u16、それ以外は u32
    /// - バージョン 0x0401000b / 0x0401000c / 0x05000001 未満ではフラグビットを再配置
    /// - 平行移動、回転、スケールの順に読み込む
    /// - バージョン 0x05000013 未満では旧形式コリジョン分岐 (旧平行移動、
    ///   プロパティリスト、有効フラグの順) を通る
    /// - それ以外ではプロパティリストとコリジョンリンクを読み込む
    /// - バージョン 0x0a000102 未満では旧フラグを返し、フラグを 0x3f に制限
    /// - バージョン 0x14000004 未満ではビット 0x40 をクリア
    /// - 最後にフラグを (flags & !0x10) | 0x8000e に正規化する
    ///
    /// 戻り値は (オブジェクト, 旧形式コリジョン要求, 旧フラグ) 。
    pub fn read_streamed<R: Read>(
        reader: &mut R,
        version: u32,
        format: u32,
        type_name: &str,
    ) -> io::Result<(Self, Option<LegacyCollisionRequest>, u16)> {
        let net = NiObjectNET::read(reader)?;

        let mut flags: u32 = if format < 28 {
            reader.read_u16::<LittleEndian>()? as u32
        } else {
            reader.read_u32::<LittleEndian>()?
        };
        if version < 0x0401000b {
            let low = flags as u16;
            flags = (flags & !7) << 1;
            flags |= (low & 7) as u32;
        }
        if version < 0x0401000c {
            let low = flags as u16;
            flags <<= 4;
            flags &= !0xff;
            flags &= !0x80;
            flags |= (low & 15) as u32;
            flags |= 0x70;
        }
        if version < 0x05000001 {
            let low = flags as u16;
            flags = (flags & !255) << 1;
            flags |= (low as u8) as u32;
        }

        let translation = Vector3::read(reader)?;
        let rotation = Matrix33::read(reader)?;
        let scale = reader.read_f32::<LittleEndian>()?;

        let mut legacy_request: Option<LegacyCollisionRequest> = None;
        let mut collision_object: i32 = -1;
        let properties: Vec<i32>;
        if version < 0x05000013 {
            let mut mode = (flags >> 1) & 7;
            let low = flags as u16;
            flags = (flags >> 3) & 0xfffe;
            flags |= (low & 1) as u32;
            let old_translation = Vector3::read(reader)?;
            properties = Self::read_property_list(reader)?;
            let enabled = if version < 0x04010000 {
                reader.read_u32::<LittleEndian>()? != 0
            } else {
                reader.read_u8()? != 0
            };
            if type_name == "NiCollisionSwitch" && ((flags >> 3) as u8 & 1) == 0 {
                mode = 4;
            }
            let zero = Vector3 { x: 0.0, y: 0.0, z: 0.0 };
            if enabled || old_translation != zero || mode != 2 {
                legacy_request = Some(LegacyCollisionRequest {
                    mode: mode as u16,
                    enabled,
                    legacy_translation: old_translation,
                    convert_requested: false,
                });
            }
        } else {
            properties = Self::read_property_list(reader)?;
            collision_object = reader.read_i32::<LittleEndian>()?;
        }

        let mut legacy_flags: u16 = 0;
        if version < 0x0a000102 {
            legacy_flags = flags as u16;
            flags &= 0x3f;
        }
        if version < 0x0a000106 {
            if let Some(request) = &mut legacy_request {
                request.convert_requested = true;
            }
        }
        if version < 0x14000004 {
            flags &= !0x40;
        }
        flags = (flags & !0x10) | 0x8000e;

        Ok((
            NiAVObject {
                net,
                flags,
                translation,
                rotation,
                scale,
                properties,
                collision_object,
            },
            legacy_request,
            legacy_flags,
        ))
    }

    /// プロパティ参照リスト (件数 + i32 参照列) を読み込む。
    fn read_property_list<R: Read>(reader: &mut R) -> io::Result<Vec<i32>> {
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
        Ok(properties)
    }

    /// バイナリストリーム形式で書き出す (SaveBinary 相当)。
    ///
    /// 順序: 基底リンク (名前、追加データ列、コントローラー)、フラグ、
    /// 平行移動、回転、スケール、プロパティリンク (リスト逆順)、コリジョンリンク。
    /// `link_id` はブロック参照をリンク ID に変換する (負値は無効リンク)。
    pub fn write_binary<W: Write>(
        &self,
        writer: &mut W,
        link_id: &dyn Fn(i32) -> u32,
    ) -> io::Result<()> {
        writer.write_u32::<LittleEndian>(self.net.name_index)?;
        writer.write_u32::<LittleEndian>(self.net.extra_data_list.len() as u32)?;
        for &extra in &self.net.extra_data_list {
            writer.write_u32::<LittleEndian>(link_id(extra))?;
        }
        writer.write_u32::<LittleEndian>(link_id(self.net.controller))?;
        writer.write_u32::<LittleEndian>(self.flags)?;
        writer.write_f32::<LittleEndian>(self.translation.x)?;
        writer.write_f32::<LittleEndian>(self.translation.y)?;
        writer.write_f32::<LittleEndian>(self.translation.z)?;
        for row in &self.rotation.m {
            for value in row {
                writer.write_f32::<LittleEndian>(*value)?;
            }
        }
        writer.write_f32::<LittleEndian>(self.scale)?;
        writer.write_u32::<LittleEndian>(self.properties.len() as u32)?;
        for &property in self.properties.iter().rev() {
            writer.write_u32::<LittleEndian>(link_id(property))?;
        }
        writer.write_u32::<LittleEndian>(link_id(self.collision_object))?;
        Ok(())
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
        let mut av = NiAVObject::read(reader)?;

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

        // 子とエフェクトの件数を読み終えた後、フラグビット 0x00200000 をクリアする
        av.flags &= !0x0020_0000;

        Ok(NiNode {
            av,
            children,
            effects,
        })
    }

    /// バージョンを指定して読み込む (子リンク解決フェーズ相当)。
    ///
    /// 基底オブジェクトを読み、子の件数と子リンクを読み込む。
    /// エフェクトは件数と参照列を読み込んで破棄する。
    /// バージョン 0x05000013 以上ではコントローラーリンクも読み込む。
    /// 子とエフェクトを読み終えた後、フラグビット 0x00200000 をクリアする。
    pub fn read_streamed<R: Read>(
        reader: &mut R,
        version: u32,
        format: u32,
        type_name: &str,
    ) -> io::Result<(Self, i32)> {
        let (mut av, _legacy, _legacy_flags) =
            NiAVObject::read_streamed(reader, version, format, type_name)?;

        let num_children = reader.read_u32::<LittleEndian>()? as usize;
        let mut children = Vec::with_capacity(num_children);
        for _ in 0..num_children {
            children.push(reader.read_i32::<LittleEndian>()?);
        }

        // エフェクトは件数と参照列を読み込んで破棄する
        let num_effects = reader.read_u32::<LittleEndian>()? as usize;
        for _ in 0..num_effects {
            reader.read_i32::<LittleEndian>()?;
        }

        // 子とエフェクトを読み終えた後、フラグビット 0x00200000 をクリアする
        av.flags &= !0x0020_0000;

        let mut controller_link = av.net.controller;
        if version >= 0x05000013 {
            controller_link = reader.read_i32::<LittleEndian>()?;
        }

        Ok((
            NiNode {
                av,
                children,
                effects: Vec::new(),
            },
            controller_link,
        ))
    }

    /// バイナリストリーム形式で書き出す (SaveBinary 相当)。
    ///
    /// 基底の書き出しに続き、子の件数、各子のリンク、最後に 0 (エフェクト件数) を書く。
    pub fn write_binary<W: Write>(
        &self,
        writer: &mut W,
        link_id: &dyn Fn(i32) -> u32,
    ) -> io::Result<()> {
        self.av.write_binary(writer, link_id)?;
        writer.write_u32::<LittleEndian>(self.children.len() as u32)?;
        for &child in &self.children {
            writer.write_u32::<LittleEndian>(link_id(child))?;
        }
        writer.write_u32::<LittleEndian>(0)?;
        Ok(())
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

/// カメラノード (`NiCamera`, Gamebryo 2.6 `NiCamera::LoadBinary`)。
#[derive(Clone, Debug, PartialEq)]
pub struct NiCamera {
    pub av: NiAVObject,
    pub camera_flags: u16,
    pub frustum_left: f32,
    pub frustum_right: f32,
    pub frustum_top: f32,
    pub frustum_bottom: f32,
    pub frustum_near: f32,
    pub frustum_far: f32,
    pub use_orthographic_projection: bool,
    pub viewport_left: f32,
    pub viewport_right: f32,
    pub viewport_top: f32,
    pub viewport_bottom: f32,
    pub lod_adjust: f32,
    pub scene_link: i32,
    pub num_screen_polygons: u32,
}

impl NiCamera {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let av = NiAVObject::read(reader)?;
        let camera_flags = reader.read_u16::<LittleEndian>()?;
        let frustum_left = reader.read_f32::<LittleEndian>()?;
        let frustum_right = reader.read_f32::<LittleEndian>()?;
        let frustum_top = reader.read_f32::<LittleEndian>()?;
        let frustum_bottom = reader.read_f32::<LittleEndian>()?;
        let frustum_near = reader.read_f32::<LittleEndian>()?;
        let frustum_far = reader.read_f32::<LittleEndian>()?;
        let use_orthographic_projection = reader.read_u8()? != 0;
        let viewport_left = reader.read_f32::<LittleEndian>()?;
        let viewport_right = reader.read_f32::<LittleEndian>()?;
        let viewport_top = reader.read_f32::<LittleEndian>()?;
        let viewport_bottom = reader.read_f32::<LittleEndian>()?;
        let lod_adjust = reader.read_f32::<LittleEndian>()?;
        let scene_link = reader.read_i32::<LittleEndian>()?;
        let num_screen_polygons = reader.read_u32::<LittleEndian>()?;
        Ok(Self {
            av,
            camera_flags,
            frustum_left,
            frustum_right,
            frustum_top,
            frustum_bottom,
            frustum_near,
            frustum_far,
            use_orthographic_projection,
            viewport_left,
            viewport_right,
            viewport_top,
            viewport_bottom,
            lod_adjust,
            scene_link,
            num_screen_polygons,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn av_bytes(flags: u32) -> Vec<u8> {
        let mut data = Vec::new();
        // NiObjectNET: name_index, num_extra, controller
        data.write_u32::<LittleEndian>(0).unwrap();
        data.write_u32::<LittleEndian>(0).unwrap();
        data.write_i32::<LittleEndian>(-1).unwrap();
        data.write_u32::<LittleEndian>(flags).unwrap();
        // translation
        for _ in 0..3 { data.write_f32::<LittleEndian>(0.0).unwrap(); }
        // rotation (identity)
        for i in 0..9 { data.write_f32::<LittleEndian>(if i % 4 == 0 { 1.0 } else { 0.0 }).unwrap(); }
        // scale
        data.write_f32::<LittleEndian>(1.0).unwrap();
        // num_properties, collision_object
        data.write_u32::<LittleEndian>(0).unwrap();
        data.write_i32::<LittleEndian>(-1).unwrap();
        data
    }

    #[test]
    fn av_read_normalizes_flags() {
        let mut cursor = Cursor::new(av_bytes(0xffff_ffff));
        let object = NiAVObject::read(&mut cursor).unwrap();
        // (0xffffffff & !0x10) | 0x8000e
        assert_eq!(object.flags, 0xffff_ffef);
    }

    #[test]
    fn av_read_streamed_legacy_flag_remap() {
        // version 0x0401000a, format 27 (flags are u16)
        let mut data = Vec::new();
        data.write_u32::<LittleEndian>(0).unwrap();
        data.write_u32::<LittleEndian>(0).unwrap();
        data.write_i32::<LittleEndian>(-1).unwrap();
        data.write_u16::<LittleEndian>(0x0005).unwrap();
        for _ in 0..3 { data.write_f32::<LittleEndian>(0.0).unwrap(); }
        for i in 0..9 { data.write_f32::<LittleEndian>(if i % 4 == 0 { 1.0 } else { 0.0 }).unwrap(); }
        data.write_f32::<LittleEndian>(1.0).unwrap();
        // legacy branch: old translation, property count, enabled byte
        for _ in 0..3 { data.write_f32::<LittleEndian>(0.0).unwrap(); }
        data.write_u32::<LittleEndian>(0).unwrap();
        data.push(0);
        let mut cursor = Cursor::new(data);
        let (object, legacy, legacy_flags) =
            NiAVObject::read_streamed(&mut cursor, 0x0401000a, 27, "").unwrap();
        assert_eq!(object.flags, 0x0008_000f);
        assert_eq!(legacy_flags, 0x000f);
        // enabled == false, old translation == 0, mode == 2: no legacy collision
        assert_eq!(legacy, None);
    }

    #[test]
    fn node_read_clears_load_flag_bit() {
        let mut data = av_bytes(0x0020_0000);
        // children (0) and effects (0)
        data.write_u32::<LittleEndian>(0).unwrap();
        data.write_u32::<LittleEndian>(0).unwrap();
        let mut cursor = Cursor::new(data);
        let node = NiNode::read(&mut cursor).unwrap();
        assert_eq!(node.av.flags & 0x0020_0000, 0);
    }

    #[test]
    fn av_write_binary_reverses_properties() {
        let mut object = NiAVObject::read(&mut Cursor::new(av_bytes(0))).unwrap();
        object.properties = vec![1, 2, 3];
        let mut out = Vec::new();
        object.write_binary(&mut out, &|value| if value < 0 { 0 } else { value as u32 }).unwrap();
        // name(4) extra-count(4) controller(4) flags(4) translation(12)
        // rotation(36) scale(4) = 68 bytes before the property count
        let count = u32::from_le_bytes(out[68..72].try_into().unwrap());
        assert_eq!(count, 3);
        let first = u32::from_le_bytes(out[72..76].try_into().unwrap());
        let second = u32::from_le_bytes(out[76..80].try_into().unwrap());
        let third = u32::from_le_bytes(out[80..84].try_into().unwrap());
        assert_eq!((first, second, third), (3, 2, 1));
    }
}
