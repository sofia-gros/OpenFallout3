//! 材質・エフェクト機構クラスタ (S-RND-1/2/3, S-TEX-1) の実データ検証。
//!
//! 検証内容:
//! - `ProjectorLightFX01.nif` (遺伝子プロジェクターの光コーン) が
//!   NiTexturingProperty としてパースされ (Unknown 落ちしない)、
//!   実テクスチャパスが解決され、そのテクスチャが Textures BSA に
//!   実在すること (S-RND-3)。
//! - Vault / Clutter 系 NIF の走査で、slot 2 グローマップが
//!   本番の `find_texture_paths` で採用されること (S-TEX-1)。
//!   旧規則 (F3SF2 bit 6 ゲート) では採用 0 件だった。
//! - 光コーンを lavapipe で描画し、テクスチャ有り/無し (白
//!   フォールバック) の描画結果が実質的に異なること = 実テクスチャ
//!   が画面に届いていること (S-RND-3 + S-RND-2 のブレンド経路)。
//! - メッシュ構築時にブレンドバリアントが生成され、描画側の
//!   キャッシュ参照で取得できること (S-RND-2)。
//!
//! BSA が無い環境ではスキップする。

use std::io::Cursor;

use fo3_bsa::BsaArchive;
use fo3_nif::{NifBlock, NifFile};
use fo3_render::camera::OrbitCamera;
use fo3_render::lighting::LightingUniform;
use fo3_render::pipeline::RenderContext;
use fo3_render::scene::{find_texture_paths, RenderScene};
use fo3_vfs::VfsManager;
use glam::Vec3;
use wgpu::util::DeviceExt;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const W: u32 = 256;
const H: u32 = 256;

fn vfs_with(names: &[&str]) -> Option<VfsManager> {
    let mut vfs = VfsManager::new();
    for name in names {
        let path = format!("{}/{}", DATA_DIR, name);
        if !std::path::Path::new(&path).exists() {
            return None;
        }
        let bsa = BsaArchive::open(&path).unwrap_or_else(|e| panic!("open {}: {:?}", path, e));
        vfs.add_bsa(bsa);
    }
    Some(vfs)
}

fn find_path(vfs: &VfsManager, suffix: &str) -> Option<String> {
    let suffix_l = suffix.to_ascii_lowercase();
    vfs.all_file_paths()
        .into_iter()
        .find(|p| p.to_ascii_lowercase().ends_with(&suffix_l))
}

fn load_nif(vfs: &mut VfsManager, suffix: &str) -> Option<(String, NifFile)> {
    let path = find_path(vfs, suffix)?;
    let bytes = vfs.read(&path).ok()?;
    let nif = NifFile::read(&mut Cursor::new(bytes)).ok()?;
    Some((path, nif))
}

/// ジオメトリブロック (NiTriShape / NiTriStrips) のプロパティ列を列挙する。
fn geometry_properties(nif: &NifFile) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    for block in &nif.blocks {
        match block {
            NifBlock::NiTriShape(shape) => out.push(shape.geom.av.properties.clone()),
            NifBlock::NiTriStrips(shape) => out.push(shape.geom.av.properties.clone()),
            _ => {}
        }
    }
    out
}

#[test]
fn projector_cone_texturing_property_resolves_real_texture() {
    let Some(mut vfs) = vfs_with(&["Fallout - Meshes.bsa", "Fallout - Textures.bsa"]) else {
        eprintln!("skip: game-data not present");
        return;
    };
    let (path, nif) = load_nif(&mut vfs, "projectorlightfx01.nif")
        .expect("ProjectorLightFX01.nif が Meshes BSA にあること");
    eprintln!("cone nif: {}", path);

    // S-RND-3: NiTexturingProperty / NiSourceTexture が型付きでパースされる
    let texturing_count = nif
        .blocks
        .iter()
        .filter(|b| matches!(b, NifBlock::NiTexturingProperty(_)))
        .count();
    let source_count = nif
        .blocks
        .iter()
        .filter(|b| matches!(b, NifBlock::NiSourceTexture(_)))
        .count();
    if source_count == 0 {
        // 診断: ブロック一覧と Unknown の型名、TexDesc の参照先を出す
        for (i, b) in nif.blocks.iter().enumerate() {
            match b {
                NifBlock::Unknown { type_name, data } => {
                    eprintln!("block {}: Unknown({}) {} bytes", i, type_name, data.len());
                    if type_name == "NiSourceTexture" {
                        let hex: Vec<String> =
                            data.iter().map(|b| format!("{:02x}", b)).collect();
                        eprintln!("  bytes: {}", hex.join(" "));
                    }
                }
                NifBlock::NiTexturingProperty(p) => {
                    eprintln!(
                        "block {}: NiTexturingProperty count={} base={:?} normal={:?} glow={:?}",
                        i,
                        p.texture_count,
                        p.base_texture.as_ref().map(|d| d.source),
                        p.normal_texture.as_ref().map(|d| d.source),
                        p.glow_texture.as_ref().map(|d| d.source),
                    );
                }
                other => {
                    eprintln!("block {}: {:?}", i, std::mem::discriminant(other));
                }
            }
        }
    }
    assert!(
        texturing_count >= 1,
        "NiTexturingProperty がパースされていない (Unknown 落ち)"
    );
    assert!(source_count >= 1, "NiSourceTexture がパースされていない");

    // ジオメトリのテクスチャ解決: 実テクスチャが返り、BSA に実在する
    let mut resolved_any = false;
    for props in geometry_properties(&nif) {
        let (diffuse, _normal, _glow) = find_texture_paths(&props, &nif);
        if let Some(d) = diffuse {
            eprintln!("cone diffuse: {}", d);
            assert!(
                vfs.read(&d).is_ok(),
                "解決されたテクスチャ {} が Textures BSA に無い",
                d
            );
            resolved_any = true;
        }
    }
    assert!(
        resolved_any,
        "光コーンの diffuse が解決できない (白フォールバックのまま)"
    );
}

#[test]
fn glow_slot2_adopted_on_vault_path_nifs() {
    let Some(mut vfs) = vfs_with(&["Fallout - Meshes.bsa"]) else {
        eprintln!("skip: game-data not present");
        return;
    };
    // チュートリアル経路 (Vault 系 + プロジェクター周辺) の NIF を走査
    let candidates: Vec<String> = vfs
        .all_file_paths()
        .into_iter()
        .filter(|p| {
            let l = p.to_ascii_lowercase();
            l.ends_with(".nif")
                && (l.contains("vault") || l.contains("projector") || l.contains("clutter"))
        })
        .collect();
    assert!(!candidates.is_empty());

    let mut scanned = 0usize;
    let mut glow_adopted = 0usize;
    let mut glow_examples: Vec<String> = Vec::new();
    for path in &candidates {
        let Ok(bytes) = vfs.read(path) else { continue };
        let Ok(nif) = NifFile::read(&mut Cursor::new(bytes)) else {
            continue;
        };
        scanned += 1;
        for props in geometry_properties(&nif) {
            let (_d, _n, glow) = find_texture_paths(&props, &nif);
            if let Some(g) = glow {
                glow_adopted += 1;
                if glow_examples.len() < 5 {
                    glow_examples.push(format!("{} -> {}", path, g));
                }
            }
        }
    }
    eprintln!(
        "走査 {} NIF / グロー採用ジオメトリ {} 件: {:?}",
        scanned, glow_adopted, glow_examples
    );
    // 旧規則 (F3SF2 bit 6 ゲート) では全経路で採用 0 件だった
    assert!(
        glow_adopted > 0,
        "slot 2 グローが 1 件も採用されていない (S-TEX-1 未解消)"
    );
}

fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))?;
    // 本番 (fo3_game) と同様に BC 圧縮テクスチャ機能を要求する
    // (実テクスチャは DXT 形式のため必須)。
    let features = adapter.features() & wgpu::Features::TEXTURE_COMPRESSION_BC;
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("effects-mechanism-test"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()?;
    Some((device, queue))
}

/// シーンをオフスクリーン描画して RGBA ピクセルを返す。
fn render_scene(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    context: &RenderContext,
    scene: &RenderScene,
) -> Vec<u8> {
    let center = scene.bounds_center;
    let radius = scene.bounds_radius.max(10.0);
    let eye = center + Vec3::new(radius * 0.9, -radius * 1.1, radius * 0.55);
    let mut cam = OrbitCamera::new(W as f32 / H as f32);
    let fwd = (center - eye).normalize();
    cam.pitch = fwd.z.asin();
    cam.yaw = fwd.y.atan2(fwd.x);
    cam.override_eye = Some(eye);
    cam.target = center;

    let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("test camera"),
        contents: bytemuck::bytes_of(&cam.build_uniform()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let mut lighting = LightingUniform::default();
    lighting.ambient_color = [0.5, 0.5, 0.5, 1.0];
    lighting.dir_light_color = [1.0, 1.0, 1.0, 0.0];
    lighting.dir_light_dir = [0.3, -0.4, 0.85, 0.0];
    lighting.fog_color_near = [0.0, 0.0, 0.0, 10_000_000.0];
    lighting.fog_far_power = [20_000_000.0, 1.0, 0.0, 0.0];
    let lighting_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("test lighting"),
        contents: bytemuck::bytes_of(&lighting),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let group0 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("test group0"),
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

    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("test color"),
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
    let color_view = color.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_view = RenderContext::create_depth_texture(device, W, H);
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    scene.render_shadow(&mut encoder, context, queue, Vec3::new(0.3, -0.4, 0.85), center, radius * 4.0);
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("test main pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.05,
                        g: 0.05,
                        b: 0.08,
                        a: 1.0,
                    }),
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
        pass.set_bind_group(0, &group0, &[]);
        scene.render_with_camera_pos(&mut pass, context, Some(eye));
    }
    let row_bytes = W * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("test readback"),
        size: (padded * H) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &color,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map callback").expect("map ok");
    let data = slice.get_mapped_range();
    let mut out = Vec::with_capacity((row_bytes * H) as usize);
    for row in 0..H {
        let start = (row * padded) as usize;
        out.extend_from_slice(&data[start..start + row_bytes as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

#[test]
fn projector_cone_renders_with_real_texture_and_blend_variant() {
    let Some((device, queue)) = headless_device() else {
        eprintln!("skip: no GPU adapter (lavapipe)");
        return;
    };
    let Some(mut vfs_full) = vfs_with(&["Fallout - Meshes.bsa", "Fallout - Textures.bsa"]) else {
        eprintln!("skip: game-data not present");
        return;
    };
    let Some((_p, nif)) = load_nif(&mut vfs_full, "projectorlightfx01.nif") else {
        eprintln!("skip: cone nif not found");
        return;
    };
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let scene = RenderScene::from_nif(&device, &queue, &context, &nif, &mut vfs_full);
    assert!(!scene.meshes.is_empty(), "コーンのメッシュが構築されていない");

    // S-RND-2: ブレンド有効メッシュがあれば、構築時点でバリアントが
    // キャッシュに存在し、係数組が NiAlphaProperty と一致すること
    let mut blend_checked = 0usize;
    for mesh in &scene.meshes {
        if let Some((src_func, dst_func)) = mesh.blend_funcs {
            let key = fo3_render::blend::BlendVariantKey {
                skinned: false,
                depth_write: false,
                src_func,
                dst_func,
            };
            assert!(
                context.blend_variant_cached(key).is_some(),
                "ブレンドバリアント ({},{}) が構築時に生成されていない",
                src_func,
                dst_func
            );
            blend_checked += 1;
        }
    }
    eprintln!("cone meshes: {} / blend meshes: {}", scene.meshes.len(), blend_checked);

    let px_textured = render_scene(&device, &queue, &context, &scene);

    // テクスチャ無し VFS (白フォールバック) で同じシーンを描く
    let Some(mut vfs_mesh_only) = vfs_with(&["Fallout - Meshes.bsa"]) else {
        return;
    };
    let scene_white =
        RenderScene::from_nif(&device, &queue, &context, &nif, &mut vfs_mesh_only);
    let px_white = render_scene(&device, &queue, &context, &scene_white);

    // 描画差分: 2 つのシーン構築の唯一の違いはテクスチャの有無
    // (白フォールバック) なので、実テクスチャが画面に届いていれば
    // 相当数の画素が変わる。届いていなければ描画は完全一致する。
    // (コーン NIF には背景プレーン等も含まれ被覆率は指標にならない
    // ため、差分画素の絶対数で判定する。)
    let mut non_clear = 0usize;
    let mut differ = 0usize;
    for i in (0..px_textured.len()).step_by(4) {
        let is_clear = px_textured[i] <= 16 && px_textured[i + 1] <= 16 && px_textured[i + 2] <= 24;
        if !is_clear {
            non_clear += 1;
        }
        let d = (px_textured[i] as i32 - px_white[i] as i32).abs()
            + (px_textured[i + 1] as i32 - px_white[i + 1] as i32).abs()
            + (px_textured[i + 2] as i32 - px_white[i + 2] as i32).abs();
        if d > 30 {
            differ += 1;
        }
    }
    eprintln!(
        "textured non-clear px: {} / textured-vs-white differ: {}",
        non_clear, differ
    );
    assert!(non_clear > 100, "コーンが画面に描かれていない");
    assert!(
        differ > 1000,
        "実テクスチャ描画と白フォールバック描画の差分が小さすぎる (テクスチャが届いていない)"
    );
}
