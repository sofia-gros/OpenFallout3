//! # NIF テクスチャリングプロパティブロック
//!
//! Gamebryo 標準のテクスチャ割り当て (`NiTexturingProperty`) と
//! テクスチャ実体 (`NiSourceTexture`) のパーサー。
//! Bethesda 固有の `BSShader*` プロパティを持たない NIF では、
//! テクスチャ源はこの 2 ブロックだけになる (実測: 経路上の静物
//! 50 NIF に存在し、うち 32 NIF は BSShader 系を持たない)。
//!
//! 参照元:
//! - `references/nifxml/nif.xml` (`NiTexturingProperty`, `TexDesc`,
//!   `NiSourceTexture`, `FormatPrefs`, `Matrix22`)
//! - バージョン条件は Fallout 3 の NIF 20.2.0.7 に適用したもの。

use crate::blocks::node::NiObjectNET;
use crate::types::TexCoord;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Read};

/// テクスチャ座標変換 (`NiTextureTransform` 相当)。
///
/// 参照元: `references/nifxml/nif.xml` (`TexDesc` 内
/// `Has Texture Transform` 以降のフィールド群)
#[derive(Clone, Debug, PartialEq)]
pub struct TexDescTransform {
    pub translation: TexCoord,
    pub scale: TexCoord,
    pub rotation: f32,
    /// TransformMethod (0: Maya Offset 等)
    pub transform_method: u32,
    pub center: TexCoord,
}

/// 1 枚のテクスチャ割り当て記述 (`TexDesc`)。
///
/// 参照元: `references/nifxml/nif.xml` (`TexDesc`)
/// - `Source`: `NiSourceTexture` ブロックへの参照 (-1 は無し)
/// - `Flags` (`TexturingMapFlags`, u16): 上位バイト 0xYZ00 に
///   クランプモード (Y) とフィルタモード (Z) を格納する。
#[derive(Clone, Debug, PartialEq)]
pub struct TexDesc {
    pub source: i32,
    pub flags: u16,
    pub transform: Option<TexDescTransform>,
}

impl TexDesc {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let source = reader.read_i32::<LittleEndian>()?;
        // TexturingMapFlags (since 20.1.0.3)。FO3 (20.2.0.7) では
        // Clamp Mode / Filter Mode の個別フィールドは既に無く、
        // 本フラグに畳み込まれている。
        let flags = reader.read_u16::<LittleEndian>()?;
        let has_transform = reader.read_u8()? != 0;
        let transform = if has_transform {
            let translation = TexCoord::read(reader)?;
            let scale = TexCoord::read(reader)?;
            let rotation = reader.read_f32::<LittleEndian>()?;
            let transform_method = reader.read_u32::<LittleEndian>()?;
            let center = TexCoord::read(reader)?;
            Some(TexDescTransform {
                translation,
                scale,
                rotation,
                transform_method,
                center,
            })
        } else {
            None
        };
        Ok(TexDesc {
            source,
            flags,
            transform,
        })
    }

    /// クランプモード (flags の bits 8..11)。
    /// 参照元: `references/nifxml/nif.xml` (`TexturingMapFlags`:
    /// 0xYZ00 = clamp mode Y, filter mode Z)
    #[inline]
    pub fn clamp_mode(&self) -> u8 {
        ((self.flags >> 8) & 0x0F) as u8
    }

    /// フィルタモード (flags の bits 12..15)。
    #[inline]
    pub fn filter_mode(&self) -> u8 {
        ((self.flags >> 12) & 0x0F) as u8
    }
}

/// バンプマップ割り当て (TexDesc + ルーマ係数 + 2x2 行列)。
///
/// 参照元: `references/nifxml/nif.xml` (`NiTexturingProperty` の
/// `Bump Map Luma Scale` / `Bump Map Luma Offset` / `Bump Map Matrix`)
#[derive(Clone, Debug, PartialEq)]
pub struct BumpTexDesc {
    pub desc: TexDesc,
    pub luma_scale: f32,
    pub luma_offset: f32,
    /// Matrix22 (列優先: m11, m21, m12, m22)
    pub matrix: [f32; 4],
}

/// パララックスマップ割り当て (TexDesc + オフセット)。
///
/// 参照元: `references/nifxml/nif.xml` (`Parallax Offset`)
#[derive(Clone, Debug, PartialEq)]
pub struct ParallaxTexDesc {
    pub desc: TexDesc,
    pub offset: f32,
}

/// シェーダー専用テクスチャ割り当て (`ShaderTexDesc`)。
///
/// 参照元: `references/nifxml/nif.xml` (`ShaderTexDesc`)
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderTexDesc {
    pub map: TexDesc,
    pub map_id: u32,
}

/// Gamebryo 標準のテクスチャリングプロパティ。
///
/// フィールドの有無は `texture_count` に対するバージョン条件で決まる
/// (FO3 = NIF 20.2.0.7):
/// - Bump: count > 5 で `Has` フラグ自体が存在
/// - Normal: count > 6 (since 20.2.0.5)
/// - Parallax: count > 7 (since 20.2.0.5)
/// - Decal 0..3: count > 8, 9, 10, 11 (since 20.2.0.5 の閾値)
///
/// 参照元: `references/nifxml/nif.xml` (`NiTexturingProperty`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiTexturingProperty {
    pub net: NiObjectNET,
    /// TexturingFlags (u16)
    pub flags: u16,
    pub texture_count: u32,
    pub base_texture: Option<TexDesc>,
    pub dark_texture: Option<TexDesc>,
    pub detail_texture: Option<TexDesc>,
    pub gloss_texture: Option<TexDesc>,
    pub glow_texture: Option<TexDesc>,
    pub bump_texture: Option<BumpTexDesc>,
    pub normal_texture: Option<TexDesc>,
    pub parallax_texture: Option<ParallaxTexDesc>,
    pub decal_textures: [Option<TexDesc>; 4],
    pub shader_textures: Vec<Option<ShaderTexDesc>>,
}

/// `Has` フラグ (1 バイト) + 条件付き TexDesc を読む。
fn read_optional_tex_desc<R: Read>(reader: &mut R) -> io::Result<Option<TexDesc>> {
    let has = reader.read_u8()? != 0;
    if has {
        Ok(Some(TexDesc::read(reader)?))
    } else {
        Ok(None)
    }
}

impl NiTexturingProperty {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let net = NiObjectNET::read(reader)?;
        // TexturingFlags (since 20.1.0.2, u16)。Apply Mode は
        // until 20.1.0.1 のため FO3 には存在しない。
        let flags = reader.read_u16::<LittleEndian>()?;
        let texture_count = reader.read_u32::<LittleEndian>()?;

        let base_texture = read_optional_tex_desc(reader)?;
        let dark_texture = read_optional_tex_desc(reader)?;
        let detail_texture = read_optional_tex_desc(reader)?;
        let gloss_texture = read_optional_tex_desc(reader)?;
        let glow_texture = read_optional_tex_desc(reader)?;

        let bump_texture = if texture_count > 5 {
            let has = reader.read_u8()? != 0;
            if has {
                let desc = TexDesc::read(reader)?;
                let luma_scale = reader.read_f32::<LittleEndian>()?;
                let luma_offset = reader.read_f32::<LittleEndian>()?;
                let mut matrix = [0.0f32; 4];
                for m in &mut matrix {
                    *m = reader.read_f32::<LittleEndian>()?;
                }
                Some(BumpTexDesc {
                    desc,
                    luma_scale,
                    luma_offset,
                    matrix,
                })
            } else {
                None
            }
        } else {
            None
        };

        let normal_texture = if texture_count > 6 {
            read_optional_tex_desc(reader)?
        } else {
            None
        };

        let parallax_texture = if texture_count > 7 {
            let has = reader.read_u8()? != 0;
            if has {
                let desc = TexDesc::read(reader)?;
                let offset = reader.read_f32::<LittleEndian>()?;
                Some(ParallaxTexDesc { desc, offset })
            } else {
                None
            }
        } else {
            None
        };

        // Decal 0..3: since 20.2.0.5 の閾値は count > 8, 9, 10, 11
        let mut decal_textures: [Option<TexDesc>; 4] = [None, None, None, None];
        for (i, slot) in decal_textures.iter_mut().enumerate() {
            if texture_count > 8 + i as u32 {
                *slot = read_optional_tex_desc(reader)?;
            }
        }

        let num_shader_textures = reader.read_u32::<LittleEndian>()? as usize;
        let mut shader_textures = Vec::with_capacity(num_shader_textures);
        for _ in 0..num_shader_textures {
            let has = reader.read_u8()? != 0;
            if has {
                let map = TexDesc::read(reader)?;
                let map_id = reader.read_u32::<LittleEndian>()?;
                shader_textures.push(Some(ShaderTexDesc { map, map_id }));
            } else {
                shader_textures.push(None);
            }
        }

        Ok(NiTexturingProperty {
            net,
            flags,
            texture_count,
            base_texture,
            dark_texture,
            detail_texture,
            gloss_texture,
            glow_texture,
            bump_texture,
            normal_texture,
            parallax_texture,
            decal_textures,
            shader_textures,
        })
    }
}

/// テクスチャ実体ブロック (`NiTexture` 継承)。
///
/// FO3 では外部ファイル参照が通常形:
/// `Use External` バイト → ファイル名 → Pixel Data 参照
/// (外部時は通常 -1) → FormatPrefs (12 バイト) → Is Static →
/// Direct Render (since 10.1.0.103) → Persist Render Data
/// (since 20.2.0.4)。
///
/// ファイル名は nif.xml で型 `String` であり、バージョン
/// 20.1.0.0 以降はヘッダの文字列テーブルへのインデックス (u32)
/// として格納される (SizedString ではない)。実測: 出荷 NIF の
/// NiSourceTexture は 36 バイトで、ファイル名インデックス
/// (6 / 13 / 25 等) + Pixel Data -1 + FormatPrefs (6, 1, 3) +
/// 末尾 3 バイトと一致する。
///
/// 参照元: `references/nifxml/nif.xml` (`NiSourceTexture`, `FormatPrefs`)
#[derive(Clone, Debug, PartialEq)]
pub struct NiSourceTexture {
    pub net: NiObjectNET,
    /// 外部ファイル参照か (1 = 外部)
    pub use_external: u8,
    /// ファイル名の文字列テーブルインデックス。
    /// 解決は `NifFile::get_string` で行う。
    pub file_name_index: u32,
    /// NiPixelData 等への参照 (-1 は無し)
    pub pixel_data: i32,
    /// FormatPrefs: Pixel Layout
    pub pixel_layout: u32,
    /// FormatPrefs: Use Mipmaps (MipMapFormat)
    pub use_mipmaps: u32,
    /// FormatPrefs: Alpha Format
    pub alpha_format: u32,
    pub is_static: u8,
    pub direct_render: bool,
    pub persist_render_data: bool,
}

impl NiSourceTexture {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let net = NiObjectNET::read(reader)?;
        let use_external = reader.read_u8()?;
        // File Name は型 String: 20.1.0.0 以降は文字列テーブル
        // インデックス (u32)。FO3 は 20.2.0.7 のため常にこの形。
        let file_name_index = reader.read_u32::<LittleEndian>()?;
        // Pixel Data 参照は外部形 (since 10.1.0.0) / 内部形
        // (since 10.0.1.4) のどちらでも 1 個だけ存在する。
        let pixel_data = reader.read_i32::<LittleEndian>()?;
        let pixel_layout = reader.read_u32::<LittleEndian>()?;
        let use_mipmaps = reader.read_u32::<LittleEndian>()?;
        let alpha_format = reader.read_u32::<LittleEndian>()?;
        let is_static = reader.read_u8()?;
        let direct_render = reader.read_u8()? != 0;
        let persist_render_data = reader.read_u8()? != 0;
        Ok(NiSourceTexture {
            net,
            use_external,
            file_name_index,
            pixel_data,
            pixel_layout,
            use_mipmaps,
            alpha_format,
            is_static,
            direct_render,
            persist_render_data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// NiObjectNET (名前参照 u32 + 追加データ個数 0 + コントローラ -1) の
    /// バイト列を書き出す。
    fn write_net(buf: &mut Vec<u8>) {
        buf.extend_from_slice(&0u32.to_le_bytes()); // name_index
        buf.extend_from_slice(&0u32.to_le_bytes()); // num extra data
        buf.extend_from_slice(&(-1i32).to_le_bytes()); // controller
    }

    fn write_tex_desc(buf: &mut Vec<u8>, source: i32) {
        buf.extend_from_slice(&source.to_le_bytes());
        buf.extend_from_slice(&0x3200u16.to_le_bytes()); // clamp=2, filter=3
        buf.push(0); // no transform
    }

    #[test]
    fn test_source_texture_read() {
        // 実測レイアウト (出荷 NIF の 36 バイトブロックと同形):
        // NET(12) + use_external(1) + file_name_index(4) +
        // pixel_data(4) + FormatPrefs(12) + 末尾 3 バイト
        let mut buf = Vec::new();
        write_net(&mut buf);
        buf.push(1); // use external
        buf.extend_from_slice(&6u32.to_le_bytes()); // file name index
        buf.extend_from_slice(&(-1i32).to_le_bytes()); // pixel data
        buf.extend_from_slice(&6u32.to_le_bytes()); // pixel layout (DEFAULT)
        buf.extend_from_slice(&1u32.to_le_bytes()); // use mipmaps
        buf.extend_from_slice(&3u32.to_le_bytes()); // alpha format (DEFAULT)
        buf.push(1); // is static
        buf.push(1); // direct render
        buf.push(0); // persist render data

        let mut cursor = Cursor::new(&buf);
        let tex = NiSourceTexture::read(&mut cursor).expect("read");
        assert_eq!(tex.file_name_index, 6);
        assert_eq!(tex.pixel_data, -1);
        assert_eq!(tex.pixel_layout, 6);
        assert!(tex.direct_render);
        assert_eq!(buf.len(), 36);
        assert_eq!(cursor.position() as usize, buf.len());
    }

    #[test]
    fn test_texturing_property_read_full() {
        let mut buf = Vec::new();
        write_net(&mut buf);
        buf.extend_from_slice(&0u16.to_le_bytes()); // flags
        buf.extend_from_slice(&12u32.to_le_bytes()); // texture count 12
        // base (has)
        buf.push(1);
        write_tex_desc(&mut buf, 5);
        // dark / detail / gloss: none
        buf.push(0);
        buf.push(0);
        buf.push(0);
        // glow (has)
        buf.push(1);
        write_tex_desc(&mut buf, 7);
        // bump (count > 5): none
        buf.push(0);
        // normal (count > 6): has
        buf.push(1);
        write_tex_desc(&mut buf, 9);
        // parallax (count > 7): none
        buf.push(0);
        // decals (count > 8..11): all none
        buf.push(0);
        buf.push(0);
        buf.push(0);
        buf.push(0);
        // shader textures: 0
        buf.extend_from_slice(&0u32.to_le_bytes());

        let mut cursor = Cursor::new(&buf);
        let prop = NiTexturingProperty::read(&mut cursor).expect("read");
        assert_eq!(prop.texture_count, 12);
        assert_eq!(prop.base_texture.as_ref().map(|d| d.source), Some(5));
        assert_eq!(prop.glow_texture.as_ref().map(|d| d.source), Some(7));
        assert_eq!(prop.normal_texture.as_ref().map(|d| d.source), Some(9));
        assert_eq!(
            prop.base_texture.as_ref().map(|d| d.clamp_mode()),
            Some(2)
        );
        assert_eq!(
            prop.base_texture.as_ref().map(|d| d.filter_mode()),
            Some(3)
        );
        assert_eq!(cursor.position() as usize, buf.len());
    }

    #[test]
    fn test_texturing_property_read_minimal_count() {
        // texture_count = 5: bump 以降の Has フラグ自体が存在しない
        let mut buf = Vec::new();
        write_net(&mut buf);
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        for _ in 0..5 {
            buf.push(0);
        }
        buf.extend_from_slice(&0u32.to_le_bytes()); // shader textures

        let mut cursor = Cursor::new(&buf);
        let prop = NiTexturingProperty::read(&mut cursor).expect("read");
        assert!(prop.base_texture.is_none());
        assert!(prop.bump_texture.is_none());
        assert_eq!(cursor.position() as usize, buf.len());
    }
}
