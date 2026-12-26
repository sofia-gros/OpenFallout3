//! # レンダリング済みメニュー用オフスクリーンビュー (Render-to-Texture)
//!
//! 原典のレンダリング済みメニュー (`FORenderedMenu`) が行う「メニュー
//! 背景へ 3D シーンをライブ描画し、その上にタイル UI を重ねる」提示を
//! 再現するための機構。シーンを専用の HDR バッファへ描き、ポスト合成
//! した結果を通常テクスチャとして公開する。メニュー提示側
//! (`fo3_game` の各 presenter) はそのテクスチャを UI バッチの画像
//! 要素として貼る。
//!
//! 参照元:
//! - 逆コンパイル `interface/forenderedmenu_decls.h`:
//!   `FORenderedMenu` のレイアウト — `m_pMenuBackgroundScreenGeometry`
//!   (+0x0C)、`m_pMenuRoot` (NiAVObject, +0x10)、
//!   `m_pRenderedMenuObject` (+0x14)、`m_pScreenGeometry`
//!   (NiScreenElements)、`m_pDefaultTexture`、`m_pMenuLight`
//!   (NiPointLight)、`m_pMenuLightParameters` (NiCamera)、
//!   `BackgroundColor[16]`、`CreateMenuLight(const char*,
//!   ShadowSceneNode*)`、`OnMenuOpen()`。レンダリング済みメニューは
//!   メニュー専用カメラとライトでモデルルートを描くクラスである。
//! - 同クラスを親に持つ実例: `FOPipboyManager : public
//!   FORenderedMenu` (同宣言ヘッダ)、SPECIAL ブックメニュー
//!   (種別 1060、台帳 S014:181 = 0x00630c80)。
//!
//! 本機構の合成順は本編レンダラーと同じ (HDR 描画 →
//! `PostChain::composite`)。提示テクスチャの登録は
//! `UiRenderer::register_external_texture` 経由で、UI パイプラインの
//! 動的テクスチャと同じ経路をサンプルする。

use glam::Vec3;
use wgpu::util::DeviceExt;

use crate::camera::{CameraUniform, OrbitCamera};
use crate::lighting::LightingUniform;
use crate::pipeline::RenderContext;
use crate::post::{PostChain, PostParams};
use crate::scene::RenderScene;
use crate::ui::pipeline::UiRenderer;

/// SPECIAL ブックビューの UI テクスチャキー。
pub const SPECIAL_BOOK_VIEW_KEY: &str = "rtt://special-book";
/// RaceSexMenu 顔ビューの UI テクスチャキー。
pub const RACESEX_FACE_VIEW_KEY: &str = "rtt://racesex-face";

/// オフスクリーン描画先一式 (HDR チェーン + 提示テクスチャ + 専用
/// カメラ/ライティング)。
pub struct RenderedView {
    /// 描画幅 (px)
    pub width: u32,
    /// 描画高さ (px)
    pub height: u32,
    post: PostChain,
    present_texture: wgpu::Texture,
    /// 提示テクスチャのビュー (UI 登録・読み戻し用)。
    pub present_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    camera_buffer: wgpu::Buffer,
    lighting_buffer: wgpu::Buffer,
    group0_bind_group: wgpu::BindGroup,
    ui_key: String,
}

impl RenderedView {
    /// ビューを生成する。`format` は提示先サーフェスと同一の
    /// フォーマットにする (UI パイプラインがそのままサンプルする)。
    pub fn new(
        device: &wgpu::Device,
        context: &RenderContext,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        ui_key: &str,
    ) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let post = PostChain::new(device, format, width, height);
        let present_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("RenderedView Present Texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let present_view = present_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_view = RenderContext::create_depth_texture(device, width, height);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("RenderedView Camera Buffer"),
            contents: bytemuck::cast_slice(&[CameraUniform {
                view_proj: glam::Mat4::IDENTITY.to_cols_array(),
                camera_pos: [0.0, 0.0, 0.0, 1.0],
            }]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let lighting_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("RenderedView Lighting Buffer"),
            contents: bytemuck::cast_slice(&[LightingUniform::default()]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        // group 0 は本編と同じレイアウト (binding 2..4 はコンテキストの
        // シャドウリソースを共用する。本編の camera_bind_group 構築と
        // 同一構成: app/init.rs)。
        let group0_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("RenderedView Camera & Lighting Bind Group"),
            layout: &context.camera_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: lighting_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&context.shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&context.shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: context.shadow_light_buffer.as_entire_binding(),
                },
            ],
        });

        Self {
            width,
            height,
            post,
            present_texture,
            present_view,
            depth_view,
            camera_buffer,
            lighting_buffer,
            group0_bind_group,
            ui_key: ui_key.to_string(),
        }
    }

    /// このビューの UI テクスチャキー。
    pub fn ui_key(&self) -> &str {
        &self.ui_key
    }

    /// 提示テクスチャへの参照 (読み戻し検証用)。
    pub fn present_texture(&self) -> &wgpu::Texture {
        &self.present_texture
    }

    /// 提示テクスチャビュー (同一 RT 上へのタイル重ね描き `FUN_0069a8a0` 用)。
    pub fn present_view(&self) -> &wgpu::TextureView {
        &self.present_view
    }

    /// 提示テクスチャを UI レンダラへ登録する。以後、UI バッチが
    /// `ui_key` を画像パスとして参照すると本ビューの最新フレームが
    /// サンプルされる。
    pub fn register_into(&self, device: &wgpu::Device, ui: &mut UiRenderer) {
        ui.register_external_texture(device, &self.ui_key, &self.present_view);
    }

    /// シーンをオフスクリーンへ描画し、提示テクスチャへ合成する。
    ///
    /// `clear_color` はメニュー背景色 (`FORenderedMenu::
    /// BackgroundColor` 相当。呼び出し側がメニュー定義から決める)。
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        scene: &RenderScene,
        camera: &OrbitCamera,
        lighting: &LightingUniform,
        post_params: &PostParams,
        clear_color: wgpu::Color,
    ) {
        queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[camera.build_uniform()]),
        );
        queue.write_buffer(
            &self.lighting_buffer,
            0,
            bytemuck::cast_slice(&[*lighting]),
        );
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("RenderedView Encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("RenderedView Scene Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.post.hdr_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.group0_bind_group, &[]);
            scene.render_with_camera_pos(&mut pass, context, Some(camera.eye_position()));
        }
        self.post
            .composite(device, &mut encoder, queue, &self.present_view, post_params);
        queue.submit(std::iter::once(encoder.finish()));
    }
}

/// シーンのバウンド球へカメラを合わせる。原典のメニューカメラは
/// クラス側がモデルルートに対して構図を決める (NiCamera は
/// `m_pMenuLightParameters` としてクラスが保持し、モデル NIF 内には
/// NiCamera ブロックが存在しない — babybook02.nif 実測)。本関数は
/// モデルのバウンド球から導く汎用フレーミングで、`OrbitCamera::
/// focus` の規約 (球が画角に収まる距離 × 1.5) に従う。
pub fn frame_scene_bounds(camera: &mut OrbitCamera, center: Vec3, radius: f32) {
    camera.focus(center, radius.max(1.0));
}
