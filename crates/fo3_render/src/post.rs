//! # イメージスペース ポストチェーン (Phase 10c)
//!
//! IMGS / IMAD レコード駆動の HDR ポストプロセス:
//! シーン → HDR (Rgba16Float) → ブライトパス+分離ブラー (ブルーム) →
//! 合成 (露出、トーンマップ、彩度/明度/コントラスト、
//! ティント、フェード、全画面ブラー混合)。
//! 目の順応による露出駆動は原典の fill 経路が未同定のため適用しない
//! (シーム S18D-3、`ImageSpaceState::update` の注記参照)。
//!
//! パラメータ評価は [`ImageSpaceState`] が担う純ロジックで、
//! 現在セルの IMGS (CELL.XCIM) を基礎に、アクティブな IMAD スタックを
//! 経過時間で評価して重ねる。EDID 名の部分文字列マッチによる旧実装は
//! 廃止された (ビューアー側 update.rs 参照)。

use bytemuck::{Pod, Zeroable};
use fo3_esm::{ImadRecord, ImgsRecord};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct PostParams {
    /// 露出 (目の順応の現在値)
    pub exposure: f32,
    /// ブルーム閾値
    pub bloom_threshold: f32,
    /// ブルーム強度
    pub bloom_scale: f32,
    /// ブルームブラー半径 (ピクセル)
    pub bloom_blur_radius: f32,
    /// ホワイトポイント (トーンマップ)
    pub white: f32,
    /// 彩度
    pub saturation: f32,
    /// 明度
    pub brightness: f32,
    /// コントラスト
    pub contrast: f32,
    /// ティント色 (rgb) + 量 (a)
    pub tint: [f32; 4],
    /// フェード色 (rgb) + 量 (a)
    pub fade: [f32; 4],
    /// 全画面ブラー半径 (0 = 無効)
    pub fullscreen_blur: f32,
    pub _pad: [f32; 3],
}

impl Default for PostParams {
    fn default() -> Self {
        PostParams {
            exposure: 1.0,
            bloom_threshold: 1.0,
            bloom_scale: 0.7,
            bloom_blur_radius: 2.0,
            white: 1.0,
            saturation: 1.0,
            brightness: 1.0,
            contrast: 1.0,
            tint: [0.0, 0.0, 0.0, 0.0],
            fade: [0.0, 0.0, 0.0, 0.0],
            fullscreen_blur: 0.0,
            _pad: [0.0; 3],
        }
    }
}

/// アクティブな IMAD 1 件。
#[derive(Clone, Debug)]
pub struct ActiveImad {
    pub record: ImadRecord,
    pub elapsed: f32,
}

/// イメージスペースの評価状態 (純ロジック、単体テスト可能)。
#[derive(Clone, Debug, Default)]
pub struct ImageSpaceState {
    /// 現在の基礎 IMGS (セル XCIM 由来。無い場合は None = 既定値)
    pub base: Option<ImgsRecord>,
    /// アクティブな IMAD スタック (適用順)
    pub active: Vec<ActiveImad>,
    /// 露出の現在値。目の順応機構は未同定のため現行は初期値 1.0 の
    /// まま変化しない (シーム S18D-3、`update` の注記参照)。
    pub exposure: f32,
}

impl ImageSpaceState {
    pub fn new() -> Self {
        ImageSpaceState {
            base: None,
            active: Vec::new(),
            exposure: 1.0,
        }
    }

    /// IMAD をスタックへ積む (スクリプトの ApplyImageSpaceModifier 相当)。
    pub fn push_imad(&mut self, record: ImadRecord) {
        self.active.push(ActiveImad {
            record,
            elapsed: 0.0,
        });
    }

    /// 時間を進め、露出を順応させる。
    ///
    /// IMAD の `duration` はアニメーションのタイムライン長であって適用の
    /// 寿命ではない。原典では一度適用された修飾は `rimod`
    /// (RemoveImageSpaceModifier) で外されるまで残り、タイムライン終了後は
    /// 最終キーの値を保持する (`evaluate` の正規化時刻クランプがその前提)。
    /// ここで期限切れとして除去すると、ビューア側の「active_imods との
    /// 同期」が同じ修飾を再適用してしまい、フェードが周期的に最初から
    /// 再生される (CG00 出産シーンの暗転ループの原因)。
    pub fn update(&mut self, dt: f32) {
        for a in &mut self.active {
            a.elapsed += dt;
        }
        // 露出順応は適用しない (シーム S18D-3)。
        //
        // 原典の目の順応は ISHDRADAPT シェーダが実測したシーン輝度で
        // 駆動する (出荷シェーダパッケージの命令列で確定: 順応済み輝度は
        // 係数 1 − HDRParam.z^TimingData.z で前回値と現在平均を補間し、
        // 輝度は HDRParam.w を上限にクランプする — evidence/shaders/
        // cinematic-decode-notes.md)。しかし IMGS DNAM のどの単語が
        // HDRParam / TimingData の各成分を埋めるかは同定できていない
        // (HDR 効果の動的状態 pVector4 経由であり、マネージャの HDR
        // ゲッタ GetHDREyeAdaptSpeed / GetHDRTargetLUM /
        // GetHDRUpperLUMClamp は逆コンパイルに宣言しか残っていない)。
        //
        // 旧実装は DNAM[1] の仮説名 eye_adapt_strength から
        // `strength * 0.18` (clamp 0.25–2.5、基礎なし時は speed 0.9 /
        // strength 5.0 の既定値) という発明式で目標露出を作っていた
        // (推測監査 A5)。同定できない以上は近似で誤魔化さず、露出は
        // 初期値 1.0 のまま順応を適用しない (fail-closed)。
    }

    /// 現在の PostParams を評価する。
    pub fn evaluate(&self) -> PostParams {
        let mut p = PostParams {
            exposure: self.exposure,
            ..Default::default()
        };
        if let Some(imgs) = &self.base {
            p.bloom_threshold = imgs.bloom_threshold();
            p.bloom_scale = imgs.bloom_scale();
            p.bloom_blur_radius = imgs.bloom_blur_radius();
            p.white = imgs.white();
            p.saturation = imgs.saturation();
            p.brightness = imgs.brightness();
            p.contrast = imgs.contrast();
            let t = imgs.tint();
            p.tint = [t.0, t.1, t.2, t.3];
        }
        for a in &self.active {
            let dur = if a.record.duration > 0.0 {
                a.record.duration
            } else {
                1.0
            };
            let u = (a.elapsed / dur).clamp(0.0, 1.0);
            // BNAM = ブラー半径 (全画面ブラー)
            if let Some(v) = a.record.sample_blur(u) {
                p.fullscreen_blur = v.max(0.0);
            }
            // TNAM = ティント
            if let Some(c) = a.record.sample_tint(u) {
                p.tint = c;
            }
            // NAM3 = フェード
            if let Some(c) = a.record.sample_fade(u) {
                p.fade = c;
            }
            // IAD スロットは適用しない (シーム: スロット ↔ IMGS フィールドの
            // 対応付けは未同定の仮説であり、実データが絶対値代入を否定する)。
            // 旧実装は「スロット番号 = IMGS DNAM フィールド番号」と仮定して
            // 2/3/4/11/12/13 を絶対値で上書きしていたが、Fallout3.esm の
            // 全 IMAD 112 件ではスロット 2 は全件 0 トラック、11/12/13 も
            // CG00 系を含む大半が 0 トラックであり、絶対値として適用すると
            // 彩度・明度・コントラストが 0 に潰れ、合成シェーダが全画素を
            // 一様な 0.5 グレーに帰着させる (CG00 出産シーンで画面が白/灰色に
            // 固まった不具合の原因。フェード量 1 の間は黒/白に隠れて見えない)。
            // 非ゼロトラックを持つのは天候系 ISFX のみで、その値域
            // (例: スロット 11 に 2.5〜3.0) も絶対値の彩度としては原典の
            // 表示と両立しない。名前付きスカラープロパティ (scalar_props) と
            // 同じく、対応付けが同定されるまで評価へ混ぜない。
        }
        p
    }
}

// ---------------------------------------------------------------------------
// GPU チェーン
// ---------------------------------------------------------------------------

const FULLSCREEN_VS: &str = r#"
struct VsOut { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VsOut {
    var out: VsOut;
    let x = f32(i32(idx & 1u) * 4 - 1);
    let y = f32(i32(idx & 2u) * 2 - 1);
    out.clip = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return out;
}
"#;

const BRIGHT_FS: &str = r#"
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
struct P { exposure: f32, bloom_threshold: f32, bloom_scale: f32, bloom_blur_radius: f32,
           white: f32, saturation: f32, brightness: f32, contrast: f32,
           tint: vec4<f32>, fade: vec4<f32>, fullscreen_blur: f32, _p0: f32, _p1: f32, _p2: f32 }
@group(0) @binding(2) var<uniform> params: P;
@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let c = textureSample(tex, samp, uv).rgb * params.exposure;
    let l = max(max(c.r, c.g), c.b);
    let w = smoothstep(params.bloom_threshold, params.bloom_threshold + 1.0, l);
    return vec4<f32>(c * w, 1.0);
}
"#;

const BLUR_FS: &str = r#"
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
struct B { direction: vec2<f32>, radius: f32, _pad: f32 }
@group(0) @binding(2) var<uniform> blur: B;
@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let texel = blur.direction; // direction * texel size (premultiplied CPU-side)
    var sum = textureSampleLevel(tex, samp, uv, 0.0).rgb * 0.227027;
    // 9-tap Gaussian, unrolled with literal offsets/weights and
    // textureSampleLevel (explicit LOD 0; the bloom targets have a single
    // mip level, so this is identical to textureSample there).
    // The previous form -- a for loop over dynamically indexed local
    // arrays (offsets[i] / weights[i]) with implicit-derivative
    // textureSample inside the loop -- crashed the NVIDIA Vulkan driver
    // (nvoglv64.dll) inside vkCreateGraphicsPipelines for this pipeline.
    // See CRASHFIX-STATUS.md.
    let o1 = texel * 1.3846153 * blur.radius * 0.25;
    let o2 = texel * 3.2307692 * blur.radius * 0.25;
    let o3 = texel * 5.076923 * blur.radius * 0.25;
    let o4 = texel * 6.923077 * blur.radius * 0.25;
    sum += textureSampleLevel(tex, samp, uv + o1, 0.0).rgb * 0.3162162;
    sum += textureSampleLevel(tex, samp, uv - o1, 0.0).rgb * 0.3162162;
    sum += textureSampleLevel(tex, samp, uv + o2, 0.0).rgb * 0.0702703;
    sum += textureSampleLevel(tex, samp, uv - o2, 0.0).rgb * 0.0702703;
    sum += textureSampleLevel(tex, samp, uv + o3, 0.0).rgb * 0.0143782;
    sum += textureSampleLevel(tex, samp, uv - o3, 0.0).rgb * 0.0143782;
    sum += textureSampleLevel(tex, samp, uv + o4, 0.0).rgb * 0.0017435;
    sum += textureSampleLevel(tex, samp, uv - o4, 0.0).rgb * 0.0017435;
    return vec4<f32>(sum, 1.0);
}
"#;

const COMPOSITE_FS: &str = r#"
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(3) var bloom_tex: texture_2d<f32>;
struct P { exposure: f32, bloom_threshold: f32, bloom_scale: f32, bloom_blur_radius: f32,
           white: f32, saturation: f32, brightness: f32, contrast: f32,
           tint: vec4<f32>, fade: vec4<f32>, fullscreen_blur: f32, _p0: f32, _p1: f32, _p2: f32 }
@group(0) @binding(2) var<uniform> params: P;
@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var c = textureSample(tex, samp, uv).rgb;
    // 全画面ブラー (IMAD BNAM): 中心サンプルとの混合で近似する
    if (params.fullscreen_blur > 0.01) {
        let b = textureSample(bloom_tex, samp, uv).rgb;
        let mixf = clamp(params.fullscreen_blur * 0.15, 0.0, 0.85);
        c = mix(c, b / max(params.exposure, 0.001), mixf);
    }
    c = c * params.exposure;
    let bloom = textureSample(bloom_tex, samp, uv).rgb;
    c += bloom * params.bloom_scale;
    // シネマティック項 (彩度・ティント・明度/コントラスト) は HDR 空間の
    // ままトーンマップ前に適用する (Step 18D、ティントは 2026-12-17 是正)。
    // 根拠: 実シェーダ ISHDRBLENDINSHADERCIN.pso (shaderpackage002.sdp)
    // の命令列 (evidence/shaders/cinematic-decode-notes.md 手順 4〜7):
    // ブルーム加算後の HDR 値について NTSC 輝度 (def c3 = 0.299/0.587/
    // 0.114) を取り、彩度 lerp → ティント lerp → Cz·(Cw·c − Cy) + Cy
    // の順に適用する。ISCinematic.pso (Cinematic は c0) も同一構造で、
    // 逆コンパイルの CinematicShader ディスクリプタ
    // (decomp src/staging/blk_00b80000_o2.cpp FUN_00b8ee90) も入力順
    // TINT / SATURATION / BRIGHT / CONTRAST を宣言する。
    // 旧実装はトーンマップ後の LDR で明度を掛けていたため、Reinhard
    // 通過後に 0.667 を超えた画素が全て 1.0 に潰れた (出産シーンの
    // 白飛ばし: 実測 p95 = 1.000、6.8% が 240 超)。
    // ピボット Cy = 0.5 は従来のパラメータ化を踏襲するシーム
    // (S18D-1: Cy の供給源 — HLSL 定数か DNAM[14] か — は未同定。
    // コントラスト 1.0 のレコードでは Cy は結果に影響しない)。
    let luma = dot(c, vec3<f32>(0.299, 0.587, 0.114));
    c = mix(vec3<f32>(luma), c, params.saturation);
    // ティント (シーム S18D-2 解消): 目標は Tint.rgb そのものではなく
    // 「シネマティック適用前の NTSC 輝度 × Tint.rgb」で、適用位置は
    // HDR 空間 (ブルーム加算後・明度/コントラスト変換前)。両シェーダ
    // とも mad 対で lerp(色, 輝度×Tint.rgb, Tint.w) を構成する
    // (decode-notes ISCinematic 手順 4 / ISHDRBLEND 手順 6。輝度は
    // 手順 4 で取った彩度適用前の値)。
    // 旧実装はトーンマップ後に mix(c, Tint.rgb, 量) としており、暗い
    // 画素が Tint 色の床に張り付いた (VaultImageSpace01 の量 0.65 では
    // 輝度 0.05 の画素が ≈0.63 まで浮く。LOOK 棚卸し §0 の実測:
    // CG02 会場の HDR 入力平均 0.052 → 本番合成 0.634 に対し、原典
    // 構造レプリカは 0.053)。
    c = mix(c, vec3<f32>(luma) * params.tint.rgb, clamp(params.tint.a, 0.0, 1.0));
    c = (c * params.brightness - 0.5) * params.contrast + 0.5;
    // 彩度のオーバーシュートで生じた負値はここで 0 に戻す (原典の
    // ブレンドパスは負値を LDR ターゲットへの書込時にクランプする。
    // 本作の Reinhard は負値域で分母が反転するため、その前段で揃える)。
    c = max(c, vec3<f32>(0.0));
    // トーンマップ (Reinhard 拡張: white で頭打ち)
    let w = params.white;
    c = c * (1.0 + c / (w * w)) / (1.0 + c);
    // フェードは原典では変換の後 (HDR 空間、書込クランプ前) だが、
    // 本作の暫定トーンマップ基盤 (シーム S18D-6) がある間は変換後の
    // 位置に残す: HDR 空間へ移すと量 1.0 のフェードが Reinhard を
    // 通って目標色に到達しなくなる (CG00 の白フェードが白くならない)。
    // 基盤を原典の露出スケール+クランプへ置換する際に一緒に移す。
    c = mix(c, params.fade.rgb, clamp(params.fade.a, 0.0, 1.0));
    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

/// 映画提示モードのパススルーシェーダ。HDR バッファを一切グレーディング
/// せず、クランプのみでそのまま出す (`composite_movie` 専用)。
const PASSTHROUGH_FS: &str = r#"
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let c = textureSample(tex, samp, uv).rgb;
    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

/// HDR ポストチェーンの GPU リソース。
pub struct PostChain {
    pub width: u32,
    pub height: u32,
    hdr_texture: wgpu::Texture,
    pub hdr_view: wgpu::TextureView,
    bloom_a: wgpu::Texture,
    bloom_a_view: wgpu::TextureView,
    bloom_b: wgpu::Texture,
    bloom_b_view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    bright_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    movie_pipeline: wgpu::RenderPipeline,
    bind_layout: wgpu::BindGroupLayout,
    params_buffer: wgpu::Buffer,
    blur_buffer: wgpu::Buffer,
    surface_format: wgpu::TextureFormat,
}

impl PostChain {
    pub fn new(device: &wgpu::Device, surface_format: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let make_tex = |label: &str, w: u32, h: u32| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        };
        let hdr_texture = make_tex("Post HDR", width, height);
        let hdr_view = hdr_texture.create_view(&Default::default());
        let bw = (width / 2).max(1);
        let bh = (height / 2).max(1);
        let bloom_a = make_tex("Post Bloom A", bw, bh);
        let bloom_a_view = bloom_a.create_view(&Default::default());
        let bloom_b = make_tex("Post Bloom B", bw, bh);
        let bloom_b_view = bloom_b.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Post Sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Post Bind Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Post Pipeline Layout"),
            bind_group_layouts: &[&bind_layout],
            push_constant_ranges: &[],
        });
        let make_pipeline = |label: &str, fs_src: &str, format: wgpu::TextureFormat| {
            let vs = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(FULLSCREEN_VS.into()),
            });
            let fs = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(fs_src.into()),
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &vs,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &fs,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };
        let bright_pipeline = make_pipeline("Post Bright", BRIGHT_FS, wgpu::TextureFormat::Rgba16Float);
        let blur_pipeline = make_pipeline("Post Blur", BLUR_FS, wgpu::TextureFormat::Rgba16Float);
        let composite_pipeline = make_pipeline("Post Composite", COMPOSITE_FS, surface_format);
        let movie_pipeline = make_pipeline("Post Movie Present", PASSTHROUGH_FS, surface_format);
        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Post Params"),
            size: std::mem::size_of::<PostParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let blur_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Post Blur Params"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        PostChain {
            width,
            height,
            hdr_texture,
            hdr_view,
            bloom_a,
            bloom_a_view,
            bloom_b,
            bloom_b_view,
            sampler,
            bright_pipeline,
            blur_pipeline,
            composite_pipeline,
            movie_pipeline,
            bind_layout,
            params_buffer,
            blur_buffer,
            surface_format,
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        if width == self.width && height == self.height {
            return;
        }
        *self = PostChain::new(device, self.surface_format, width, height);
    }

    fn bind_group(
        &self,
        device: &wgpu::Device,
        src: &wgpu::TextureView,
        extra: Option<&wgpu::TextureView>,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Post Bind Group"),
            layout: &self.bind_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(src),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(extra.unwrap_or(src)),
                },
            ],
        })
    }

    /// HDR バッファからスワップチェーンへ合成する。
    pub fn composite(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        queue: &wgpu::Queue,
        output_view: &wgpu::TextureView,
        params: &PostParams,
    ) {
        queue.write_buffer(&self.params_buffer, 0, bytemuck::cast_slice(&[*params]));
        let bw = (self.width / 2).max(1) as f32;
        let bh = (self.height / 2).max(1) as f32;
        // 1) ブライトパス: HDR -> bloom A
        {
            let bg = self.bind_group(device, &self.hdr_view, None);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Post Bright Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.bloom_a_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.bright_pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.draw(0..3, 0..1);
        }
        // 2) 分離ブラー H: A -> B, V: B -> A
        for (src, dst, dir) in [
            (&self.bloom_a_view, &self.bloom_b_view, [1.0 / bw, 0.0]),
            (&self.bloom_b_view, &self.bloom_a_view, [0.0, 1.0 / bh]),
        ] {
            let blur_data: [f32; 4] = [dir[0], dir[1], params.bloom_blur_radius, 0.0];
            queue.write_buffer(&self.blur_buffer, 0, bytemuck::cast_slice(&[blur_data]));
            // blur パイプラインは binding 2 を blur パラメータとして読むため、
            // params バッファの代わりに blur バッファを結ぶ専用グループを作る
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Post Blur Bind Group"),
                layout: &self.bind_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(src),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: self.blur_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(src),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Post Blur Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: dst,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.blur_pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.draw(0..3, 0..1);
        }
        // 3) 合成: HDR + bloom A -> 出力
        {
            let bg = self.bind_group(device, &self.hdr_view, Some(&self.bloom_a_view));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Post Composite Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.composite_pipeline);
            pass.set_bind_group(0, &bg, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    /// 映画 (Bink) 提示モード: HDR バッファをイメージスペース・グレードを
    /// 一切適用せず、そのままスワップチェーンへ出す。
    ///
    /// 根拠 (Step 18A 調査報告 §1a・§2): 原典の映画提示はメインループ
    /// FUN_00872570 が BGSMoviePlayer で行う 2D 経路であり、現在のセルの
    /// TESImageSpace でグレーディングされる結び付きは逆コンパイルの
    /// どこにも無い。セルが存在しない局面での ImageSpaceManager の
    /// コンパイル済み既定ブロック (DAT_011ff940) は tint 量 0.0 であり、
    /// 原典の既定提示では映画にベールは発生し得ない。本作が映画フレーム
    /// まで基礎 IMGS (NewGame では VaultImageSpace01) でグレーディング
    /// していたことは、実機キャプチャの固定ベール色 (0.557, 0.635, 0.643)
    /// が同レコードの tint 数学で 0.003 以内に再現されることで同定された。
    /// よって映画提示では露出適応・トーンマップ・シネマティック項・
    /// tint・fade・ブルームを全て迂回する (弱めるのではなく適用しない)。
    /// ゲーム内 3D の提示は従来どおり [`Self::composite`] が担う。
    pub fn composite_movie(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        output_view: &wgpu::TextureView,
    ) {
        let bg = self.bind_group(device, &self.hdr_view, None);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Post Movie Present Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&self.movie_pipeline);
        pass.set_bind_group(0, &bg, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::{ImadColorKey, ImadRecord, ImadScalarKey, ImgsRecord};

    fn imgs() -> ImgsRecord {
        let mut fields = [0.0f32; 33];
        fields[2] = 3.0; // bloom blur
        fields[3] = 1.5; // bloom threshold
        fields[4] = 0.8; // bloom scale
        fields[6] = 1.4; // white
        fields[11] = 1.1; // saturation
        fields[12] = 1.0; // brightness
        fields[13] = 1.0; // contrast
        ImgsRecord {
            form_id: fo3_esm::FormId(1),
            edid: "test".to_string(),
            fields,
            dnam_tail: Vec::new(),
        }
    }

    #[test]
    fn exposure_never_uses_the_invented_strength_formula() {
        // 回帰防止 (監査 A5 / シーム S18D-3): 旧実装は DNAM[1] の仮説名
        // eye_adapt_strength から `strength * 0.18` の発明式で露出を
        // 動かしていた。原典の順応は実測シーン輝度駆動 (ISHDRADAPT)
        // であり、その fill は未同定のため、どれだけ時間を進めても
        // 露出は 1.0 から動かないことが現行の正しい振る舞い。
        let mut fields = [0.0f32; 33];
        fields[0] = 1.0; // 仮説名 eye adapt speed
        fields[1] = 9.0; // 仮説名 eye adapt strength (実データ最大級)
        let mut st = ImageSpaceState::new();
        st.base = Some(ImgsRecord {
            form_id: fo3_esm::FormId(6),
            edid: "adapt".to_string(),
            fields,
            dnam_tail: Vec::new(),
        });
        st.update(10.0);
        st.update(10.0);
        assert_eq!(st.exposure, 1.0, "露出が発明式で動かないこと");
        assert_eq!(st.evaluate().exposure, 1.0);
        // 基礎なしでも既定値 (0.9 / 5.0) の発明に落ちないこと
        let mut bare = ImageSpaceState::new();
        bare.update(10.0);
        assert_eq!(bare.exposure, 1.0);
    }

    #[test]
    fn base_imgs_drive_params() {
        let mut st = ImageSpaceState::new();
        st.base = Some(imgs());
        let p = st.evaluate();
        assert_eq!(p.bloom_threshold, 1.5);
        assert_eq!(p.bloom_scale, 0.8);
        assert_eq!(p.saturation, 1.1);
        assert_eq!(p.white, 1.4);
    }

    #[test]
    fn imad_fade_overrides_over_time() {
        let mut st = ImageSpaceState::new();
        let mut rec = ImadRecord {
            form_id: fo3_esm::FormId(2),
            edid: "fadeblack".to_string(),
            animatable: true,
            dnam_flags: 1,
            duration: 2.0,
            dnam_counts: Vec::new(),
            blur_radius: Vec::new(),
            tint: Vec::new(),
            fade: vec![
                ImadColorKey { time: 0.0, r: 0.0, g: 0.0, b: 0.0, amount: 0.0 },
                ImadColorKey { time: 1.0, r: 0.0, g: 0.0, b: 0.0, amount: 1.0 },
            ],
            scalar_props: Default::default(),
            iad_slots: vec![Vec::new(); 21],
        };
        let _ = &mut rec;
        st.push_imad(rec);
        st.update(1.0); // halfway
        let p = st.evaluate();
        assert!((p.fade[3] - 0.5).abs() < 0.01);
        assert_eq!(p.fade[0], 0.0);
    }

    #[test]
    fn imad_holds_final_keyframe_after_duration() {
        // duration はタイムライン長であり寿命ではない。時間を大きく
        // 進めても IMAD は除去されず、最終キーの値を保持すること
        // (除去するとビューア側の同期が再適用し、フェードが周期的に
        // 再生される — CG00 暗転ループの回帰防止)。
        let mut st = ImageSpaceState::new();
        let rec = ImadRecord {
            form_id: fo3_esm::FormId(4),
            edid: "fadehold".to_string(),
            animatable: true,
            dnam_flags: 1,
            duration: 1.0,
            dnam_counts: Vec::new(),
            blur_radius: Vec::new(),
            tint: Vec::new(),
            fade: vec![
                ImadColorKey { time: 0.0, r: 0.0, g: 0.0, b: 0.0, amount: 0.0 },
                ImadColorKey { time: 1.0, r: 0.0, g: 0.0, b: 0.0, amount: 1.0 },
            ],
            scalar_props: Default::default(),
            iad_slots: vec![Vec::new(); 21],
        };
        st.push_imad(rec);
        st.update(5.0); // duration (1.0) を大きく超過
        assert_eq!(st.active.len(), 1, "IMAD が期限切れで除去されないこと");
        let p = st.evaluate();
        assert!(
            (p.fade[3] - 1.0).abs() < 0.01,
            "最終キーの値を保持すること: {:?}",
            p.fade
        );
    }

    #[test]
    fn imad_zero_iad_tracks_do_not_zero_the_grade() {
        // 実データのパターン (CG00 系 IMAD は IAD スロットが全て
        // 0 トラック) で、IAD の推測適用が彩度・明度・コントラストを
        // 0 に潰さないこと。旧実装ではここが 0 になり、合成シェーダが
        // 全画素を一様な 0.5 グレーに帰着させた (出産シーン白固まり)。
        let mut st = ImageSpaceState::new();
        st.base = Some(imgs()); // saturation 1.1 / brightness 1.0 / contrast 1.0
        let mut iad_slots = vec![Vec::new(); 21];
        for slot in iad_slots.iter_mut() {
            *slot = vec![
                ImadScalarKey { time: 0.0, value: 0.0 },
                ImadScalarKey { time: 1.0, value: 0.0 },
            ];
        }
        let rec = ImadRecord {
            form_id: fo3_esm::FormId(5),
            edid: "birthlike".to_string(),
            animatable: true,
            dnam_flags: 1,
            duration: 2.0,
            dnam_counts: Vec::new(),
            blur_radius: Vec::new(),
            tint: Vec::new(),
            fade: vec![
                ImadColorKey { time: 0.0, r: 1.0, g: 1.0, b: 1.0, amount: 1.0 },
                ImadColorKey { time: 1.0, r: 1.0, g: 1.0, b: 1.0, amount: 0.0 },
            ],
            scalar_props: Default::default(),
            iad_slots,
        };
        st.push_imad(rec);
        st.update(3.0); // フェード完了後
        let p = st.evaluate();
        assert_eq!(p.fade[3], 0.0, "フェードは完了して量 0 になること");
        assert_eq!(p.saturation, 1.1, "彩度は基礎 IMGS の値を保つこと");
        assert_eq!(p.brightness, 1.0, "明度は基礎 IMGS の値を保つこと");
        assert_eq!(p.contrast, 1.0, "コントラストは基礎 IMGS の値を保つこと");
        assert_eq!(p.bloom_threshold, 1.5);
        assert_eq!(p.bloom_scale, 0.8);
        assert_eq!(p.bloom_blur_radius, 3.0);
    }

    #[test]
    fn imad_blur_scalar() {
        let mut st = ImageSpaceState::new();
        let rec = ImadRecord {
            form_id: fo3_esm::FormId(3),
            edid: "blur".to_string(),
            animatable: true,
            dnam_flags: 1,
            duration: 1.0,
            dnam_counts: Vec::new(),
            blur_radius: vec![
                ImadScalarKey { time: 0.0, value: 0.0 },
                ImadScalarKey { time: 1.0, value: 8.0 },
            ],
            tint: Vec::new(),
            fade: Vec::new(),
            scalar_props: Default::default(),
            iad_slots: vec![Vec::new(); 21],
        };
        st.push_imad(rec);
        st.update(0.5);
        let p = st.evaluate();
        assert!((p.fullscreen_blur - 4.0).abs() < 0.01);
    }
}
