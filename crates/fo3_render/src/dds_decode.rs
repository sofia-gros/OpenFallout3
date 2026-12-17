//! DDS の CPU 側デコード (BC 圧縮の素通し + 非圧縮マスク形式の RGBA8 展開)。
//!
//! 根拠 (出荷データ実測, 2026-12-17):
//! - `Fallout - Textures.bsa` 内 `textures/fonts/*.dds` は 8 本全て
//!   **非圧縮 16bit A4R4G4B4** (DDPF_RGB|DDPF_ALPHAPIXELS、
//!   マスク R=0x0F00 / G=0x00F0 / B=0x000F / A=0xF000、ミップ無し)。
//!   フォントアトラスは FourCC を持たないため、従来の
//!   `GpuTexture::from_dds_bytes` は "Uncompressed DDS format not
//!   supported" で全件失敗し、UI の文字が四角になっていた
//!   (2026-12-17 実機ログで font 1/2/7 の 3 本が 6,468 回失敗)。
//! - 非圧縮形式は DDS ピクセルフォーマットのチャンネルマスクが
//!   唯一の正典であり、マスク駆動で展開すれば A4R4G4B4 のほか
//!   A1R5G5B5 / R5G6B5 / A8R8G8B8 等の出荷バリアントを同じ規則で
//!   読める。チャンネル値は (値 × 255 / マスク最大値) で 8bit 化する
//!   (4bit なら ×17 と等価になる標準の再スケール)。
//! - BC (DXT1/3/5) の扱いは従来どおり: 4x4 アライメントした寸法と
//!   4px 未満になるミップの打ち切りをそのまま踏襲する。

use ddsfile::{Dds, PixelFormatFlags};
use std::error::Error;
use std::io::Cursor;

/// デコード済み DDS。GPU へそのまま書き込める形。
pub struct DecodedDds {
    /// テクスチャ幅 (BC では 4 アライメント後の値)。
    pub width: u32,
    /// テクスチャ高さ (BC では 4 アライメント後の値)。
    pub height: u32,
    pub format: wgpu::TextureFormat,
    /// BC 形式の 4x4 ブロックバイト数。RGBA8 展開時は None。
    pub block_bytes: Option<u32>,
    /// ミップレベルごとの (幅, 高さ, データ)。レベル 0 が先頭。
    pub levels: Vec<(u32, u32, Vec<u8>)>,
}

/// GPU 形式の sRGB 版を返す (色データ用)。
///
/// 根拠 (シーム S18D-5 / S-TEX-8 の是正): 出荷 DDS の格納値は sRGB
/// 符号化された色データであり、原典の提示はその前提で表示値を出す。
/// 本作は最終サーフェスが sRGB 形式で書き込み時に符号化するため、
/// 入力側でもサンプリング時に復号しないと経路が非対称になり、
/// アルベドが一律に持ち上がる (LOOK 棚卸し L-03 実測: Vault 系
/// diffuse 246 件で平均輝度が復号後の ×2.60)。GPU の sRGB 形式は
/// サンプリング時に復号する (アルファは復号対象外) ため、色データは
/// こちらへ寄せ、法線等のデータマップは Unorm のままにする。
/// 対応の無い形式はそのまま返す。
pub fn srgb_counterpart(format: wgpu::TextureFormat) -> wgpu::TextureFormat {
    match format {
        wgpu::TextureFormat::Bc1RgbaUnorm => wgpu::TextureFormat::Bc1RgbaUnormSrgb,
        wgpu::TextureFormat::Bc2RgbaUnorm => wgpu::TextureFormat::Bc2RgbaUnormSrgb,
        wgpu::TextureFormat::Bc3RgbaUnorm => wgpu::TextureFormat::Bc3RgbaUnormSrgb,
        wgpu::TextureFormat::Rgba8Unorm => wgpu::TextureFormat::Rgba8UnormSrgb,
        other => other,
    }
}

/// DDS バイト列をデコードする。対応形式:
/// BC1/BC2/BC3 (FourCC DXT1/DXT3/DXT5) と、チャンネルマスクを持つ
/// 非圧縮 RGB 形式 (16/24/32bit)。
/// 返る形式は格納形式そのまま (Unorm 系) で、色データとしての
/// sRGB 扱いはアップロード側 (`GpuTexture::from_dds_bytes`) が
/// パス種別で決める (本関数はバイト列しか受け取らないため)。
pub fn decode_dds(bytes: &[u8]) -> Result<DecodedDds, Box<dyn Error>> {
    let mut cursor = Cursor::new(bytes);
    let dds = Dds::read(&mut cursor)?;
    if let Some(fourcc) = dds.header.spf.fourcc.as_ref() {
        let (format, block_size) = match &fourcc.0.to_le_bytes() {
            b"DXT1" => (wgpu::TextureFormat::Bc1RgbaUnorm, 8u32),
            b"DXT3" => (wgpu::TextureFormat::Bc2RgbaUnorm, 16u32),
            b"DXT5" => (wgpu::TextureFormat::Bc3RgbaUnorm, 16u32),
            _ => return Err(format!("Unsupported FourCC: {:?}", fourcc).into()),
        };
        decode_bc(&dds, format, block_size)
    } else if dds.header.spf.flags.contains(PixelFormatFlags::RGB) {
        decode_uncompressed(&dds)
    } else {
        Err("Unknown DDS pixel format".into())
    }
}

/// BC 圧縮データの素通し (従来 `from_dds_bytes` の規則をそのまま移設)。
fn decode_bc(
    dds: &Dds,
    format: wgpu::TextureFormat,
    block_size: u32,
) -> Result<DecodedDds, Box<dyn Error>> {
    let orig_width = dds.header.width;
    let orig_height = dds.header.height;
    if orig_width < 4 || orig_height < 4 {
        return Err("Texture dimensions too small for BC compression (< 4px)".into());
    }
    // BC 圧縮ブロックサイズ (4x4) にアライメント
    let width = ((orig_width + 3) / 4) * 4;
    let height = ((orig_height + 3) / 4) * 4;

    // 4x4 未満のミップレベルは wgpu のブロック制約を満たせないため除外
    let total_mips = dds.get_num_mipmap_levels().max(1);
    let mut levels = Vec::new();
    let mut offset = 0usize;
    for mip in 0..total_mips {
        let mip_w = ((width >> mip) + 3) / 4 * 4;
        let mip_h = ((height >> mip) + 3) / 4 * 4;
        if (width >> mip) < 4 || (height >> mip) < 4 {
            break;
        }
        let level_size = ((mip_w / 4) * (mip_h / 4) * block_size) as usize;
        if offset + level_size > dds.data.len() {
            break;
        }
        levels.push((
            mip_w,
            mip_h,
            dds.data[offset..offset + level_size].to_vec(),
        ));
        offset += level_size;
    }
    if levels.is_empty() {
        return Err("BC data truncated before first mip level".into());
    }
    Ok(DecodedDds {
        width,
        height,
        format,
        block_bytes: Some(block_size),
        levels,
    })
}

/// マスク駆動で 1 チャンネルを 8bit へ再スケールする。
fn scale_channel(pixel: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let max = mask >> shift;
    let value = (pixel & mask) >> shift;
    ((value * 255 + max / 2) / max) as u8
}

/// 非圧縮 RGB (マスク形式) を RGBA8 へ展開する。
fn decode_uncompressed(dds: &Dds) -> Result<DecodedDds, Box<dyn Error>> {
    let spf = &dds.header.spf;
    let bit_count = spf
        .rgb_bit_count
        .ok_or("Uncompressed DDS without rgb_bit_count")?;
    if !matches!(bit_count, 16 | 24 | 32) {
        return Err(format!("Unsupported uncompressed bit count: {bit_count}").into());
    }
    let bytes_per_pixel = (bit_count / 8) as usize;
    let r_mask = spf.r_bit_mask.unwrap_or(0);
    let g_mask = spf.g_bit_mask.unwrap_or(0);
    let b_mask = spf.b_bit_mask.unwrap_or(0);
    // アルファマスクが無い形式 (X8R8G8B8 / R5G6B5 等) は不透明として扱う。
    let a_mask = spf.a_bit_mask.unwrap_or(0);

    let width = dds.header.width;
    let height = dds.header.height;
    if width == 0 || height == 0 {
        return Err("Uncompressed DDS with zero dimension".into());
    }
    // レベル 0 の行ピッチ: ヘッダ値があればそれを、無ければ詰め込み。
    let base_pitch = dds
        .header
        .pitch
        .map(|p| p as usize)
        .filter(|&p| p >= width as usize * bytes_per_pixel)
        .unwrap_or(width as usize * bytes_per_pixel);

    let total_mips = dds.get_num_mipmap_levels().max(1);
    let mut levels = Vec::new();
    let mut offset = 0usize;
    for mip in 0..total_mips {
        let mip_w = (width >> mip).max(1);
        let mip_h = (height >> mip).max(1);
        let pitch = if mip == 0 {
            base_pitch
        } else {
            mip_w as usize * bytes_per_pixel
        };
        let level_bytes = pitch * (mip_h as usize - 1) + mip_w as usize * bytes_per_pixel;
        if offset + level_bytes > dds.data.len() {
            break;
        }
        let mut rgba = Vec::with_capacity((mip_w * mip_h * 4) as usize);
        for y in 0..mip_h as usize {
            let row = offset + y * pitch;
            for x in 0..mip_w as usize {
                let at = row + x * bytes_per_pixel;
                let mut pixel = 0u32;
                for i in 0..bytes_per_pixel {
                    pixel |= (dds.data[at + i] as u32) << (8 * i);
                }
                rgba.push(scale_channel(pixel, r_mask));
                rgba.push(scale_channel(pixel, g_mask));
                rgba.push(scale_channel(pixel, b_mask));
                rgba.push(if a_mask == 0 {
                    255
                } else {
                    scale_channel(pixel, a_mask)
                });
            }
        }
        levels.push((mip_w, mip_h, rgba));
        offset += level_bytes;
    }
    if levels.is_empty() {
        return Err("Uncompressed DDS data truncated before first mip level".into());
    }
    Ok(DecodedDds {
        width,
        height,
        format: wgpu::TextureFormat::Rgba8Unorm,
        block_bytes: None,
        levels,
    })
}
