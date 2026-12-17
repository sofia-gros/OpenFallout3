//! # GPU テクスチャ管理
//!
//! DDS (DirectDraw Surface) テクスチャの読み込みと wgpu へのアップロード、
//! およびフォールバック用デフォルトテクスチャの生成。
//!
//! ガンマ方針 (シーム S18D-5 / S-TEX-8 是正で統一): 色データ (diffuse /
//! グロー / UI / フォント) は GPU の sRGB 形式で転送し、サンプリング時に
//! 復号する。法線マップ等のデータマップは Unorm のまま (raw が正しい)。
//! FaceGen 合成テクスチャ (`from_rgba8`) とフォールバック白/黒は元々
//! sRGB 形式であり、本是正で DDS 経路も同じ扱いに揃ったため、頭部と
//! 世界で相対輝度がずれる構造は解消した。最終サーフェスは sRGB 形式で
//! 書き込み時に符号化する (入力で復号し出力で符号化する対称経路)。

use crate::dds_decode::{decode_dds, srgb_counterpart};

/// テクスチャパスがデータマップ (法線) かどうかを判定する。
///
/// 本番のテクスチャ解決はスロット番号をテクスチャ層へ渡さない
/// (パスだけが届く) ため、出荷データの命名規則で判定する。根拠は
/// Meshes BSA 内 NIF 10,980 件の BSShaderTextureSet 全数センサス
/// (2026-12-17 実測): スロット 1 (法線) の参照 28,843 件中
/// `_n.dds` が 27,101 件、地形 LOD の `Normals` フォルダ配下
/// (`*.n.Level*.dds` 形式) が 1,731 件で、この 2 形状で 99.96% を
/// 覆う。残り 11 件 (`textures\temp\` の `N.dds` 形式 7 件と
/// HandFemale.dds 4 件) は規則外で色扱いになる既知の残差。
/// スロット 0/2 で `_n.dds` なのは 2 件のみ (どちらも実体は
/// 法線データ)。規則:
/// - 末尾が `_n.dds`
/// - パスに `\normals\` を含む (LOD 地形の法線)
/// - `*.n.*.dds` の中置形式 (LOD 地形の法線)
fn is_data_map_path(label: Option<&str>) -> bool {
    let Some(path) = label else { return false };
    let l = path.to_ascii_lowercase().replace('/', "\\");
    l.ends_with("_n.dds") || l.contains("\\normals\\") || (l.contains(".n.") && l.ends_with(".dds"))
}

/// GPU 上のテクスチャリソース。
pub struct GpuTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
}

impl GpuTexture {
    /// DDS バイナリデータから GPU テクスチャを生成する。
    /// BC1 (DXT1), BC2 (DXT3), BC3 (DXT5) の圧縮テクスチャをダイレクトに GPU 転送。
    /// 非圧縮マスク形式 (出荷フォントアトラスの A4R4G4B4 等) は
    /// `dds_decode` が RGBA8 へ展開してから転送する。
    /// 色データは sRGB 形式で転送しサンプリング時に復号する
    /// (`label` のパスが法線マップと判定される場合は Unorm のまま。
    /// モジュール冒頭のガンマ方針を参照)。
    pub fn from_dds_bytes(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        label: Option<&str>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let decoded = decode_dds(bytes)?;
        let format = if is_data_map_path(label) {
            decoded.format
        } else {
            srgb_counterpart(decoded.format)
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label,
            size: wgpu::Extent3d {
                width: decoded.width,
                height: decoded.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: decoded.levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        // ミップマップレベルごとに書き込み
        for (mip, (mip_w, mip_h, data)) in decoded.levels.iter().enumerate() {
            let (bytes_per_row, rows_per_image) = match decoded.block_bytes {
                // BC: 4x4 ブロック単位の行レイアウト
                Some(block) => ((mip_w / 4) * block, mip_h / 4),
                // RGBA8: 1 ピクセル 4 バイトの行レイアウト
                None => (mip_w * 4, *mip_h),
            };
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: mip as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(rows_per_image),
                },
                wgpu::Extent3d {
                    width: *mip_w,
                    height: *mip_h,
                    depth_or_array_layers: 1,
                },
            );
        }

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        Ok(GpuTexture {
            texture,
            view,
            sampler,
        })
    }

    /// 生 RGBA8 ピクセルバッファから GPU テクスチャを生成する。
    /// FaceGen EGT 動的合成テクスチャなどに使用。
    pub fn from_rgba8(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        rgba: &[u8],
        label: Option<&str>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        if rgba.len() != (width * height * 4) as usize {
            return Err("RGBA buffer size does not match dimensions".into());
        }

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        Ok(GpuTexture {
            texture,
            view,
            sampler,
        })
    }

    /// テクスチャ未設定または読み込み失敗時のフォールバック用 2x2 白色テクスチャを生成。
    pub fn create_default_white(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let size = 2;
        let white_pixels: [u8; 16] = [255; 16]; // 2x2 RGBA (各 4 バイト)

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Default White Texture"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &white_pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * 4),
                rows_per_image: Some(size),
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        GpuTexture {
            texture,
            view,
            sampler,
        }
    }

    /// 法線マップ未設定時のフォールバック用フラット法線テクスチャ (Z=+1, Specular=0) を生成。
    /// RGBA: [128, 128, 255, 0] (タンジェント空間法線 (0,0,1)、グロス 0)
    pub fn create_default_normal(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let size = 2;
        let normal_pixels: [u8; 16] = [
            128, 128, 255, 0, 128, 128, 255, 0, 128, 128, 255, 0, 128, 128, 255, 0,
        ];

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Default Flat Normal Texture"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &normal_pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * 4),
                rows_per_image: Some(size),
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        GpuTexture {
            texture,
            view,
            sampler,
        }
    }

    /// グローマップ未設定時のフォールバック用黒テクスチャ (RGB=0, A=1) を生成。
    /// 発光加算を行わないメッシュで使用。
    pub fn create_default_black(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let size = 2;
        let black_pixels: [u8; 16] = [0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255];

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Default Black Texture"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &black_pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * 4),
                rows_per_image: Some(size),
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        GpuTexture {
            texture,
            view,
            sampler,
        }
    }

    /// RTT (Render-To-Texture) 用のカラーアタッチメントテクスチャを作成します
    pub fn create_render_target(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        label: Option<&str>,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("RTT Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        GpuTexture {
            texture,
            view,
            sampler,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_map_classification_follows_shipped_naming() {
        // 法線マップの命名規則 (全数センサスの形状)
        assert!(is_data_map_path(Some("textures\\architecture\\vault\\vaultwall_n.dds")));
        assert!(is_data_map_path(Some(
            "Textures\\Landscape\\LOD\\WashMonTop\\Normals\\WashMonTop.n.Level8.X12.Y-1.dds"
        )));
        assert!(is_data_map_path(Some("textures/creatures/robobrain/robobrain_n.dds")));
        // 色データはデータマップにしない
        assert!(!is_data_map_path(Some("textures\\architecture\\vault\\vaultwall.dds")));
        assert!(!is_data_map_path(Some("textures\\characters\\eyes\\eyedefault.dds")));
        assert!(!is_data_map_path(Some("textures\\interface\\vats\\vats_head.dds")));
        assert!(!is_data_map_path(Some("textures\\fonts\\glow_monofonto_large_0_lod_a.dds")));
        assert!(!is_data_map_path(None));
        // ラベルがパスでない呼び手 (目テクスチャの固定ラベル等) は色扱い
        assert!(!is_data_map_path(Some("PlayerEyeDefault")));
    }

    #[test]
    fn srgb_counterpart_maps_only_color_formats() {
        use wgpu::TextureFormat as F;
        assert_eq!(srgb_counterpart(F::Bc1RgbaUnorm), F::Bc1RgbaUnormSrgb);
        assert_eq!(srgb_counterpart(F::Bc2RgbaUnorm), F::Bc2RgbaUnormSrgb);
        assert_eq!(srgb_counterpart(F::Bc3RgbaUnorm), F::Bc3RgbaUnormSrgb);
        assert_eq!(srgb_counterpart(F::Rgba8Unorm), F::Rgba8UnormSrgb);
        // 既に sRGB / 対象外の形式はそのまま
        assert_eq!(srgb_counterpart(F::Rgba8UnormSrgb), F::Rgba8UnormSrgb);
        assert_eq!(srgb_counterpart(F::Rgba16Float), F::Rgba16Float);
    }
}
