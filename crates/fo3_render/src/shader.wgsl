// Fallout 3 単体メッシュビューアー用 WGSL シェーダー

struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
};

struct PointLight {
    pos_radius: vec4<f32>,
    color_falloff: vec4<f32>,
};

struct LightingUniform {
    ambient_color: vec4<f32>,
    dir_light_color: vec4<f32>,
    dir_light_dir: vec4<f32>,
    fog_color_near: vec4<f32>,
    fog_far_power: vec4<f32>,
    point_lights: array<PointLight, 32>,
};

struct ModelUniform {
    world: mat4x4<f32>,
    specular_color: vec4<f32>,
    emissive_color: vec4<f32>,
    tint_color: vec4<f32>,
    alpha_test: u32,
    alpha_test_func: u32,
    alpha_threshold: f32,
    has_glow_map: u32,
    fade_alpha: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(0) @binding(1)
var<uniform> lighting: LightingUniform;

@group(1) @binding(0)
var<uniform> model: ModelUniform;

@group(2) @binding(0)
var t_diffuse: texture_2d<f32>;
@group(2) @binding(1)
var s_diffuse: sampler;
@group(2) @binding(2)
var t_normal: texture_2d<f32>;
@group(2) @binding(3)
var t_glow: texture_2d<f32>;

// Phase 10c: シャドウマップ (指向性光)。
// FINISHER: バインドグループ上限 (4) 適合のため group 0 の binding 2-4 に畳み込み。
struct LightCamera {
    light_view_proj: mat4x4<f32>,
};

@group(0) @binding(2)
var t_shadow: texture_depth_2d;
@group(0) @binding(3)
var s_shadow: sampler_comparison;
@group(0) @binding(4)
var<uniform> light_cam: LightCamera;

fn shadow_factor(world_pos: vec3<f32>) -> f32 {
    let proj = light_cam.light_view_proj * vec4<f32>(world_pos, 1.0);
    if (proj.w <= 0.0) {
        return 1.0;
    }
    let ndc = proj.xyz / proj.w;
    if (ndc.x < -1.0 || ndc.x > 1.0 || ndc.y < -1.0 || ndc.y > 1.0 || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let texel = 1.0 / 2048.0;
    var sum = 0.0;
    for (var x = -1; x <= 1; x = x + 1) {
        for (var y = -1; y <= 1; y = y + 1) {
            sum = sum + textureSampleCompareLevel(
                t_shadow, s_shadow,
                uv + vec2<f32>(f32(x), f32(y)) * texel,
                ndc.z - 0.0008,
            );
        }
    }
    return sum / 9.0;
}

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) tangent: vec3<f32>,
    @location(5) bitangent: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) world_pos: vec3<f32>,
    @location(4) world_tangent: vec3<f32>,
    @location(5) world_bitangent: vec3<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let world_pos = model.world * vec4<f32>(in.position, 1.0);
    out.world_pos = world_pos.xyz;
    out.clip_position = camera.view_proj * world_pos;

    // 法線・接線ベクトルのワールド空間変換 (回転・スケール)
    out.world_normal = normalize((model.world * vec4<f32>(in.normal, 0.0)).xyz);
    out.world_tangent = (model.world * vec4<f32>(in.tangent, 0.0)).xyz;
    out.world_bitangent = (model.world * vec4<f32>(in.bitangent, 0.0)).xyz;

    out.uv = in.uv;
    out.color = in.color;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(t_diffuse, s_diffuse, in.uv);
    let base_color = tex_color * in.color * model.tint_color;

    // アルファテスト (NiAlphaProperty の動的カットアウト判定)
    // 参照元: references/nifskope/build/nif.xml:L1518, references/nifskope/src/gl/glproperty.cpp:L204-237
    if (model.alpha_test != 0u) {
        let alpha = base_color.a;
        let ref_val = model.alpha_threshold;
        var test_passed: bool = true;
        switch (model.alpha_test_func) {
            case 0u: { test_passed = true; } // TEST_ALWAYS
            case 1u: { test_passed = alpha < ref_val; } // TEST_LESS
            case 2u: { test_passed = abs(alpha - ref_val) < 0.0039; } // TEST_EQUAL (1/256 許容)
            case 3u: { test_passed = alpha <= ref_val; } // TEST_LESS_EQUAL
            case 4u: { test_passed = alpha > ref_val; } // TEST_GREATER (標準カットアウト)
            case 5u: { test_passed = abs(alpha - ref_val) >= 0.0039; } // TEST_NOT_EQUAL
            case 6u: { test_passed = alpha >= ref_val; } // TEST_GREATER_EQUAL
            case 7u: { test_passed = false; } // TEST_NEVER
            default: { test_passed = true; }
        }
        if (!test_passed) {
            discard;
        }
    }

    // 法線マップ (Slot 1: _n.dds) サンプリング
    // RGB: タンジェント空間法線 [-1, 1], A: グロス / スペキュラ強度
    // 参照元: references/openmw/components/nifosg/nifloader.cpp:L2401-2426
    let normal_sample = textureSample(t_normal, s_diffuse, in.uv);
    let gloss = normal_sample.a;

    // TBN 行列によるワールド空間法線の復元
    var N = normalize(in.world_normal);
    let t_len = length(in.world_tangent);
    let b_len = length(in.world_bitangent);
    if (t_len > 0.01 && b_len > 0.01) {
        let T = normalize(in.world_tangent);
        let B = normalize(in.world_bitangent);
        let tbn = mat3x3<f32>(T, B, N);
        let tangent_normal = normalize(normal_sample.rgb * 2.0 - 1.0);
        N = normalize(tbn * tangent_normal);
    }

    // カメラ視線方向ベクトル (ワールド空間)
    let V = normalize(camera.camera_pos.xyz - in.world_pos);

    // 1. 環境光 (Ambient)
    // 参照元: references/nifxml/nif.xml: NiAmbientLight, XCLL
    var diffuse_light = lighting.ambient_color.rgb;
    var specular_light = vec3<f32>(0.0);
    let is_skin = model.has_glow_map == 2u;
    let n_dot_v = clamp(dot(N, V), 0.0, 1.0);
    let skin_rim_base = (1.0 - n_dot_v) * (1.0 - n_dot_v) * 0.5;

    // 2. 指向性光 (Directional Light)
    // 参照元: Gamebryo 2.6 NiDirectionalLight, shaderpackage017.sdp SKIN2000.pso
    let dir_len = length(lighting.dir_light_dir.xyz);
    if (dir_len > 0.001) {
        let L = normalize(lighting.dir_light_dir.xyz);
        let raw_ndotl = dot(N, L);
        let n_dot_l = max(raw_ndotl, 0.0);
        let shadow = shadow_factor(in.world_pos);
        diffuse_light += lighting.dir_light_color.rgb * n_dot_l * shadow;
        if (is_skin) {
            // 原典 SKIN2000.pso: 0.5 * saturate(dot(V, -L)) * (1.0 - saturate(dot(N, V)))^2
            let v_dot_neg_l = clamp(dot(V, -L), 0.0, 1.0);
            diffuse_light += lighting.dir_light_color.rgb * (v_dot_neg_l * skin_rim_base * shadow);
        }

        // Blinn-Phong スペキュラ反射 (NiMaterialProperty::glossiness & specular_color)
        // 参照元: Gamebryo 2.6 NiMaterialProperty, references/nifxml/nif.xml:L4363
        if (n_dot_l > 0.0 && gloss > 0.01) {
            let H = normalize(L + V);
            let n_dot_h = max(dot(N, H), 0.0);
            let glossiness = max(model.specular_color.w, 1.0);
            let spec = pow(n_dot_h, glossiness) * gloss;
            specular_light += lighting.dir_light_color.rgb * model.specular_color.rgb * spec * shadow;
        }
    }

    // 3. 配置点光源 (Point Lights, 最大 32 灯)
    // 参照元: Gamebryo 2.6 NiPointLight, references/openmw/files/shaders/lib/light/util.glsl:L45-97
    // 減衰式: (1.0 - (dist / radius))^falloff
    let num_lights = min(u32(lighting.fog_far_power.z), 32u);
    for (var i = 0u; i < num_lights; i = i + 1u) {
        let pl = lighting.point_lights[i];
        let to_light = pl.pos_radius.xyz - in.world_pos;
        let dist = length(to_light);
        let radius = pl.pos_radius.w;
        if (dist < radius && radius > 0.001) {
            let L = to_light / dist;
            let raw_ndotl = dot(N, L);
            let n_dot_l = max(raw_ndotl, 0.0);
            let raw_falloff = pl.color_falloff.w;
            let falloff = abs(raw_falloff);
            let norm_dist = clamp(dist / radius, 0.0, 1.0);
            var atten = pow(1.0 - norm_dist, falloff);
            // LIGH SpotLight フラグ (0x0200): 負の falloff 符号でスポット減衰を適用
            if (raw_falloff < 0.0) {
                let spot_cos = max(dot(-L, vec3<f32>(0.0, 0.0, -1.0)), 0.0);
                atten = atten * smoothstep(0.45, 0.92, spot_cos);
            }
            let light_intensity = pl.color_falloff.rgb * (atten * n_dot_l);
            diffuse_light += light_intensity;
            if (is_skin) {
                // 原典 SKIN2000.pso: 0.5 * saturate(dot(V, -L)) * (1.0 - saturate(dot(N, V)))^2
                let v_dot_neg_l = clamp(dot(V, -L), 0.0, 1.0);
                diffuse_light += pl.color_falloff.rgb * (atten * v_dot_neg_l * skin_rim_base);
            }

            // 点光源の Blinn-Phong スペキュラ反射
            if (n_dot_l > 0.0 && gloss > 0.01) {
                let H = normalize(L + V);
                let n_dot_h = max(dot(N, H), 0.0);
                let glossiness = max(model.specular_color.w, 1.0);
                let spec = pow(n_dot_h, glossiness) * (gloss * atten);
                specular_light += pl.color_falloff.rgb * model.specular_color.rgb * spec;
            }
        }
    }

    // 4. 自己発光 (Emissive & Glow Map Slot 2; has_glow_map == 1u のみグロー)
    // 11節 B11 是正: emissive_color.rgb が黒のマテリアルでもグローマップ単体で発光させる。
    // 参照元: references/nifxml/nif.xml:L6307, Gamebryo 2.6 NiMaterialProperty
    var emissive_light = model.emissive_color.rgb * model.emissive_color.w;
    if (model.has_glow_map == 1u) {
        let glow_sample = textureSample(t_glow, s_diffuse, in.uv);
        let emissive_base = select(emissive_light, vec3<f32>(model.emissive_color.w), dot(emissive_light, emissive_light) < 1e-6);
        emissive_light = glow_sample.rgb * emissive_base;
    }

    // 拡散光、鏡面反射光、および自己発光を合成
    // has_glow_map: 3u=NoLighting/Tile(Unlit), 4u=Water(Fresnel+Specular), 5u=Sky(Unlit+NoFog)
    var lit_rgb = base_color.rgb * diffuse_light + specular_light + emissive_light;
    if (model.has_glow_map == 3u || model.has_glow_map == 5u) {
        lit_rgb = base_color.rgb + emissive_light;
    } else if (model.has_glow_map == 4u) {
        let ndotv = max(dot(N, V), 0.0);
        let fresnel = 0.02 + 0.98 * pow(1.0 - ndotv, 5.0);
        let water_deep = base_color.rgb * diffuse_light * 0.45 + vec3<f32>(0.02, 0.06, 0.05);
        let sky_refl = max(lighting.fog_color_near.rgb, lighting.ambient_color.rgb);
        lit_rgb = mix(water_deep, sky_refl, clamp(fresnel * 0.85, 0.0, 0.92)) + specular_light * 1.5;
    }

    // 4. フォグ計算 (SkyShaderProperty = 5u はフォグ減衰対象外)
    // 参照元: Gamebryo 2.6 NiFogProperty, references/nifxml/nif.xml: NiFogProperty
    // 計算式: factor = clamp((dist - near) / (far - near), 0.0, 1.0)^power
    let fog_near = lighting.fog_color_near.w;
    let fog_far = lighting.fog_far_power.x;
    let fog_power = lighting.fog_far_power.y;
    let fog_color = lighting.fog_color_near.rgb;

    if (model.has_glow_map != 5u && fog_far > fog_near && fog_far > 0.0) {
        let cam_dist = length(camera.camera_pos.xyz - in.world_pos);
        let fog_factor = clamp((cam_dist - fog_near) / (fog_far - fog_near), 0.0, 1.0);
        let fog_blend = pow(fog_factor, fog_power);
        lit_rgb = mix(lit_rgb, fog_color, fog_blend);
    }

    return vec4<f32>(lit_rgb, base_color.a * model.fade_alpha);
}
