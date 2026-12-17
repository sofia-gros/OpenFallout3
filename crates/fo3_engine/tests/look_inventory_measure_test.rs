//! Vault 脱出までの見た目棚卸し用ヘッドレス実測ハーネス (Step 18 継続)。
//!
//! 測るもの:
//! 1. テクスチャのガンマ経路センサス: Textures BSA 内の Vault 系
//!    diffuse DDS を CPU デコードし、格納値 (符号化値) の平均と
//!    sRGB→線形へ復号した場合の平均を比べる。本作の DDS 経路は
//!    Bc*Unorm (非 sRGB) 形式で転送するため、サンプリングで復号が
//!    起きないことの定量的裏付け。
//! 2. Vault101d 出産室 / プレイペン視点 / Vault101a の 3 視点で
//!    本番と同じ面 (シャドウ → HDR メイン) を描き、HDR 入力統計と、
//!    合成数式の CPU レプリカ 2 種 (本作現行 / 原典 ISHDRBLENDINSHADERCIN
//!    の構造) の表示統計、本番 PostChain 合成の表示統計を採取する。
//!    レプリカはブルーム加算を含まない (本番合成のみ含む) ため、
//!    レプリカ間の差はグレード数式そのものに帰属する。
//!
//! 実データ／GPU (ソフトウェア Vulkan で可) の無い環境ではスキップ。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, FormId};
use fo3_render::{
    GpuTexture, ImageSpaceState, LightingUniform, NifCache, OrbitCamera, PostChain, PostParams,
    RenderContext,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Wake};
    struct NopWaker;
    impl Wake for NopWaker {
        fn wake(self: Arc<Self>) {}
        fn wake_by_ref(self: &Arc<Self>) {}
    }
    let waker = std::task::Waker::from(Arc::new(NopWaker));
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

use fo3_engine::loader::{load_scene, LoadedSceneResult};
use fo3_engine::types::GameTarget;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

const W: u32 = 640;
const H: u32 = 360;

// ---------------------------------------------------------------------------
// テクスチャ ガンマ経路センサス
// ---------------------------------------------------------------------------

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn rgb565(v: u16) -> [f32; 3] {
    [
        ((v >> 11) & 31) as f32 / 31.0,
        ((v >> 5) & 63) as f32 / 63.0,
        (v & 31) as f32 / 31.0,
    ]
}

/// BC1 ブロック列をデコードし (色のみ)、全 texel の RGB を返す。
fn decode_bc1(data: &[u8], w: usize, h: usize) -> Vec<[f32; 3]> {
    let mut out = vec![[0.0; 3]; w * h];
    let bw = w.div_ceil(4);
    let bh = h.div_ceil(4);
    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * 8;
            if off + 8 > data.len() {
                return out;
            }
            let c0 = u16::from_le_bytes([data[off], data[off + 1]]);
            let c1 = u16::from_le_bytes([data[off + 2], data[off + 3]]);
            let bits = u32::from_le_bytes([
                data[off + 4],
                data[off + 5],
                data[off + 6],
                data[off + 7],
            ]);
            let p0 = rgb565(c0);
            let p1 = rgb565(c1);
            let pal = if c0 > c1 {
                [
                    p0,
                    p1,
                    [
                        (2.0 * p0[0] + p1[0]) / 3.0,
                        (2.0 * p0[1] + p1[1]) / 3.0,
                        (2.0 * p0[2] + p1[2]) / 3.0,
                    ],
                    [
                        (p0[0] + 2.0 * p1[0]) / 3.0,
                        (p0[1] + 2.0 * p1[1]) / 3.0,
                        (p0[2] + 2.0 * p1[2]) / 3.0,
                    ],
                ]
            } else {
                [
                    p0,
                    p1,
                    [
                        (p0[0] + p1[0]) / 2.0,
                        (p0[1] + p1[1]) / 2.0,
                        (p0[2] + p1[2]) / 2.0,
                    ],
                    [0.0; 3],
                ]
            };
            for y in 0..4 {
                for x in 0..4 {
                    let (px, py) = (bx * 4 + x, by * 4 + y);
                    if px < w && py < h {
                        let idx = ((bits >> (2 * (y * 4 + x))) & 3) as usize;
                        out[py * w + px] = pal[idx];
                    }
                }
            }
        }
    }
    out
}

/// BC3 (DXT5) の色ブロック列をデコードする (アルファは無視)。
fn decode_bc3(data: &[u8], w: usize, h: usize) -> Vec<[f32; 3]> {
    let mut out = vec![[0.0; 3]; w * h];
    let bw = w.div_ceil(4);
    let bh = h.div_ceil(4);
    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * 16;
            if off + 16 > data.len() {
                return out;
            }
            let sub = decode_bc1(&data[off + 8..off + 16], 4, 4);
            for y in 0..4 {
                for x in 0..4 {
                    let (px, py) = (bx * 4 + x, by * 4 + y);
                    if px < w && py < h {
                        out[py * w + px] = sub[y * 4 + x];
                    }
                }
            }
        }
    }
    out
}

#[test]
fn vault_texture_gamma_census() {
    if !Path::new(TEXTURES_BSA_PATH).exists() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    let mut bsa = fo3_bsa::BsaArchive::open(Path::new(TEXTURES_BSA_PATH)).expect("open bsa");
    let names: Vec<String> = bsa
        .list_files()
        .iter()
        .filter(|n| {
            let l = n.to_lowercase();
            l.contains("vault") && l.ends_with(".dds") && !l.ends_with("_n.dds") && !l.ends_with("_g.dds")
        })
        .cloned()
        .collect();
    println!("Vault 系 diffuse DDS: {} 件", names.len());
    let (mut tex_count, mut texel_count) = (0usize, 0u64);
    let (mut raw_sum, mut lin_sum) = ([0.0f64; 3], [0.0f64; 3]);
    for name in &names {
        let Ok(bytes) = bsa.extract_file(name) else { continue };
        if bytes.len() < 128 || &bytes[0..4] != b"DDS " {
            continue;
        }
        let h = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        let w = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]) as usize;
        let fourcc = &bytes[84..88];
        let texels = match fourcc {
            b"DXT1" => decode_bc1(&bytes[128..], w, h),
            b"DXT5" | b"DXT3" => decode_bc3(&bytes[128..], w, h),
            _ => continue,
        };
        tex_count += 1;
        for t in &texels {
            texel_count += 1;
            for ch in 0..3 {
                raw_sum[ch] += t[ch] as f64;
                lin_sum[ch] += srgb_to_linear(t[ch]) as f64;
            }
        }
    }
    assert!(tex_count > 0, "対象テクスチャがデコードできること");
    let n = texel_count as f64;
    println!(
        "TEXTURE GAMMA CENSUS ({} textures, {} texels): raw(encoded-as-linear) mean RGB = ({:.4}, {:.4}, {:.4}) | sRGB-decoded linear mean RGB = ({:.4}, {:.4}, {:.4})",
        tex_count,
        texel_count,
        raw_sum[0] / n,
        raw_sum[1] / n,
        raw_sum[2] / n,
        lin_sum[0] / n,
        lin_sum[1] / n,
        lin_sum[2] / n
    );
    let raw_l = (0.299 * raw_sum[0] + 0.587 * raw_sum[1] + 0.114 * raw_sum[2]) / n;
    let lin_l = (0.299 * lin_sum[0] + 0.587 * lin_sum[1] + 0.114 * lin_sum[2]) / n;
    println!(
        "mean NTSC luma: raw {:.4} vs decoded {:.4} (albedo lift x{:.2})",
        raw_l,
        lin_l,
        raw_l / lin_l
    );
}

// ---------------------------------------------------------------------------
// シーン描画実測
// ---------------------------------------------------------------------------

fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    let features = adapter.features();
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("look-inventory-test"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

fn build_vfs() -> VfsManager {
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(Path::new(MESHES_BSA_PATH)).expect("open meshes bsa"));
    vfs.add_bsa(
        fo3_bsa::BsaArchive::open(Path::new(TEXTURES_BSA_PATH)).expect("open textures bsa"),
    );
    vfs
}

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    master: Arc<EsmMasterContext>,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
}

fn build_rig() -> Option<Rig> {
    if !Path::new(ESM_PATH).exists() || !Path::new(MESHES_BSA_PATH).exists() {
        eprintln!("実データが無いためスキップ");
        return None;
    }
    let (device, queue) = headless_device()?;
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba16Float);
    let order = fo3_esm::LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = Arc::new(EsmMasterContext::load_from_load_order(&order).expect("load master"));
    Some(Rig {
        device,
        queue,
        context,
        master,
        nif_cache: NifCache::new(),
        texture_cache: HashMap::new(),
    })
}

impl Rig {
    fn load(&mut self, edid: &str) -> LoadedSceneResult {
        let mut vfs = build_vfs();
        load_scene(
            &self.device,
            &self.queue,
            &self.context,
            ESM_DIR,
            &GameTarget::Cell(edid.to_string()),
            &mut vfs,
            &self.master,
            &mut self.nif_cache,
            &mut self.texture_cache,
            None,
        )
    }
}

fn camera_looking(eye: Vec3, target: Vec3) -> OrbitCamera {
    let fwd = (target - eye).normalize();
    OrbitCamera {
        target,
        distance: eye.distance(target),
        pitch: fwd.z.asin(),
        yaw: fwd.y.atan2(fwd.x),
        aspect: W as f32 / H as f32,
        override_eye: Some(eye),
        ..Default::default()
    }
}

fn f16_to_f32(bits: u16) -> f32 {
    let sign = ((bits >> 15) & 1) as u32;
    let exp = ((bits >> 10) & 0x1f) as i32;
    let frac = (bits & 0x3ff) as u32;
    let v = if exp == 0 {
        (frac as f32) * 2f32.powi(-24)
    } else if exp == 31 {
        if frac == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        (1.0 + frac as f32 / 1024.0) * 2f32.powi(exp - 15)
    };
    if sign == 1 {
        -v
    } else {
        v
    }
}

struct Pass {
    bind_group: wgpu::BindGroup,
    camera_buffer: wgpu::Buffer,
    lighting_buffer: wgpu::Buffer,
    light_uniform: LightingUniform,
}

fn prepare_pass(rig: &Rig, loaded: &LoadedSceneResult, camera: &OrbitCamera) -> Pass {
    let device = &rig.device;
    let queue = &rig.queue;
    let uniform = camera.build_uniform();
    let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Camera Buffer"),
        size: std::mem::size_of_val(&uniform) as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&camera_buffer, 0, bytemuck::cast_slice(&[uniform]));
    let mut lights = loaded.placed_lights.clone();
    lights.extend(loaded.scene.nif_lights.iter().copied());
    let light_uniform = LightingUniform::from_cell_lighting_with_focus(
        loaded.cell_lighting.as_ref(),
        &lights,
        camera.eye_position(),
        Some(camera.target),
    );
    let lighting_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Lighting Buffer"),
        size: std::mem::size_of_val(&light_uniform) as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&lighting_buffer, 0, bytemuck::cast_slice(&[light_uniform]));
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Camera & Lighting Bind Group"),
        layout: &rig.context.camera_bind_group_layout,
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
                resource: wgpu::BindingResource::TextureView(&rig.context.shadow_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(&rig.context.shadow_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: rig.context.shadow_light_buffer.as_entire_binding(),
            },
        ],
    });
    Pass {
        bind_group,
        camera_buffer,
        lighting_buffer,
        light_uniform,
    }
}

fn render_scene_pass(
    rig: &Rig,
    loaded: &LoadedSceneResult,
    camera: &OrbitCamera,
    pass: &Pass,
    target_view: &wgpu::TextureView,
    encoder: &mut wgpu::CommandEncoder,
) {
    let context = &rig.context;
    let dir_light_dir = Vec3::new(
        pass.light_uniform.dir_light_dir[0],
        pass.light_uniform.dir_light_dir[1],
        pass.light_uniform.dir_light_dir[2],
    );
    loaded.scene.render_shadow(
        encoder,
        context,
        &rig.queue,
        dir_light_dir,
        camera.target,
        2800.0,
    );
    let depth_view = RenderContext::create_depth_texture(&rig.device, W, H);
    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("Look Measure Main Pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target_view,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(loaded.clear_color),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    rpass.set_bind_group(0, &pass.bind_group, &[]);
    loaded
        .scene
        .render_with_camera_pos(&mut rpass, context, Some(camera.eye_position()));
}

fn readback_rgba8(rig: &Rig, tex: &wgpu::Texture) -> Vec<[u8; 4]> {
    let device = &rig.device;
    let padded_row = (W * 4).div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Readback8"),
        size: (padded_row * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    rig.queue.submit([encoder.finish()]);
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map").expect("map ok");
    let data = slice.get_mapped_range();
    let mut out = Vec::with_capacity((W * H) as usize);
    for y in 0..H as usize {
        let row = &data[y * padded_row as usize..y * padded_row as usize + (W * 4) as usize];
        for px in row.chunks_exact(4) {
            out.push([px[0], px[1], px[2], px[3]]);
        }
    }
    out
}

fn readback_hdr(rig: &Rig, tex: &wgpu::Texture) -> Vec<[f32; 3]> {
    let device = &rig.device;
    let padded_row = (W * 8).div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ReadbackHDR"),
        size: (padded_row * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    rig.queue.submit([encoder.finish()]);
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map").expect("map ok");
    let data = slice.get_mapped_range();
    let mut out = Vec::with_capacity((W * H) as usize);
    for y in 0..H as usize {
        let row = &data[y * padded_row as usize..y * padded_row as usize + (W * 8) as usize];
        for px in row.chunks_exact(8) {
            let r = f16_to_f32(u16::from_le_bytes([px[0], px[1]]));
            let g = f16_to_f32(u16::from_le_bytes([px[2], px[3]]));
            let b = f16_to_f32(u16::from_le_bytes([px[4], px[5]]));
            out.push([r, g, b]);
        }
    }
    out
}

#[derive(Default, Clone, Copy)]
struct Stats {
    mean: f32,
    median: f32,
    p95: f32,
    blown: f32,
    dark: f32,
}

fn luma_stats(lumas: &[f32]) -> Stats {
    let mut sorted = lumas.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len();
    let mean = sorted.iter().sum::<f32>() / n as f32;
    Stats {
        mean,
        median: sorted[n / 2],
        p95: sorted[(n as f32 * 0.95) as usize],
        blown: sorted.iter().filter(|&&v| v >= 250.0 / 255.0).count() as f32 / n as f32,
        dark: sorted.iter().filter(|&&v| v <= 12.0 / 255.0).count() as f32 / n as f32,
    }
}

fn ntsc(c: [f32; 3]) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

/// 本作現行 COMPOSITE_FS の CPU レプリカ (ブルーム・全画面ブラーなし)。
fn replica_port(hdr: [f32; 3], p: &PostParams) -> [f32; 3] {
    let mut c = [
        hdr[0] * p.exposure,
        hdr[1] * p.exposure,
        hdr[2] * p.exposure,
    ];
    let luma = ntsc(c);
    for i in 0..3 {
        c[i] = luma + (c[i] - luma) * p.saturation;
    }
    for i in 0..3 {
        c[i] = (c[i] * p.brightness - 0.5) * p.contrast + 0.5;
        c[i] = c[i].max(0.0);
    }
    let w = p.white;
    for i in 0..3 {
        c[i] = c[i] * (1.0 + c[i] / (w * w)) / (1.0 + c[i]);
    }
    let ta = p.tint[3].clamp(0.0, 1.0);
    for i in 0..3 {
        c[i] = c[i] + (p.tint[i] - c[i]) * ta;
    }
    let fa = p.fade[3].clamp(0.0, 1.0);
    for i in 0..3 {
        c[i] = c[i] + (p.fade[i] - c[i]) * fa;
        c[i] = c[i].clamp(0.0, 1.0);
    }
    c
}

/// 原典 ISHDRBLENDINSHADERCIN の構造の CPU レプリカ (ブルーム加算なし、
/// HDRParam 露出スケールは fill 未同定のため含まない = S18D-3 隣接)。
/// 彩度 → tint (目標 = 適用前輝度 × Tint.rgb) → 明度/コントラスト →
/// フェード、全て HDR 空間で、最後は書込クランプのみ (トーンマップなし)。
fn replica_original(hdr: [f32; 3], p: &PostParams) -> [f32; 3] {
    let mut c = hdr;
    let luma = ntsc(c);
    for i in 0..3 {
        c[i] = luma + (c[i] - luma) * p.saturation;
    }
    let ta = p.tint[3].clamp(0.0, 1.0);
    for i in 0..3 {
        let target = luma * p.tint[i];
        c[i] = c[i] + (target - c[i]) * ta;
    }
    for i in 0..3 {
        c[i] = p.contrast * (p.brightness * c[i] - 0.5) + 0.5;
    }
    let fa = p.fade[3].clamp(0.0, 1.0);
    for i in 0..3 {
        c[i] = c[i] + (p.fade[i] - c[i]) * fa;
        c[i] = c[i].clamp(0.0, 1.0);
    }
    c
}

fn measure_scene(
    rig: &Rig,
    label: &str,
    loaded: &LoadedSceneResult,
    camera: &OrbitCamera,
    params: &PostParams,
) {
    let device = &rig.device;
    let pass = prepare_pass(rig, loaded, camera);

    // 自前 HDR ターゲットへ描き、HDR 入力を採取する
    let hdr_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Look HDR"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let hdr_view = hdr_tex.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    render_scene_pass(rig, loaded, camera, &pass, &hdr_view, &mut encoder);
    rig.queue.submit([encoder.finish()]);
    let hdr = readback_hdr(rig, &hdr_tex);
    let hdr_lumas: Vec<f32> = hdr.iter().map(|&c| ntsc(c)).collect();
    let hs = luma_stats(&hdr_lumas);
    let over1 = hdr_lumas.iter().filter(|&&v| v > 1.0).count() as f32 / hdr_lumas.len() as f32;
    let over3 = hdr_lumas.iter().filter(|&&v| v > 3.0).count() as f32 / hdr_lumas.len() as f32;
    let max_l = hdr_lumas.iter().fold(0.0f32, |a, &b| a.max(b));
    println!(
        "[{}] HDR input: mean={:.4} median={:.4} p95={:.4} max={:.2} %>1.0={:.4} %>3.0(threshold)={:.4}",
        label, hs.mean, hs.median, hs.p95, max_l, over1, over3
    );

    // CPU レプリカ 2 種 (グレード数式のみの差)
    let port_l: Vec<f32> = hdr.iter().map(|&c| ntsc(replica_port(c, params))).collect();
    let orig_l: Vec<f32> = hdr
        .iter()
        .map(|&c| ntsc(replica_original(c, params)))
        .collect();
    let ps = luma_stats(&port_l);
    let os = luma_stats(&orig_l);
    println!(
        "[{}] replica PORT grade: mean={:.4} median={:.4} p95={:.4} blown={:.4} dark={:.4}",
        label, ps.mean, ps.median, ps.p95, ps.blown, ps.dark
    );
    println!(
        "[{}] replica ORIG grade: mean={:.4} median={:.4} p95={:.4} blown={:.4} dark={:.4}",
        label, os.mean, os.median, os.p95, os.blown, os.dark
    );

    // 本番 PostChain 合成 (ブルーム込み)
    let chain = PostChain::new(device, wgpu::TextureFormat::Rgba8UnormSrgb, W, H);
    let mut encoder = device.create_command_encoder(&Default::default());
    render_scene_pass(rig, loaded, camera, &pass, &chain.hdr_view, &mut encoder);
    let out_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Look Output"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let out_view = out_tex.create_view(&Default::default());
    chain.composite(device, &mut encoder, &rig.queue, &out_view, params);
    rig.queue.submit([encoder.finish()]);
    let out = readback_rgba8(rig, &out_tex);
    let out_l: Vec<f32> = out
        .iter()
        .map(|p| {
            (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) / 255.0
        })
        .collect();
    let fs = luma_stats(&out_l);
    println!(
        "[{}] PRODUCTION composite: mean={:.4} median={:.4} p95={:.4} blown={:.4} dark={:.4} | placed_lights={} nif_lights={} visible_meshes={}",
        label,
        fs.mean,
        fs.median,
        fs.p95,
        fs.blown,
        fs.dark,
        loaded.placed_lights.len(),
        loaded.scene.nif_lights.len(),
        loaded.scene.meshes.iter().filter(|m| m.is_visible).count()
    );
    assert!(fs.mean > 0.01 && fs.mean < 0.99, "描画が退化していないこと");
}

#[test]
fn vault_rooms_look_measure() {
    let Some(mut rig) = build_rig() else { return };

    // --- CG00 出産室 (Vault101d) ---
    let loaded = rig.load("Vault101d");
    let imgs = rig
        .master
        .imgs_map
        .get(&loaded.image_space.expect("解決済み"))
        .expect("IMGS 実在")
        .clone();
    assert_eq!(imgs.edid, "VaultImageSpace01");
    let mut st = ImageSpaceState::new();
    st.base = Some(imgs);
    let params = st.evaluate();
    let target = Vec3::new(-5382.16, -7282.92, 7740.28);
    let eye = target + Vec3::new(60.0, 300.0, 55.0);
    measure_scene(&rig, "CG00 birth room", &loaded, &camera_looking(eye, target), &params);

    // --- CG01 プレイペン視点 (Vault101d) ---
    let dad = Vec3::new(-2601.18, -5426.61, 7424.0);
    let eye = Vec3::new(-2542.0, -5700.0, 7471.0);
    measure_scene(&rig, "CG01 playpen", &loaded, &camera_looking(eye, dad), &params);

    // --- CG02 パーティ会場 (Vault101a) ---
    let loaded_a = rig.load("Vault101a");
    let imgs_a = rig
        .master
        .imgs_map
        .get(&loaded_a.image_space.expect("解決済み"))
        .expect("IMGS 実在")
        .clone();
    assert_eq!(imgs_a.edid, "VaultImageSpace01");
    let mut st_a = ImageSpaceState::new();
    st_a.base = Some(imgs_a);
    let params_a = st_a.evaluate();
    let centers: Vec<Vec3> = loaded_a
        .scene
        .meshes
        .iter()
        .filter(|m| m.is_visible)
        .map(|m| m.world_center)
        .collect();
    assert!(!centers.is_empty(), "可視メッシュがあること");
    let center = centers.iter().fold(Vec3::ZERO, |acc, c| acc + *c) / centers.len() as f32;
    let eye = center + Vec3::new(42.0, 42.0, 27.0);
    measure_scene(
        &rig,
        "CG02 Vault101a centroid",
        &loaded_a,
        &camera_looking(eye, center),
        &params_a,
    );
}
